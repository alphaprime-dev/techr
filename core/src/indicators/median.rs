use super::distribution::quantile;
use crate::utils::finite_window;

/// Return the rolling median, averaging the two middle values for even windows.
pub fn median(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    quantile(data, period, None)
}

/// Compute [`median`] on contiguous inputs. Return values and warm-up length.
pub fn median_dense(data: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    (period >= 2 && finite_window(&[data], period))
        .then(|| (quantile(data, period, None), period - 1))
}

composite_stream!(
    Median,
    use super::super::distribution::OrderWindow;
    (data), (period: usize = 30 => DEFAULT_PERIOD), 1,
    { prices: OrderWindow = OrderWindow::default() },
    |s| { s.prices.quantile(data, s.period, None) }
);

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
    fn median_averages_both_middle_values() {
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
            median(&prices, 4),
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
}
