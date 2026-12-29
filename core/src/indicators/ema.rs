/// Computes an exponential moving average over an aligned nullable series.
///
/// The returned vector keeps the same length as the input and emits `None`
/// until `period` valid observations have been observed. Gaps emit `None`
/// without resetting the seed or EMA state.
pub fn ema(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    smooth(
        0,
        data.iter().copied().map(|v| v.filter(|x| x.is_finite())),
        period,
        2.0 / (period as f64 + 1.0),
    )
}

pub(super) fn smooth<O: Default + From<f64> + Clone>(
    offset: usize,
    data: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
    alpha: f64,
) -> Vec<O> {
    if period == 1 && offset == 0 {
        return data.map(|v| v.map(O::from).unwrap_or_default()).collect();
    }
    let mut result = vec![O::default(); offset + data.len()];
    if period == 0 || period > data.len() {
        return result;
    }
    let mut rows = data.enumerate().filter_map(|(i, v)| Some((i, v?)));
    let mut sum = 0.;
    for _ in 1..period {
        let Some((_, price)) = rows.next() else {
            return result;
        };
        sum += price;
    }
    let Some((i, price)) = rows.next() else {
        return result;
    };
    let mut ema = (sum + price) / period as f64;
    result[offset + i] = O::from(ema);
    for (i, price) in rows {
        ema = price * alpha + ema * (1. - alpha);
        result[offset + i] = O::from(ema);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    /// Verifies the standard EMA output against fixture data.
    #[test]
    fn test_ema() {
        // Given
        let test_cases = vec!["005930", "TSLA"];

        // When
        for symbol in test_cases {
            let input = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");
            let result = ema(&input, 20);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/ema_{}.json",
                symbol
            ));

            // Then
            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "EMA test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_ema_period_one_preserves_finite_values_and_gaps() {
        let input = [
            Some(f64::NAN),
            Some(42.0),
            Some(f64::INFINITY),
            None,
            Some(f64::NEG_INFINITY),
        ];

        assert_eq!(ema(&input, 1), vec![None, Some(42.0), None, None, None]);
    }

    #[test]
    fn test_ema_with_prefix_gap() {
        let aligned = vec![None, None, Some(1.0), Some(2.0), Some(3.0), Some(4.0)];
        let expected = vec![None, None, None, Some(1.5), Some(2.5), Some(3.5)];

        let result = ema(&aligned, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_ema_with_interior_gaps_resumes_from_prior_state() {
        let aligned = vec![None, None, Some(1.0), Some(2.0), None, Some(3.0), Some(4.0)];
        let expected = vec![None, None, None, Some(1.5), None, Some(2.5), Some(3.5)];

        let result = ema(&aligned, 2);

        assert_eq!(result, expected);
    }
}
