use super::stddev::for_each_mean_stddev;
use crate::utils::{
    finite_window, for_each_finite_run, for_each_rolling_block, map_window_chunks, WindowValue,
};

/// Return the rolling population variance using the full window size as the divisor.
pub fn var(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    variance(data, period)
}

/// Compute [`var`] on contiguous inputs. Return values and warm-up length.
pub fn var_dense(data: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    finite_window(&[data], period).then(|| (variance(data, period), period - 1))
}

pub(super) fn variance<T: WindowValue>(data: &[T], period: usize) -> Vec<T> {
    map_window_chunks(data, period, |_, data, out| {
        // Merge centered sums without subtracting expired outliers.
        for_each_rolling_block(
            data.len(),
            period,
            |i| Some((1.0, data[i].finite()?, 0.0, 0.0)),
            |(n, a, sum, squares), (m, b, other, other_squares)| {
                let d = b - a;
                (
                    n + m,
                    a,
                    sum + other + m * d,
                    squares + other_squares + 2.0 * d * other + m * d * d,
                )
            },
            |i, (n, _, sum, squares)| {
                out[i + 1 - period] = T::from(((squares - sum * sum / n) / n).max(0.0))
            },
        );
    })
}

/// Return Bollinger Band width as a percentage of the moving average, or zero for a zero mean.
pub fn bbw(data: &[Option<f64>], period: usize, dev_up: f64, dev_down: f64) -> Vec<Option<f64>> {
    bands(data, period, dev_up, dev_down, band_width, |_| true)
}

/// Compute [`bbw`] on contiguous inputs. Return values and warm-up length.
pub fn bbw_dense(data: &[f64], period: usize, up: f64, down: f64) -> Option<(Vec<f64>, usize)> {
    bands_dense(data, period, up, down, band_width)
}

fn band_width(_: f64, mean: f64, width: f64) -> f64 {
    if mean == 0.0 {
        0.0
    } else {
        100.0 * width / mean
    }
}

/// Return the price's fractional position between the Bollinger Bands, or 0.5 when they coincide.
pub fn percentb(
    data: &[Option<f64>],
    period: usize,
    dev_up: f64,
    dev_down: f64,
) -> Vec<Option<f64>> {
    bands(data, period, dev_up, dev_down, band_position, |_| true)
}

/// Compute [`percentb`] on contiguous inputs. Return values and warm-up length.
pub fn percentb_dense(
    data: &[f64],
    period: usize,
    up: f64,
    down: f64,
) -> Option<(Vec<f64>, usize)> {
    bands_dense(data, period, up, down, band_position)
}

fn band_position(distance: f64, _: f64, width: f64) -> f64 {
    if width == 0.0 {
        0.5
    } else {
        distance / width
    }
}

/// Return Bollinger Band width using a selected moving average for the center.
pub fn bbw_with_ma(
    data: &[Option<f64>],
    period: usize,
    up: f64,
    down: f64,
    ma: super::MaType,
) -> Vec<Option<f64>> {
    bands_with_ma(data, period, up, down, ma, band_width)
}

/// Return the fractional band position using a selected moving average for the center.
pub fn percentb_with_ma(
    data: &[Option<f64>],
    period: usize,
    up: f64,
    down: f64,
    ma: super::MaType,
) -> Vec<Option<f64>> {
    bands_with_ma(data, period, up, down, ma, band_position)
}

fn bands_with_ma(
    data: &[Option<f64>],
    period: usize,
    up: f64,
    down: f64,
    ma: super::MaType,
    project: fn(f64, f64, f64) -> f64,
) -> Vec<Option<f64>> {
    if matches!(ma, super::MaType::Sma | super::MaType::Default) {
        return bands(data, period, up, down, project, |_| true);
    }
    if period < 2 || period > data.len() || !up.is_finite() || !down.is_finite() {
        return vec![None; data.len()];
    }
    let prices: Vec<_> = data.iter().map(|p| p.filter(|v| v.is_finite())).collect();
    let center = ma.apply(&prices, period);
    let mut out = vec![None; data.len()];
    // The selected MA sets the center, while dispersion uses the raw price window.
    for_each_mean_stddev(&prices, period, |i, _, dev| {
        if let (Some(x), Some(mean)) = (prices[i], center[i]) {
            out[i] = Some(project(x - mean + down * dev, mean, (up + down) * dev));
        }
    });
    out
}

