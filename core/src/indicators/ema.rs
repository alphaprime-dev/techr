/// Computes an exponential moving average over an aligned nullable series.
///
/// The returned vector keeps the same length as the input and emits `None`
/// until `period` valid observations have been observed. Gaps emit `None`
/// without resetting the seed or EMA state.
pub fn ema(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    smooth(data.iter().copied(), period, 2.0 / (period as f64 + 1.0))
}

/// Wilder's moving average seeded by the first period of valid prices.
pub fn rma(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    smooth(data.iter().copied(), period, 1.0 / period as f64)
}

/// EMA of prices adjusted by the change over the lag interval.
pub fn zlema(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period <= 2 {
        return ema(data, period);
    }
    let lag = (period - 1) / 2;
    let adjusted = data.iter().enumerate().map(|(i, &price)| {
        let old = data[i.checked_sub(lag)?]?;
        Some(2.0 * price? - old)
    });
    smooth(adjusted, period, 2.0 / (period as f64 + 1.0))
}

fn smooth(
    data: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
    alpha: f64,
) -> Vec<Option<f64>> {
    if period == 1 {
        return data.map(|v| v.filter(|x| x.is_finite())).collect();
    }
    let mut result = vec![None; data.len()];
    if data.len() < period || period == 0 {
        return result;
    }
    let mut seeded_count = 0usize;
    let mut seed_sum = 0.0;
    let mut ema = None;

    for (idx, item) in data.enumerate() {
        let Some(value) = item.filter(|value| value.is_finite()) else {
            continue;
        };

        if let Some(current_ema) = ema {
            let next_ema = value * alpha + current_ema * (1.0 - alpha);
            ema = Some(next_ema);
            result[idx] = Some(next_ema);
            continue;
        }

        seed_sum += value;
        seeded_count += 1;
        if seeded_count == period {
            let initial_ema = seed_sum / period as f64;
            ema = Some(initial_ema);
            result[idx] = Some(initial_ema);
        }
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
