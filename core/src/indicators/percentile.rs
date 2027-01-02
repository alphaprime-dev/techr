use super::distribution::quantile;
use crate::utils::finite_window;

/// Return the rolling nearest-rank percentile on a scale from 0 to 100.
pub fn percentile(data: &[Option<f64>], period: usize, percentile: f64) -> Vec<Option<f64>> {
    quantile(data, period, Some(percentile))
}

/// Compute [`percentile`] on contiguous inputs. Return values and warm-up length.
pub fn percentile_dense(data: &[f64], period: usize, p: f64) -> Option<(Vec<f64>, usize)> {
    (period >= 2 && (0.0..=100.0).contains(&p) && finite_window(&[data], period))
        .then(|| (quantile(data, period, Some(p)), period - 1))
}

composite_stream!(
    Percentile,
    use super::super::distribution::OrderWindow;
    (data), (period: usize = 100 => DEFAULT_PERIOD, percentile: f64 = 50.0 => DEFAULT_PERCENTILE), 1,
    { prices: OrderWindow = OrderWindow::default() },
    |s| { s.prices.quantile(data, s.period, Some(s.percentile)) }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_uses_the_nearest_rank_for_even_windows() {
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
            percentile(&prices, 4, 50.),
            [None, None, None, Some(2.), None, None, None, None, Some(2.)]
        );
    }
}
