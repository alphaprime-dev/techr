use crate::utils::{finite_window, for_each_finite_run, map_window_chunks, WindowValue};

/// Return the mean absolute deviation from the arithmetic mean of each window.
pub fn avgdev(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    mean_deviation(data, period)
}

/// Compute [`avgdev`] on contiguous inputs. Return values and warm-up length.
pub fn avgdev_dense(data: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    (period >= 2 && finite_window(&[data], period))
        .then(|| (mean_deviation(data, period), period - 1))
}

fn mean_deviation<T: Samples>(data: &[T], period: usize) -> Vec<T> {
    distribution(data, period, |x, rows| {
        use crate::utils::{sum_window_batch, WINDOW_BATCH_SIZE as LANES};
        let full = rows.len() / LANES * LANES;
        for (i, batch) in rows[..full].chunks_exact_mut(LANES).enumerate() {
            let start = i * LANES;
            let prices = &x[start..start + period - 1 + LANES];
            let means = sum_window_batch(prices, -0., |_, v| v).map(|v| v / period as f64);
            let deviations = sum_window_batch(prices, -0., |j, v| (v - means[j]).abs());
            for (row, sum) in batch.iter_mut().zip(deviations) {
                *row = T::from(sum / period as f64);
            }
        }
        for (row, w) in rows[full..].iter_mut().zip(x[full..].windows(period)) {
            let mean = w.iter().sum::<f64>() / period as f64;
            *row = T::from(w.iter().map(|v| (v - mean).abs()).sum::<f64>() / period as f64);
        }
    })
}

/// Return the rolling median, averaging the two middle values for even windows.
pub fn median(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    quantile(data, period, None)
}

/// Return the rolling nearest-rank percentile on a scale from 0 to 100.
pub fn percentile(data: &[Option<f64>], period: usize, percentile: f64) -> Vec<Option<f64>> {
    quantile(data, period, Some(percentile))
}

/// Compute [`median`] on contiguous inputs. Return values and warm-up length.
pub fn median_dense(data: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    (period >= 2 && finite_window(&[data], period))
        .then(|| (quantile(data, period, None), period - 1))
}

/// Compute [`percentile`] on contiguous inputs. Return values and warm-up length.
pub fn percentile_dense(data: &[f64], period: usize, p: f64) -> Option<(Vec<f64>, usize)> {
    (period >= 2 && (0.0..=100.0).contains(&p) && finite_window(&[data], period))
        .then(|| (quantile(data, period, Some(p)), period - 1))
}

fn quantile<T: Samples>(data: &[T], period: usize, p: Option<f64>) -> Vec<T> {
    if p.is_some_and(|v| !(0.0..=100.0).contains(&v)) {
        return vec![T::default(); data.len()];
    }
    let rank = p.map_or(period / 2, |v| {
        ((v * period as f64 / 100.0).ceil() as usize).saturating_sub(1)
    });
    let average = p.is_none() && period.is_multiple_of(2);
    distribution(data, period, |x, rows| {
        let mut sorted = x[..period].to_vec();
        sorted.sort_unstable_by(f64::total_cmp);
        for (j, row) in rows.iter_mut().enumerate() {
            let i = j + period - 1;
            if i >= period {
                let old = x[i - period];
                let new = x[i];
                if new != old {
                    // For short windows the two counts vectorize together in a
                    // single pass. Keep logarithmic searches for long windows.
                    let (from, to) = if period <= 128 {
                        let (mut from, mut to) = (0, 0);
                        for &v in &sorted {
                            from += usize::from(v < old);
                            to += usize::from(v < new);
                        }
                        (from, to)
                    } else {
                        (
                            sorted.partition_point(|&v| v < old),
                            sorted.partition_point(|&v| v < new),
                        )
                    };
                    if new > old {
                        sorted.copy_within(from + 1..to, from);
                        sorted[to - 1] = new;
                    } else {
                        sorted.copy_within(to..from, to + 1);
                        sorted[to] = new;
                    }
                }
            }
            *row = T::from(if average {
                (sorted[rank] + sorted[rank - 1]) * 0.5
            } else {
                sorted[rank]
            });
        }
    })
}

/// Return the percentage of preceding values in the window strictly below the current value.
pub fn percentrank(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    rank(data, period)
}

/// Compute [`percentrank`] on contiguous inputs. Return values and warm-up length.
pub fn percentrank_dense(data: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    (period >= 2 && period < data.len() && finite_window(&[data], period))
        .then(|| (rank(data, period), period))
}

