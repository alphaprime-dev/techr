/// Computes a simple moving average over an aligned nullable series.
///
/// The returned vector keeps the same length as the input and emits `None`
/// until the first full `period` window has been observed.
pub fn sma(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    sma_impl(data, period)
}

impl super::FinitePrices<'_> {
    /// Return the simple moving average and the number of leading rows to mask.
    pub fn sma(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        (period > 0 && period <= self.0.len()).then(|| (sma_impl(self.0, period), period - 1))
    }
}

fn sma_impl<T: crate::utils::WindowValue>(data: &[T], period: usize) -> Vec<T> {
    let mut result = vec![T::default(); data.len()];
    if period == 0 {
        return result;
    }
    let mut sum = 0.0;
    let mut run = 0;
    let mut last_nonzero_end = 0;
    for (i, value) in data.iter().enumerate() {
        let Some(value) = (*value).into() else {
            sum = 0.0;
            run = 0;
            continue;
        };
        run += 1;
        if value != 0. {
            last_nonzero_end = i + 1;
        }
        sum += value;
        if run >= period {
            result[i] = T::from(sum / period as f64);
            let start = i + 1 - period;
            sum = crate::utils::remaining_sum(
                sum,
                data[start].into().unwrap(),
                last_nonzero_end <= start + 1,
                || data[start + 1..=i].iter().copied().filter_map(Into::into),
            );
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    /// Verifies the standard SMA output against fixture data.
    #[test]
    fn test_sma() {
        // Given
        let test_cases = vec!["005930", "TSLA"];

        // When
        for symbol in test_cases {
            let input = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");
            let result = sma(&input, 20);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/sma_{}.json",
                symbol
            ));

            // Then
            assert_eq!(
                round_vec(result, 8),
                expected,
                "SMA test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_sma_with_prefix_gap() {
        let aligned = vec![None, None, Some(1.0), Some(2.0), Some(3.0), Some(4.0)];
        let expected = vec![None, None, None, Some(1.5), Some(2.5), Some(3.5)];

        let result = sma(&aligned, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_sma_with_interior_gap_invalidates_window() {
        let aligned = vec![Some(1.0), Some(2.0), None, Some(4.0), Some(5.0)];
        let expected = vec![None, Some(1.5), None, None, Some(4.5)];

        let result = sma(&aligned, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_sma_full_window_invalidation() {
        let aligned = vec![Some(1.0), None, None, Some(4.0)];
        let expected = vec![None, None, None, None];

        let result = sma(&aligned, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn sma_clears_fractional_residue_in_zero_windows() {
        let prices = [0.1, 0.2, 0., 0., 1e-30].map(Some);
        assert_eq!(&sma(&prices, 2)[3..], &[Some(0.), Some(5e-31)]);
        assert_eq!(sma(&[0.1, 0.2, 0., 1e-30].map(Some), 2)[3], Some(5e-31));
    }
}
