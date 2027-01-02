use crate::utils::{
    can_sum_integer_prices_exactly, for_each_valid_window_sum, rolling_mean_strict,
};

pub fn disparity(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period == 0 || period > data.len() {
        return vec![None; data.len()];
    }

    if can_sum_integer_prices_exactly(data, period as f64 + 1.0) {
        let mut result = rolling_mean_strict(data, period);
        for (point, &close) in result.iter_mut().zip(data) {
            *point = close
                .zip(*point)
                .and_then(|(close, mean)| (mean != 0.0).then(|| (close / mean) * 100.0));
        }
        return result;
    }

    let mut result = vec![None; data.len()];
    for_each_valid_window_sum(
        data,
        period,
        |_, value| value,
        |i, close, sum| {
            let mean = sum / period as f64;
            if mean != 0.0 {
                result[i] = Some((close / mean) * 100.0);
            }
        },
    );

    result
}

composite_stream!(
    Disparity,
    use super::super::rolling::PriceMean;
    (data), (period: usize = 20 => DEFAULT_PERIOD), 1,
    {
        mean: PriceMean = PriceMean::default(),
    },
    |s| {
        let mean = s.mean.update(data, s.period)?;
        (mean != 0.).then_some(data? / mean * 100.)
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_disparity() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let close = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");
            let result = disparity(&close, 20);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/disparity_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "Disparity test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_disparity_with_interior_gap_invalidates_window() {
        let input = vec![Some(1.0), Some(2.0), None, Some(4.0), Some(5.0)];
        let expected = vec![
            None,
            Some(133.33333333333331),
            None,
            None,
            Some(111.11111111111111),
        ];

        let result = disparity(&input, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_disparity_full_window_invalidation() {
        let input = vec![None, Some(2.0), None, Some(4.0)];

        let result = disparity(&input, 2);

        assert_eq!(result, vec![None, None, None, None]);
    }
}
