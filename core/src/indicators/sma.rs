/// Computes the chart SMA over a full price history.
pub fn sma(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut result = vec![None; data.len()];
    if period == 0 || data.len() < period {
        return result;
    }

    let first = period - 1;
    let mut sum = data[..first]
        .iter()
        .map(|value| value.unwrap_or(0.0))
        .sum::<f64>();
    for i in first..data.len() {
        // The chart skips both updates when the current close is missing.
        if let Some(close) = data[i] {
            sum += close;
            result[i] = Some(sum / period as f64);
            sum -= data[i - first].unwrap_or(0.0);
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
        let expected = vec![None, None, Some(0.5), Some(1.5), Some(2.5), Some(3.5)];

        let result = sma(&aligned, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_sma_skips_updates_on_missing_close() {
        let aligned = vec![Some(1.0), Some(2.0), None, Some(4.0), Some(5.0)];
        let expected = vec![None, Some(1.5), None, Some(3.0), Some(5.5)];

        let result = sma(&aligned, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_sma_retains_sum_across_consecutive_gaps() {
        let aligned = vec![Some(1.0), None, None, Some(4.0)];
        let expected = vec![None, None, None, Some(2.5)];

        let result = sma(&aligned, 2);

        assert_eq!(result, expected);
    }
}