fn bands_dense(
    data: &[f64],
    period: usize,
    up: f64,
    down: f64,
    project: impl Fn(f64, f64, f64) -> f64 + Sync,
) -> Option<(Vec<f64>, usize)> {
    use std::sync::atomic::{AtomicBool, Ordering};
    if period < 2 || period > data.len() || !up.is_finite() || !down.is_finite() {
        return None;
    }
    let invalid = AtomicBool::new(false);
    let values = bands(data, period, up, down, project, |chunk| {
        let valid = finite_window(&[chunk], period);
        if !valid {
            invalid.store(true, Ordering::Relaxed);
        }
        valid
    });
    (!invalid.into_inner()).then_some((values, period - 1))
}

fn bands<T: WindowValue>(
    data: &[T],
    period: usize,
    up: f64,
    down: f64,
    project: impl Fn(f64, f64, f64) -> f64 + Sync,
    valid: impl Fn(&[T]) -> bool + Sync,
) -> Vec<T> {
    if period < 2 || !up.is_finite() || !down.is_finite() {
        return vec![T::default(); data.len()];
    }
    map_window_chunks(data, period, |_, data, out| {
        if !valid(data) {
            return;
        }
        for_each_mean_stddev(data, period, |i, mean, dev| {
            out[i + 1 - period] = T::from(project(
                data[i].into().unwrap() - mean + down * dev,
                mean,
                (up + down) * dev,
            ));
        });
    })
}

/// Return the rolling Pearson correlation of two series, or zero when either has zero variance.
pub fn correl(first: &[Option<f64>], second: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    paired(first, second, period, false)
}

/// Return the regression slope of the second series' fractional returns against the first series'
/// returns.
pub fn beta(first: &[Option<f64>], second: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    paired(first, second, period, true)
}

/// Compute [`correl`] on contiguous inputs. Return values and warm-up length.
pub fn correl_dense(first: &[f64], second: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    finite_window(&[first, second], period)
        .then(|| (paired(first, second, period, false), period - 1))
}

/// Compute [`beta`] on contiguous inputs. Return values and warm-up length.
pub fn beta_dense(first: &[f64], second: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    finite_window(&[first, second], period).then(|| (paired(first, second, period, true), period))
}

fn paired<T: WindowValue>(first: &[T], second: &[T], period: usize, returns: bool) -> Vec<T> {
    if first.len() != second.len() {
        return vec![T::default(); first.len()];
    }
    map_window_chunks(first, period, |start, data, out| {
        let read = |s: &[T], i: usize| {
            let value = s[i].finite()?;
            if !returns {
                return Some(value);
            }
            let prev = s[i.checked_sub(1)?].finite()?;
            Some(if prev == 0.0 {
                0.0
            } else {
                (value - prev) / prev
            })
        };
        // Merge centered moments to keep small variations at large price levels.
        for_each_rolling_block(
            data.len(),
            period,
            |i| {
                Some((
                    1.0,
                    read(first, start + i)?,
                    read(second, start + i)?,
                    0.0,
                    0.0,
                    0.0,
                ))
            },
            |(n, x, y, xx, yy, xy), (m, u, v, uu, vv, uv)| {
                let (dx, dy) = (u - x, v - y);
                let w = m / (n + m);
                let scale = n * w;
                (
                    n + m,
                    x + dx * w,
                    y + dy * w,
                    xx + uu + dx * dx * scale,
                    yy + vv + dy * dy * scale,
                    xy + uv + dx * dy * scale,
                )
            },
            |i, (_, _, _, xx, yy, xy)| {
                let denom = if returns { xx } else { (xx * yy).sqrt() };
                out[i + 1 - period] = T::from(if denom == 0.0 { 0.0 } else { xy / denom });
            },
        );
    })
}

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

/// Return the root mean square of percentage drawdowns from each bar's trailing peak.
pub fn ulcer_roll(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period < 2 || period > data.len() {
        return vec![None; data.len()];
    }
    let drawdowns = map_window_chunks(data, period, |_, data, out| {
        for_each_rolling_block(
            data.len(),
            period,
            |i| data[i].filter(|x| x.is_finite()),
            f64::max,
            |i, peak| out[i + 1 - period] = Some(drawdown_squared(data[i].unwrap(), peak)),
        );
    });
    map_window_chunks(&drawdowns, period, |_, data, out| {
        for_each_rolling_block(
            data.len(),
            period,
            |i| data[i],
            |a, b| a + b,
            |i, sum| out[i + 1 - period] = Some((sum / period as f64).sqrt()),
        );
    })
}

