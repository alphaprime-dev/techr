use crate::utils::{for_each_finite_run, map_window_chunks};

/// Return the Ulcer Index using drawdowns from a running peak restarted in each window.
pub fn ulcer(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period < 2 {
        return vec![None; data.len()];
    }
    map_window_chunks(data, period, |_, data, out| {
        for_each_finite_run(data, period, |start, x| {
            // Advance neighboring windows together so each sum keeps input order.
            const LANES: usize = 32;
            let count = x.len() - period + 1;
            let full = count / LANES * LANES;
            let out = &mut out[start..start + count];
            for (i, rows) in out[..full].chunks_exact_mut(LANES).enumerate() {
                let base = i * LANES;
                let mut peaks = [0.; LANES];
                peaks.copy_from_slice(&x[base..base + LANES]);
                let mut sums = [0.; LANES];
                for j in 1..period {
                    let values = &x[base + j..base + j + LANES];
                    for lane in 0..LANES {
                        let price = values[lane];
                        if price > peaks[lane] {
                            peaks[lane] = price;
                        }
                        sums[lane] += drawdown_squared(price, peaks[lane]);
                    }
                }
                for (slot, sum) in rows.iter_mut().zip(sums) {
                    *slot = Some((sum / period as f64).sqrt());
                }
            }
            for (slot, w) in out[full..].iter_mut().zip(x[full..].windows(period)) {
                *slot = Some(from_peak(w[0], w[1..].iter().copied(), period));
            }
        });
    })
}

fn from_peak(mut peak: f64, prices: impl Iterator<Item = f64>, period: usize) -> f64 {
    let mut sum = 0.;
    for price in prices {
        peak = peak.max(price);
        sum += drawdown_squared(price, peak);
    }
    (sum / period as f64).sqrt()
}

pub(super) fn drawdown_squared(price: f64, peak: f64) -> f64 {
    if peak == 0.0 {
        0.0
    } else {
        (100.0 * (price - peak) / peak).powi(2)
    }
}

composite_stream!(
    Ulcer,
    use super::super::history::History;
    (data), (period: usize = 14 => DEFAULT_PERIOD), 1,
    {
        prices: History<f64> = History::default(),
    },
    |s| {
        if s.period < 2 {
            return None;
        }
        let Some(price) = data.filter(|v| v.is_finite()) else {
            s.prices.clear();
            return None;
        };
        s.prices.push_back(price);
        if s.prices.len() != s.period {
            return None;
        }
        // The peak restarts at the first bar of each window. Only the newest
        // window is needed, even after its old peak has expired.
        let first = s.prices.pop_front()?;
        Some(super::from_peak(first, s.prices.iter().copied(), s.period))
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ulcer_matches_individual_windows_across_batches_and_gaps() {
        let mut data: Vec<_> = (0..187).map(|i| Some((i * 7 % 19) as f64 - 9.0)).collect();
        data[83] = None;
        let values = ulcer(&data, 14);
        for (w, value) in data.windows(14).zip(&values[13..]) {
            assert_eq!(*value, ulcer(w, 14)[13]);
        }
    }

    #[test]
    fn ulcer_discards_the_peak_outside_the_window() {
        let prices = [
            Some(10.),
            Some(5.),
            Some(5.),
            None,
            Some(2.),
            Some(2.),
            Some(2.),
        ];

        assert_eq!(
            ulcer(&prices, 2),
            [
                None,
                Some(1250.0_f64.sqrt()),
                Some(0.),
                None,
                None,
                Some(0.),
                Some(0.)
            ]
        );
    }
}
