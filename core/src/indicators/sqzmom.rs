use super::{
    study::{midpoint, studies, Line},
    FinitePrices,
};
use crate::utils::for_each_rolling_block;

/// Squeeze momentum and compression level using wide, normal and narrow channel factors.
pub fn sqzmom(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    bb: usize,
    dev: f64,
    kc: usize,
    factors: [f64; 3],
) -> (Line, Line) {
    let [a, b] = studies([high, low, close], |_, [high, low, close]| {
        high.sqzmom(&low, &close, bb, dev, kc, factors)
    });
    (a, b)
}

impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`sqzmom`].
    /// NaN represents unavailable momentum after intermediate overflow.
    pub fn sqzmom(
        &self,
        low: &Self,
        close: &Self,
        bb: usize,
        dev: f64,
        kc: usize,
        factors: [f64; 3],
    ) -> Option<([Vec<f64>; 2], usize)> {
        let high = self.0;
        let low = low.0;
        if low.len() != high.len() {
            return None;
        }
        let close = close.0;
        if close.len() != high.len() {
            return None;
        }
        if !valid(bb, dev, kc, factors) {
            return None;
        }
        let first = (bb - 1).max(2 * (kc - 1));
        let len_rows = high.len();
        if len_rows < first + 1 {
            return None;
        }
        let mut a = vec![0.; len_rows];
        let mut b = vec![0.; len_rows];
        let stage = first + 1 - kc;
        // Keep the Bollinger center and width in the output buffers until classification.
        let offset = first + 1 - bb;
        super::stddev::for_each_mean_stddev(&close[offset..], bb, |i, mid, std| {
            a[offset + i] = mid;
            b[offset + i] = std * dev;
        });
        let mut diff = Vec::with_capacity(len_rows - stage);
        let initial = &close[stage + 1 - kc..stage];
        // A power of two leaves room for the entire window without rounding normal prices.
        let scale = 2. * kc.next_power_of_two() as f64;
        let scaled = |v: &f64| *v * scale.recip();
        let mut sum = initial.iter().map(scaled).sum::<f64>();
        // A constant window has an exact center even if repeated addition rounded the sum.
        let mut flat = initial
            .iter()
            .rev()
            .take_while(|&&v| v == close[stage - 1])
            .count();
        let mut tr = 0.;
        let range = |i: usize| high[i].max(close[i - 1]) - low[i].min(close[i - 1]);
        for_each_rolling_block(
            len_rows,
            kc,
            |i| Some((high[i], low[i])),
            |(h, l), (u, d)| (h.max(u), l.min(d)),
            |i, (h, l)| {
                if i < stage {
                    return;
                }
                tr += range(i);
                let c = close[i];
                sum += scaled(&c);
                flat = if c == close[i - 1] { flat + 1 } else { 1 };
                let center = if flat >= kc {
                    c
                } else {
                    sum / kc as f64 * scale
                };
                diff.push(c - midpoint(midpoint(h, l), center));
                sum = crate::utils::drop_term(sum, scaled(&close[i + 1 - kc]), || {
                    close[i + 2 - kc..=i].iter().map(scaled)
                });
                if i < first {
                    return;
                }
                let mid = a[i];
                let width = b[i];
                let band = tr / kc as f64;
                b[i] = level(mid, width, center, band, bb + kc, factors);
                tr = crate::utils::drop_term(tr, range(i + 1 - kc), || (i + 2 - kc..=i).map(range));
            },
        );
        // A non-finite intermediate invalidates only its regression windows.
        // The squeeze level is independent and remains available.
        if diff.iter().fold(true, |ok, x| ok & x.is_finite()) {
            super::Regression::Value.compute(&diff, kc, &mut a[first..]);
        } else {
            let values: Line = diff.into_iter().map(Some).collect();
            for (dst, v) in a[stage..].iter_mut().zip(super::linearreg(&values, kc)) {
                *dst = v.unwrap_or(f64::NAN);
            }
        }
        Some(([a, b], first))
    }
}

fn valid(bb: usize, dev: f64, kc: usize, factors: [f64; 3]) -> bool {
    factors[1] <= factors[0]
        && factors[2] <= factors[1]
        && [bb, kc].iter().all(|p| (2..=100000).contains(p))
        && factors
            .into_iter()
            .chain([dev])
            .all(|v| (0.0..=3e37).contains(&v))
}