fn rank<T: Samples>(data: &[T], period: usize) -> Vec<T> {
    if period < 2 || period >= data.len() {
        return vec![T::default(); data.len()];
    }
    distribution(data, period + 1, |x, rows| {
        // Compare adjacent windows at the same lag so each lane counts
        // independently without a horizontal reduction per output.
        const LANES: usize = 8;
        let full = rows.len() / LANES * LANES;
        for (i, chunk) in rows[..full].chunks_exact_mut(LANES).enumerate() {
            let input = &x[i * LANES..][..period + LANES];
            let current = &input[period..];
            let mut counts = [0usize; LANES];
            for prior in input[..input.len() - 1].windows(LANES) {
                for j in 0..LANES {
                    counts[j] += usize::from(prior[j] < current[j]);
                }
            }
            for j in 0..LANES {
                chunk[j] = T::from(100.0 * counts[j] as f64 / period as f64);
            }
        }
        for (row, w) in rows[full..].iter_mut().zip(x[full..].windows(period + 1)) {
            let less = w[..period].iter().filter(|&&v| v < w[period]).count();
            *row = T::from(100.0 * less as f64 / period as f64);
        }
    })
}

pub(super) trait Samples: WindowValue {
    fn runs(input: &[Self], window: usize, visit: impl FnMut(usize, &[f64]));
}

impl Samples for Option<f64> {
    fn runs(input: &[Self], window: usize, visit: impl FnMut(usize, &[f64])) {
        for_each_finite_run(input, window, visit);
    }
}

impl Samples for f64 {
    fn runs(input: &[Self], _: usize, mut visit: impl FnMut(usize, &[f64])) {
        visit(0, input);
    }
}

pub(super) fn distribution<T: Samples>(
    data: &[T],
    window: usize,
    compute: impl Fn(&[f64], &mut [T]) + Sync,
) -> Vec<T> {
    if window < 2 {
        return vec![T::default(); data.len()];
    }
    map_window_chunks(data, window, |_, input, rows| {
        T::runs(input, window, |start, x| {
            compute(x, &mut rows[start..start + x.len() + 1 - window]);
        });
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_series_preserves_overlapping_windows_and_restarts_after_gaps() {
        let mut prices: Vec<_> = (0..65_540).map(|i| Some(i as f64)).collect();
        prices[4100] = None;

        let values = median(&prices, 5);

        assert_eq!(values[2054], Some(2052.0));
        assert_eq!(&values[4100..4105], &[None; 5]);
        assert_eq!(values[4105], Some(4103.0));
        assert_eq!(values[65_539], Some(65_537.0));
    }

    const DATA: [Option<f64>; 9] = [
        Some(8.),
        Some(2.),
        Some(2.),
        Some(4.),
        None,
        Some(1.),
        Some(3.),
        Some(2.),
        Some(4.),
    ];
    #[test]
    fn rolling_ranks_match_sorted_windows_with_ties_and_partial_batches() {
        let prices: Vec<_> = (0..301).map(|i| ((i * 7) % 19) as f64).collect();
        for period in [2, 30, 100, 128, 129] {
            let (ranks, rank_start) = percentrank_dense(&prices, period).unwrap();
            let (quantiles, quantile_start) = percentile_dense(&prices, period, 50.).unwrap();
            assert_eq!((rank_start, quantile_start), (period, period - 1));
            for (i, window) in prices.windows(period + 1).enumerate() {
                let mut sorted = window[..period].to_vec();
                sorted.sort_unstable_by(f64::total_cmp);
                let less = sorted.partition_point(|&v| v < window[period]);
                assert_eq!(ranks[i + period], 100. * less as f64 / period as f64);
                assert_eq!(quantiles[i + period - 1], sorted[(period - 1) / 2]);
            }
        }
    }

    #[test]
    fn median_averages_both_middle_values() {
        assert_eq!(
            median(&DATA, 4),
            [
                None,
                None,
                None,
                Some(3.),
                None,
                None,
                None,
                None,
                Some(2.5)
            ]
        );
    }

    #[test]
    fn percentile_uses_the_nearest_rank_for_even_windows() {
        assert_eq!(
            percentile(&DATA, 4, 50.),
            [None, None, None, Some(2.), None, None, None, None, Some(2.)]
        );
    }

    #[test]
    fn batched_windows_keep_the_scalar_order_across_gaps_and_tails() {
        let mut data: Vec<_> = (0..131).map(|i| Some((i % 17) as f64 / 7.)).collect();
        data[56] = None;
        for indicator in [avgdev, crate::cg] {
            let values = indicator(&data, 11);
            for (w, value) in data.windows(11).zip(&values[10..]) {
                assert_eq!(*value, indicator(w, 11)[10]);
            }
        }
    }

    #[test]
    fn avgdev_recomputes_the_mean_after_a_gap() {
        assert_eq!(
            avgdev(&DATA, 4),
            [None, None, None, Some(2.), None, None, None, None, Some(1.)]
        );
    }

    #[test]
    fn percentrank_requires_three_prior_values() {
        assert_eq!(
            percentrank(&DATA, 3),
            [
                None,
                None,
                None,
                Some(200. / 3.),
                None,
                None,
                None,
                None,
                Some(100.)
            ]
        );
        assert_eq!(percentrank(&[Some(2.); 4], 3)[3], Some(0.));
    }
}
