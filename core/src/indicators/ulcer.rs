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
                let mut peak = w[0];
                let mut sum = 0.0;
                for &v in &w[1..] {
                    peak = peak.max(v);
                    sum += drawdown_squared(v, peak);
                }
                *slot = Some((sum / period as f64).sqrt());
            }
        });
    })
}

pub(super) fn drawdown_squared(price: f64, peak: f64) -> f64 {
    if peak == 0.0 {
        0.0
    } else {
        (100.0 * (price - peak) / peak).powi(2)
    }
}

window_stream!(Ulcer, ulcer, (data), (period: usize = 14 => DEFAULT_PERIOD), period, 1);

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
