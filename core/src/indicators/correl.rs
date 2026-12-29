use super::paired::paired;
use crate::utils::finite_window;

/// Return the rolling Pearson correlation of two series, or zero when either has zero variance.
pub fn correl(first: &[Option<f64>], second: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    paired(first, second, period, false)
}

/// Compute [`correl`] on contiguous inputs. Return values and warm-up length.
pub fn correl_dense(first: &[f64], second: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    finite_window(&[first, second], period)
        .then(|| (paired(first, second, period, false), period - 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::super::test_samples::{X, Y};

    #[test]
    fn correl_recovers_after_a_gap_and_returns_zero_for_flat_prices() {
        assert_eq!(
            correl(&X, &Y, 2),
            [None, Some(1.), Some(0.), None, None, Some(0.), Some(0.)]
        );
    }
}
