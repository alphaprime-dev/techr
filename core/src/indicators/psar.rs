pub fn psar(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    increment: f64,
    initial_acceleration_factor: f64,
    max_acceleration_factor: f64,
) -> Vec<Option<f64>> {
    let len = highs.len();
    let mut result = vec![None; len];
    if len != lows.len() || len != closes.len() {
        return result;
    }
    let seed = (1..len).find_map(|i| {
        closes[i - 1]?;
        closes[i]?;
        Some((i, highs[i - 1]?, lows[i - 1]?, highs[i]?, lows[i]?))
    });
    let Some((start, first_high, first_low, second_high, second_low)) = seed else {
        return result;
    };
    let mut is_long = (second_high - first_high).max(0.0) >= (first_low - second_low).max(0.0);
    let mut extreme = if is_long { second_high } else { second_low };
    let mut sar = if is_long { first_low } else { first_high };
    let mut af = initial_acceleration_factor.min(max_acceleration_factor);
    let mut previous_high = second_high;
    let mut previous_low = second_low;
    for i in start..len {
        let (Some(high), Some(low)) = (highs[i], lows[i]) else {
            continue;
        };
        let reverses = if is_long { low <= sar } else { high >= sar };
        if reverses {
            sar = if is_long {
                extreme.max(previous_high).max(high)
            } else {
                extreme.min(previous_low).min(low)
            };
            is_long = !is_long;
            extreme = if is_long { high } else { low };
            af = initial_acceleration_factor.min(max_acceleration_factor);
        } else if (is_long && high > extreme) || (!is_long && low < extreme) {
            extreme = if is_long { high } else { low };
            af = (af + increment).min(max_acceleration_factor);
        }
        result[i] = Some(sar);
        sar += af * (extreme - sar);
        sar = if is_long {
            sar.min(previous_low).min(low)
        } else {
            sar.max(previous_high).max(high)
        };
        previous_high = high;
        previous_low = low;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_psar() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let high = testutils::load_data(&format!("../data/{}.json", symbol), "h")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let low = testutils::load_data(&format!("../data/{}.json", symbol), "l")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let close = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let result = psar(&high, &low, &close, 0.02, 0.02, 0.2);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/psar_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "PSAR test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_psar_starts_at_the_second_bar_and_reverses_on_touches() {
        let highs = [11.0, 12.0, 13.0, 14.0, 15.0].map(Some);
        let lows = [Some(9.0); 5];
        let closes = [Some(10.0); 5];

        let result = psar(&highs, &lows, &closes, 0.02, 0.02, 0.2);

        assert_eq!(result, [None, Some(12.0), Some(9.0), Some(14.0), Some(9.0)]);
    }

    #[test]
    fn test_psar_seeds_from_directional_movement() {
        let closes = [Some(10.0); 3];
        for (highs, lows, expected) in [
            (
                [11.0, 12.0, 11.0],
                [9.0, 7.0, 6.0],
                [None, Some(7.0), Some(12.0)],
            ),
            (
                [11.0, 12.0, 13.0],
                [9.0, 8.0, 10.0],
                [None, Some(12.0), Some(8.0)],
            ),
        ] {
            let result = psar(&highs.map(Some), &lows.map(Some), &closes, 0.02, 0.02, 0.2);
            assert_eq!(round_vec(result, 8), expected);
        }
    }

    #[test]
    fn test_psar_caps_and_resets_acceleration_on_reversal() {
        let highs = [
            11.0, 12.0, 20.0, 17.0, 16.0, 13.0, 14.0, 12.0, 11.0, 18.0, 19.0, 20.0,
        ]
        .map(Some);
        let lows = [
            9.0, 10.0, 12.0, 13.0, 12.0, 8.0, 7.0, 6.0, 5.0, 10.0, 11.0, 12.0,
        ]
        .map(Some);
        let closes = [Some(11.0); 12];

        let result = psar(&highs, &lows, &closes, 0.07, 0.03, 0.1);

        let expected = [None, Some(9.0)]
            .into_iter()
            .chain(
                [
                    9.09, 10.0, 11.0, 20.0, 19.64, 18.376, 17.1384, 5.0, 5.0, 6.4,
                ]
                .map(Some),
            )
            .collect::<Vec<_>>();
        assert_eq!(round_vec(result, 8), expected);
    }

    #[test]
    fn test_psar_gap_preserves_state_and_resumes_without_reseed() {
        let highs = [
            Some(20.0),
            Some(21.0),
            Some(10.0),
            Some(11.0),
            Some(12.0),
            None,
            Some(13.0),
            Some(14.0),
        ];
        let lows = highs.map(|high| high.map(|price| price - 2.0));
        let closes = [
            Some(19.0),
            None,
            Some(9.0),
            Some(10.0),
            None,
            None,
            Some(12.0),
            Some(13.0),
        ];

        let result = psar(&highs, &lows, &closes, 0.02, 0.02, 0.2);

        assert_eq!(
            result,
            vec![
                None,
                None,
                None,
                Some(8.0),
                Some(8.06),
                None,
                Some(8.217600000000001),
                Some(8.504544000000001),
            ]
        );
    }
}
