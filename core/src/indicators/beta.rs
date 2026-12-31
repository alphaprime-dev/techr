use super::paired::paired;
use crate::utils::finite_window;

/// Return the regression slope of the second series' fractional returns against the first series'
/// returns.
pub fn beta(first: &[Option<f64>], second: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    paired(first, second, period, true)
}

/// Compute [`beta`] on contiguous inputs. Return values and warm-up length.
pub fn beta_dense(first: &[f64], second: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    finite_window(&[first, second], period).then(|| (paired(first, second, period, true), period))
}

composite_stream!(
    Beta,
    use super::super::paired::PairWindow;
    (first, second),
    (period: usize = 5 => DEFAULT_PERIOD), 1,
    { window: PairWindow = PairWindow::default() },
    |s| {
        s.window.update(first, second, s.period, true)
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beta_needs_two_returns_after_a_gap_and_handles_a_flat_base() {
        let first = [
            Some(1.),
            Some(2.),
            Some(2.),
            None,
            Some(4.),
            Some(4.),
            Some(4.),
        ];
        let second = [
            Some(1.),
            Some(3.),
            Some(3.),
            Some(2.),
            Some(1.),
            Some(1.),
            Some(2.),
        ];

        assert_eq!(
            beta(&first, &second, 2),
            [None, None, Some(2.), None, None, None, Some(0.)]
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
}
