use super::{
    study::{midpoint, studies, Line},
    FinitePrices,
};
use crate::utils::for_each_rolling_block;

/// Fractal adaptive moving average of the midpoint over an even period.
pub fn frama(high: &[Option<f64>], low: &[Option<f64>], period: usize) -> Line {
    let [out] = studies([high, low], |_, [high, low]| high.frama(&low, period));
    out
}

impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`frama`].
    pub fn frama(&self, low: &Self, period: usize) -> Option<([Vec<f64>; 1], usize)> {
        let high = self.0;
        let low = low.0;
        if low.len() != high.len() {
            return None;
        }
        if !period.is_multiple_of(2) || !(2..=100000).contains(&period) {
            return None;
        }
        let len_rows = high.len();
        if len_rows < period + 1 {
            return None;
        }
        let mut out = vec![0.; len_rows];
        let half = period / 2;
        // The range and smoothing coefficient are independent of the previous average.
        // Compute overlapping windows in parallel, then apply the recurrence in order.
        let coefficients = |offset: usize, dst: &mut [f64]| {
            let mut history = vec![[0.; 2]; half];
            for_each_rolling_block(
                dst.len() + period,
                half,
                |i| Some([high[i + offset], low[i + offset]]),
                |a, b| [a[0].max(b[0]), a[1].min(b[1])],
                |i, [h, l]| {
                    let [ph, pl] = std::mem::replace(&mut history[i % half], [h, l]);
                    if i < period {
                        return;
                    }
                    dst[i - period] = alpha(h, l, ph, pl);
                },
            );
        };
        #[cfg(feature = "parallel")]
        if let Some(chunk) = crate::utils::parallel_chunk_size(len_rows - period, period) {
            use rayon::prelude::*;
            out[period..]
                .par_chunks_mut(chunk)
                .enumerate()
                .for_each(|(i, rows)| coefficients(i * chunk, rows));
        } else {
            coefficients(0, &mut out[period..]);
        }
        #[cfg(not(feature = "parallel"))]
        coefficients(0, &mut out[period..]);
        let mut avg = midpoint(high[period - 1], low[period - 1]);
        for i in period..len_rows {
            let alpha = out[i];
            let price = midpoint(high[i], low[i]);
            avg = if alpha == 1. {
                price
            } else {
                (1. - alpha).mul_add(avg, alpha * price)
            };
            out[i] = avg;
        }
        Some(([out], period))
    }
}

fn alpha(h: f64, l: f64, ph: f64, pl: f64) -> f64 {
    // The ratio is unchanged by a common scale, even when
    // the sum of the two half-window ranges exceeds f64::MAX.
    let ranges = |h: f64, l: f64, ph: f64, pl: f64| (h - l, ph - pl, h.max(ph) - l.min(pl));
    let (a, b, r) = ranges(h, l, ph, pl);
    let (a, b, r) = if (a + b).is_finite() {
        (a, b, r)
    } else {
        ranges(h * 0.125, l * 0.125, ph * 0.125, pl * 0.125)
    };
    if a > 0. && b > 0. && a + b > r {
        (-4.6 / std::f64::consts::LN_2 * ((a + b) / r).ln()).exp()
    } else {
        1.
    }
}

composite_stream!(
    Frama,
    use super::midpoint;
    (high, low),
    (period: usize = 16 => DEFAULT_PERIOD), 1,
    { bars: std::collections::VecDeque<(f64, f64)> = Default::default(), avg: f64 = 0. },
    |s| {
        if !s.period.is_multiple_of(2) || !(2..=100000).contains(&s.period) {
            return None;
        }
        let Some((h, l)) = high
            .zip(low)
            .filter(|(h, l)| h.is_finite() && l.is_finite())
        else {
            s.bars.clear();
            return None;
        };
        s.bars.push_back((h, l));
        let price = midpoint(h, l);
        if s.bars.len() <= s.period {
            s.avg = price;
            return None;
        }
        s.bars.pop_front();
        let half = s.period / 2;
        let range = |start| {
            s.bars
                .range(start..start + half)
                .copied()
                .reduce(|(x, y), (a, b)| (x.max(a), y.min(b)))
                .unwrap()
        };
        let (h, l) = range(half);
        let (ph, pl) = range(0);
        let alpha = super::alpha(h, l, ph, pl);
        s.avg = if alpha == 1. {
            price
        } else {
            (1. - alpha).mul_add(s.avg, alpha * price)
        };
        Some(s.avg)
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let load = |field: &str| load_data_nullable(&format!("../data/{symbol}.json"), field);
            let h = load("h");
            let l = load("l");
            let scores = frama(&h, &l, 16);
            assert_indicator("frama", symbol, &scores);
        }
    }

    #[test]
    fn large_half_window_ranges_preserve_smoothing() {
        let high = [1., 1.2, 1.5].map(Some);
        let large = high.map(|v| v.map(|price| price * 1e308));
        let low = [Some(0.); 3];
        let expected = frama(&high, &low, 2)[2].unwrap();
        assert!((frama(&large, &low, 2)[2].unwrap() / 1e308 - expected).abs() < 1e-14);
    }

    #[test]
    fn flat_midpoints() {
        let x = [Some(1e308); 17];
        assert_eq!(frama(&x, &x, 16)[16], Some(1e308));
        assert_eq!(frama(&x, &x, 3), [None; 17]);
    }

    #[cfg(feature = "parallel")]
    #[test]
    fn preserves_order_across_parallel_windows() {
        let high: Vec<_> = (0..35027)
            .map(|i| Some(2.0 + ((i * 37) % 101) as f64 / 7.0))
            .collect();
        let low: Vec<_> = high.iter().map(|x| x.map(|v| v - 1.)).collect();
        let run = || frama(&high, &low, 18);
        // Nested work stays sequential, providing a reference for each boundary.
        let sequential = rayon::join(run, || ()).0;
        assert_eq!(run(), sequential);
    }
}
