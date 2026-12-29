pub fn aroon(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    (
        aroon_up(highs, lows, period),
        aroon_down(highs, lows, period),
    )
}

pub fn aroon_up(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    aroon_side::<true>(highs, lows, period)
}

pub fn aroon_down(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    aroon_side::<false>(lows, highs, period)
}

fn aroon_side<const MAX: bool>(
    data: &[Option<f64>],
    other: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let mut result = vec![None; data.len()];
    if period > 0 && period < data.len() && data.len() == other.len() {
        crate::utils::for_each_extreme::<MAX>(data, other, period + 1, |i, index| {
            result[i] = Some((index - (i - period)) as f64 * 100.0 / period as f64);
        });
    }
    result
}

window_stream!(Aroon, aroon, (highs, lows), (period: usize = 14 => DEFAULT_PERIOD), period, 2);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_aroon() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let highs = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "h");
            let lows = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "l");
            let (aroon_up, aroon_down) = aroon(&highs, &lows, 25);

            let expected_up = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/aroon_up_{}.json",
                symbol
            ));
            let expected_down = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/aroon_down_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(aroon_up, 8),
                round_vec(expected_up, 8),
                "Aroon Up test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(aroon_down, 8),
                round_vec(expected_down, 8),
                "Aroon Down test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_aroon_gap_invalidates_full_extrema_window() {
        let highs = vec![
            Some(1.0),
            Some(5.0),
            Some(7.0),
            Some(4.0),
            Some(3.0),
            Some(6.0),
        ];
        let lows = vec![Some(6.0), Some(2.0), None, Some(3.0), Some(1.0), Some(2.0)];

        let (up, down) = aroon(&highs, &lows, 2);

        assert_eq!(up, vec![None, None, None, None, None, Some(100.0)]);
        assert_eq!(down, vec![None, None, None, None, None, Some(50.0)]);
    }
}
