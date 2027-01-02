use super::distribution::{distribution, Samples};
use crate::utils::finite_window;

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

composite_stream!(
    Percentrank,
    use super::super::distribution::OrderWindow;
    (data), (period: usize = 100 => DEFAULT_PERIOD), 1,
    { prices: OrderWindow = OrderWindow::default() },
    |s| { s.prices.rank(data, s.period) }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::percentile_dense;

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
    fn percentrank_requires_three_prior_values() {
        let prices = [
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

        assert_eq!(
            percentrank(&prices, 3),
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
