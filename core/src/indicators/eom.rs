pub fn eom(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    volumes: &[Option<f64>],
    period: usize,
    signal_period: usize,
    scale: f64,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let eom_line = eom_line(highs, lows, volumes, period, scale);
    let signal = eom_sma(eom_line.iter().copied(), signal_period);

    (eom_line, signal)
}

pub fn eom_signal(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    volumes: &[Option<f64>],
    period: usize,
    signal_period: usize,
    scale: f64,
) -> Vec<Option<f64>> {
    eom(highs, lows, volumes, period, signal_period, scale).1
}

pub fn eom_line(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    volumes: &[Option<f64>],
    period: usize,
    scale: f64,
) -> Vec<Option<f64>> {
    let len = highs.len();
    if len != lows.len() || len != volumes.len() || len <= period {
        return vec![None; len];
    }

    let raw_values = (0..len).map(|i| {
        let previous = i.checked_sub(1)?;
        raw_eom(
            highs[previous]?,
            lows[previous]?,
            highs[i]?,
            lows[i]?,
            volumes[i]?,
            scale,
        )
    });
    eom_sma(raw_values, period)
}

fn eom_sma(values: impl ExactSizeIterator<Item = Option<f64>>, period: usize) -> Vec<Option<f64>> {
    let len = values.len();
    let mut result = vec![None; len];
    if period == 0 || len < period {
        return result;
    }

    let mut window = vec![None; period];
    let mut sum = 0.0;
    let mut valid_count = 0;

    for (i, value) in values.enumerate() {
        let slot = &mut window[i % period];
        if let Some(outgoing) = *slot {
            sum -= outgoing;
            valid_count -= 1;
        }

        *slot = value;
        if let Some(raw) = value {
            sum += raw;
            valid_count += 1;
        }

        if valid_count == period {
            result[i] = Some(sum / period as f64);
        }
    }

    result
}

fn raw_eom(
    prev_high: f64,
    prev_low: f64,
    high: f64,
    low: f64,
    volume: f64,
    scale: f64,
) -> Option<f64> {
    let range = high - low;
    if range == 0.0 || volume == 0.0 {
        return Some(0.0);
    }

    let box_ratio = (volume / scale) / range;
    if box_ratio == 0.0 {
        return Some(0.0);
    }

    let distance = (high + low) / 2.0 - (prev_high + prev_low) / 2.0;
    let raw = distance / box_ratio;
    raw.is_finite().then_some(raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    /// Verifies the standard EOM outputs against fixture data.
    #[test]
    fn test_eom() {
        // Given
        let test_cases = vec!["005930", "TSLA"];

        // When
        for symbol in test_cases {
            let highs = testutils::load_data(&format!("../data/{}.json", symbol), "h")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let lows = testutils::load_data(&format!("../data/{}.json", symbol), "l")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let volumes = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();

            let (eom, signal) = eom(&highs, &lows, &volumes, 14, 3, 10000.0);

            let expected_eom = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/eom_line_{}.json",
                symbol
            ));
            let expected_signal = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/eom_signal_{}.json",
                symbol
            ));

            // Then
            assert_eq!(
                round_vec(eom, 8),
                round_vec(expected_eom, 8),
                "EOM line test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(signal, 8),
                round_vec(expected_signal, 8),
                "EOM signal test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_eom_gap_invalidates_sma_window_until_full_valid_window_returns() {
        let highs = [
            Some(10.0),
            Some(12.0),
            Some(14.0),
            None,
            Some(16.0),
            Some(18.0),
            Some(20.0),
            Some(22.0),
            Some(24.0),
            Some(26.0),
        ];
        let lows = highs.map(|high| high.map(|price| price - 2.0));
        let mut volumes = [Some(100.0); 10];
        volumes[7] = None;

        let result = eom_line(&highs, &lows, &volumes, 2, 100.0);

        assert_eq!(
            result,
            [
                None,
                None,
                Some(4.0),
                None,
                None,
                None,
                Some(4.0),
                None,
                None,
                Some(4.0)
            ]
        );
    }

    #[test]
    fn test_eom_uses_flat_and_zero_volume_bars_in_aligned_windows() {
        let highs = [10.0, 12.0, 14.0, 16.0, 18.0, 22.0].map(Some);
        let lows = [8.0, 10.0, 14.0, 14.0, 16.0, 20.0].map(Some);
        let volumes = [100.0, 100.0, 100.0, 100.0, 0.0, 100.0].map(Some);

        let result = eom_line(&highs, &lows, &volumes, 2, 100.0);

        assert_eq!(
            result,
            [None, None, Some(2.0), Some(1.0), Some(1.0), Some(4.0)]
        );
    }

    #[test]
    fn test_eom_period_one_preserves_small_raw_values_following_a_large_value() {
        let highs = [2.0, 3.0, 4.0, 5.0].map(Some);
        let lows = [0.0, 1.0, 2.0, 3.0].map(Some);
        let volumes = [1.0, 2.0_f64.powi(-54), 2.0, 2.0].map(Some);

        let (line, signal) = eom(&highs, &lows, &volumes, 1, 1, 1.0);

        let expected = [None, Some(2.0_f64.powi(55)), Some(1.0), Some(1.0)];
        assert_eq!(line, expected);
        assert_eq!(signal, expected);
    }
}