fn drawdown_squared(price: f64, peak: f64) -> f64 {
    if peak == 0.0 {
        0.0
    } else {
        (100.0 * (price - peak) / peak).powi(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: [Option<f64>; 7] = [
        Some(1.),
        Some(2.),
        Some(2.),
        None,
        Some(4.),
        Some(4.),
        Some(4.),
    ];
    const Y: [Option<f64>; 7] = [
        Some(1.),
        Some(3.),
        Some(3.),
        Some(2.),
        Some(1.),
        Some(1.),
        Some(2.),
    ];
    #[test]
    fn beta_needs_two_returns_after_a_gap_and_handles_a_flat_base() {
        assert_eq!(
            beta(&X, &Y, 2),
            [None, None, Some(2.), None, None, None, Some(0.)]
        );
    }

    #[test]
    fn correl_recovers_after_a_gap_and_returns_zero_for_flat_prices() {
        assert_eq!(
            correl(&X, &Y, 2),
            [None, Some(1.), Some(0.), None, None, Some(0.), Some(0.)]
        );
    }
    #[test]
    fn long_return_series_retain_the_previous_price_and_restart_after_gaps() {
        let x = [Some(1.0), Some(2.0), Some(2.0), Some(4.0), None];
        let y = [Some(1.0), Some(3.0), Some(3.0), Some(9.0), None];
        let expected = [None, None, Some(2.0), Some(2.0), None];
        assert_eq!(
            beta(&x.repeat(8000), &y.repeat(8000), 2),
            expected.repeat(8000)
        );
    }

    #[test]
    fn variance_recovers_when_an_outlier_leaves_the_window() {
        let x = [Some(1e10), Some(1.0), Some(2.0), Some(3.0)];
        assert_eq!(var(&x, 3)[3], Some(2.0 / 3.0));
    }

    #[test]
    fn var_divides_by_the_full_window_size_and_recovers_after_a_gap() {
        assert_eq!(
            var(&X, 2),
            [None, Some(0.25), Some(0.), None, None, Some(0.), Some(0.)]
        );
    }

    #[test]
    fn dense_bands_reject_a_nonfinite_price_at_the_end_of_a_long_series() {
        let mut prices = vec![2.; 40_013];
        assert_eq!(bbw_dense(&prices, 20, 2., 2.).unwrap().0.last(), Some(&0.));
        assert_eq!(
            percentb_dense(&prices, 20, 2., 2.).unwrap().0.last(),
            Some(&0.5)
        );
        *prices.last_mut().unwrap() = f64::INFINITY;
        assert!(bbw_dense(&prices, 20, 2., 2.).is_none());
        assert!(percentb_dense(&prices, 20, 2., 2.).is_none());
    }

    #[test]
    fn bbw_returns_zero_for_a_zero_mean_or_flat_prices() {
        let x = [Some(-1.), Some(1.), None, Some(4.), Some(4.)];
        assert_eq!(bbw(&x, 2, 2., 2.), [None, Some(0.), None, None, Some(0.)]);
    }

    #[test]
    fn percentb_returns_the_midpoint_for_coincident_bands() {
        assert_eq!(
            percentb(&X, 2, 2., 2.),
            [
                None,
                Some(0.75),
                Some(0.5),
                None,
                None,
                Some(0.5),
                Some(0.5)
            ]
        );
    }
    const PEAK: [Option<f64>; 7] = [
        Some(10.),
        Some(5.),
        Some(5.),
        None,
        Some(2.),
        Some(2.),
        Some(2.),
    ];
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
        assert_eq!(
            ulcer(&PEAK, 2),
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

    #[test]
    fn ulcer_roll_retains_the_previous_peak_and_restarts_after_a_gap() {
        assert_eq!(
            ulcer_roll(&PEAK, 2),
            [
                None,
                None,
                Some(1250.0_f64.sqrt()),
                None,
                None,
                None,
                Some(0.)
            ]
        );
    }
}

#[test]
fn band_center_respects_the_selected_average_warmup() {
    let x = [1., 2., 4., 8.].map(Some);
    let width = bbw_with_ma(&x, 3, 2., 2., super::MaType::Ema);
    assert_eq!(width[..2], [None, None]);
    assert_ne!(width[3], bbw(&x, 3, 2., 2.)[3]);
    assert_eq!(
        percentb_with_ma(&x, 3, 2., 2., super::MaType::Dema),
        [None; 4]
    );
}
