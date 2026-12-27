use crate::utils::{for_each_finite_run, map_window_chunks};

pub fn avgdev(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    distribution(data, period, |x, rows| {
        for (row, w) in rows.iter_mut().zip(x.windows(period)) {
            let mean = w.iter().sum::<f64>() / period as f64;
            *row = Some(w.iter().map(|v| (v - mean).abs()).sum::<f64>() / period as f64);
        }
    })
}

pub fn median(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    quantile(data, period, None)
}

/// Nearest-rank percentile on a scale from 0 to 100.0
pub fn percentile(data: &[Option<f64>], period: usize, percentile: f64) -> Vec<Option<f64>> {
    quantile(data, period, Some(percentile))
}

fn quantile(data: &[Option<f64>], period: usize, p: Option<f64>) -> Vec<Option<f64>> {
    if p.is_some_and(|v| !(0.0..=100.0).contains(&v)) {
        return vec![None; data.len()];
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
                    let from = sorted.partition_point(|&v| v < old);
                    let to = sorted.partition_point(|&v| v < new);
                    if new > old {
                        sorted.copy_within(from + 1..to, from);
                        sorted[to - 1] = new;
                    } else {
                        sorted.copy_within(to..from, to + 1);
                        sorted[to] = new;
                    }
                }
            }
            *row = Some(if average {
                (sorted[rank] + sorted[rank - 1]) * 0.5
            } else {
                sorted[rank]
            });
        }
    })
}

/// Share of the preceding prices strictly below the current price, in percent.
pub fn percentrank(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period < 2 || period >= data.len() {
        return vec![None; data.len()];
    }
    distribution(data, period + 1, |x, rows| {
        for (row, w) in rows.iter_mut().zip(x.windows(period + 1)) {
            let less = w[..period].iter().filter(|&&v| v < w[period]).count();
            *row = Some(100.0 * less as f64 / period as f64);
        }
    })
}

fn distribution(
    data: &[Option<f64>],
    window: usize,
    compute: impl Fn(&[f64], &mut [Option<f64>]) + Sync,
) -> Vec<Option<f64>> {
    if window < 2 {
        return vec![None; data.len()];
    }
    map_window_chunks(data, window, |_, input, rows| {
        for_each_finite_run(input, window, |start, x| {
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

    #[test]
    fn even_windows_distinguish_median_from_nearest_rank_after_a_gap() {
        let data = [
            Some(8.0),
            Some(2.0),
            Some(2.0),
            Some(4.0),
            None,
            Some(1.0),
            Some(3.0),
            Some(2.0),
            Some(4.0),
        ];
        for (values, first, last) in [
            (median(&data, 4), 3.0, 2.5),
            (percentile(&data, 4, 50.0), 2.0, 2.0),
        ] {
            assert_eq!(&values[..3], &[None; 3]);
            assert_eq!(values[3], Some(first));
            assert_eq!(&values[4..8], &[None; 4]);
            assert_eq!(values[8], Some(last));
        }
        assert_eq!(percentrank(&data, 3)[3], Some(200.0 / 3.0));
        assert_eq!(percentrank(&data, 3)[8], Some(100.0));
        assert_eq!(avgdev(&data, 4)[8], Some(1.0));
    }
}