fn level(mid: f64, width: f64, center: f64, band: f64, periods: usize, factors: [f64; 3]) -> f64 {
    // Touching a channel does not count as crossing it. Scale rounding error
    // by width and window lengths, without a fixed price cutoff.
    let tolerance = periods as f64 * f64::EPSILON * width;
    let outer = width + tolerance;
    let inner = width - tolerance;
    let inside = |k: f64| mid - outer > center - k * band && mid + outer < center + k * band;
    // An overflowing channel cannot establish a squeeze or release.
    if !(center.abs() + factors[0] * band).is_finite() || !(mid.abs() + width).is_finite() {
        0.
    } else if inside(factors[2]) {
        3.
    } else if inside(factors[1]) {
        2.
    } else if inside(factors[0]) {
        1.
    } else if mid - inner < center - factors[0] * band && mid + inner > center + factors[0] * band {
        -1.
    } else {
        0.
    }
}

composite_stream!(
    Sqzmom,
    use super::super::momentum::RangeWindow;
    use super::super::linearreg::RollingFit;
    use super::midpoint;
    use std::collections::VecDeque;
    (high, low, close),
    (bb_period: usize = 20 => DEFAULT_BB_PERIOD,
     nb_dev: f64 = 2.0 => DEFAULT_NB_DEV,
     kc_period: usize = 20 => DEFAULT_KC_PERIOD,
     factors: [f64; 3] = [2., 1.5, 1.] => DEFAULT_FACTORS), 2,
    {
        count: usize = 0, flat: usize = 0, previous: Option<f64> = None,
        prices: VecDeque<f64> = VecDeque::new(), sum: f64 = 0.,
        ranges: VecDeque<f64> = VecDeque::new(), tr: f64 = 0.,
        bands: Vec<f64> = Vec::new(), extrema: RangeWindow = RangeWindow::default(),
        fit: RollingFit = RollingFit::default()
    },
    |s| {
        let (bb, kc) = (s.bb_period, s.kc_period);
        if !super::valid(bb, s.nb_dev, kc, s.factors) {
            return (None, None);
        }
        let Some(((h, l), c)) = high.zip(low).zip(close)
            .filter(|((h, l), c)| h.is_finite() && l.is_finite() && c.is_finite())
        else {
            s.reset();
            return (None, None);
        };
        let first = (bb - 1).max(2 * (kc - 1));
        let stage = first + 1 - kc;
        let i = s.count;
        s.count += 1;
        let prev = s.previous.replace(c).unwrap_or(c);
        s.flat = if c == prev { s.flat + 1 } else { 1 };
        if i >= first + 1 - bb {
            s.bands.push(c);
        }
        if i < stage + 1 - kc {
            return (None, None);
        }
        let scale = 2. * kc.next_power_of_two() as f64;
        let scaled = c * scale.recip();
        s.sum += scaled;
        s.prices.push_back(scaled);
        let Some((hi, lo)) = s.extrema.update(h, l, kc) else {
            return (None, None);
        };
        let center = if s.flat >= kc { c } else { s.sum / kc as f64 * scale };
        let diff = c - midpoint(midpoint(hi, lo), center);
        let momentum = s.fit.update(Some(diff), kc, crate::Regression::Value);
        s.sum = crate::utils::drop_term(s.sum, s.prices.pop_front().unwrap(), || s.prices.iter().copied());
        let range = h.max(prev) - l.min(prev);
        s.tr += range;
        s.ranges.push_back(range);
        if i < first {
            return (None, None);
        }
        let mut level = None;
        super::super::stddev::for_each_mean_stddev(&s.bands, bb, |_, mid, std| {
            level = Some(super::level(mid, std * s.nb_dev, center, s.tr / kc as f64, bb + kc, s.factors));
        });
        if s.bands.len() == 2 * bb {
            s.bands.drain(..bb);
        }
        s.tr = crate::utils::drop_term(s.tr, s.ranges.pop_front().unwrap(), || s.ranges.iter().copied());
        (momentum.filter(|x| !x.is_nan()), level)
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
            let c = load("c");
            let scores = sqzmom(&h, &l, &c, 20, 2.0, 20, [2.0, 1.5, 1.0]);
            assert_indicator("sqzmom_momentum", symbol, &scores.0);
            assert_indicator("sqzmom_squeeze", symbol, &scores.1);
        }
    }

    #[test]
    fn squeeze_recovers_when_a_large_range_expires() {
        let mut high = [Some(2.); 9];
        high[3] = Some(1e20);
        let low = [Some(0.); 9];
        let close = [Some(1.); 9];
        let (_, level) = sqzmom(&high, &low, &close, 2, 2., 2, [2., 1.5, 1.]);
        assert_eq!(level[5], Some(3.));
    }

    #[test]
    fn momentum_recovers_after_both_price_and_regression_windows_roll_over() {
        let mut x: Vec<_> = (0..120).map(|i| Some((i % 11 + 1) as f64)).collect();
        x[44] = Some(1e20);
        for period in [3, 10, 20] {
            let compute = |x: &[Option<f64>]| sqzmom(x, x, x, period, 2., period, [2., 1.5, 1.]).0;
            let actual = compute(&x);
            let fresh = compute(&x[45..]);
            let i = 2 * period - 2;
            assert!((actual[45 + i].unwrap() - fresh[i].unwrap()).abs() < 1e-10);
        }
    }

    #[test]
    fn neutral_on_zero_range() {
        for price in [0., 50000.1] {
            let x = [Some(price); 45];
            let (a, b) = sqzmom(&x, &x, &x, 20, 2., 20, [2., 1.5, 1.]);
            assert_eq!(&a[38..], &[Some(0.); 7]);
            assert_eq!(&b[38..], &[Some(0.); 7]);
        }
    }

    #[test]
    fn longer_bollinger_window_keeps_the_earlier_price() {
        let x = [1., 3., 3., 3.].map(Some);
        let (_, level) = sqzmom(&x, &x, &x, 4, 2., 2, [2., 1.5, 1.]);
        assert_eq!(level, [None, None, None, Some(-1.)]);
    }

    #[test]
    fn preserves_small_spreads() {
        for (pair, period) in [
            ([0.01, 0.02], 20),
            ([0.2, 0.21], 80),
            ([0.08, 0.09], 100),
            ([50000.1, 50000.1001], 20),
            ([1e-9, 1.001e-9], 20),
        ] {
            let x = pair.map(Some).repeat(3 * period);
            let (_, level) = sqzmom(&x, &x, &x, period, 2., period, [2., 1.5, 1.]);
            assert!(
                level[2 * period - 2..].iter().all(|&v| v == Some(2.)),
                "{pair:?}"
            );
        }
    }

    #[test]
    fn touching_the_wide_channel_is_neutral() {
        let x = [Some(0.01), Some(0.02)].repeat(33);
        for (deviation, expected) in [(3.999999, 1.), (4., 0.), (4.000001, -1.)] {
            let (_, level) = sqzmom(&x, &x, &x, 20, deviation, 20, [2., 1.5, 1.]);
            assert_eq!(&level[38..], &[Some(expected); 28]);
        }
    }

    #[test]
    fn overflowing_bollinger_width_is_neutral() {
        let x = [1., 1., 1e160].map(Some);
        let (_, level) = sqzmom(&x, &x, &x, 2, 2., 2, [2., 1.5, 1.]);
        assert_eq!(level[2], Some(0.));
    }

    #[test]
    fn large_flat_prices_have_zero_momentum() {
        let x = [Some(1e308); 40];
        let (momentum, _) = sqzmom(&x, &x, &x, 20, 2., 20, [2., 1.5, 1.]);
        assert_eq!(momentum[39], Some(0.));
    }

    #[test]
    fn two_bar_momentum_survives_extreme_price_reversals() {
        let x = [1., 1., 1., -f64::MAX, f64::MAX, 1.].map(Some);
        let (momentum, _) = sqzmom(&x, &x, &x, 2, 2., 2, [2., 1.5, 1.]);
        assert_eq!(momentum[4], Some(f64::MAX));
        assert_eq!(momentum[5], Some(-f64::MAX / 2.));
    }

    #[test]
    fn sqzmom_overflow_preserves_prior_momentum_and_squeeze_level() {
        let x = [1., 1., 1., 1., 1., -f64::MAX, -f64::MAX, f64::MAX].map(Some);
        let (momentum, squeeze) = sqzmom(&x, &x, &x, 2, 2., 3, [2., 1.5, 1.]);
        assert_eq!(momentum[4], Some(0.));
        assert_eq!(momentum[7], None);
        assert_eq!(squeeze[4], Some(0.));
        assert_eq!(squeeze[7], Some(0.));
    }
}
