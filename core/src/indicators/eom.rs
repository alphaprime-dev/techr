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

    let mut previous_midpoint = None;
    let raw_values = highs
        .iter()
        .zip(lows)
        .zip(volumes)
        .map(|((&high, &low), &volume)| {
            let (Some(high), Some(low)) = (high, low) else {
                previous_midpoint = None;
                return None;
            };
            let midpoint = (high + low) / 2.0;
            let previous = previous_midpoint.replace(midpoint)?;
            raw_eom(midpoint - previous, high - low, volume?, scale)
        });
    eom_sma(raw_values, period)
}

fn eom_sma(values: impl ExactSizeIterator<Item = Option<f64>>, period: usize) -> Vec<Option<f64>> {
    let len = values.len();
    let mut result = vec![None; len];
    if period == 0 || len < period {
        return result;
    }

    let mut window = vec![0.0; period];
    let mut sum = 0.0;
    let mut valid_start = 0;
    let mut last_nonzero_end = 0;
    let mut slot_index = 0;

    for (i, (value, result)) in values.zip(&mut result).enumerate() {
        let slot = &mut window[slot_index];
        slot_index += 1;
        if slot_index == period {
            slot_index = 0;
        }
        sum -= *slot;
        *slot = value.unwrap_or(0.0);
        if let Some(value) = value {
            sum += value;
            if value != 0.0 {
                last_nonzero_end = i + 1;
            }
        } else {
            valid_start = i + 1;
        }

        let end = i + 1;
        if last_nonzero_end <= end.saturating_sub(period) {
            sum = 0.0;
        }
        if end - valid_start >= period {
            *result = Some(sum / period as f64);
        }
    }

    result
}

fn raw_eom(distance: f64, range: f64, volume: f64, scale: f64) -> Option<f64> {
    if range == 0.0 || volume == 0.0 {
        return Some(0.0);
    }

    let box_ratio = (volume / scale) / range;
    if box_ratio == 0.0 {
        return Some(0.0);
    }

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

    #[test]
    fn test_eom_returns_exact_zero_after_nonzero_observations_leave() {
        // Given
        let highs = [1.5, 2.5, 3.5, 4.5, 4.5, 4.5, 4.5, 4.5, 4.5, 5.5].map(Some);
        let lows = [0.5, 1.5, 2.5, 3.5, 3.5, 3.5, 3.5, 3.5, 3.5, 4.5].map(Some);
        let volumes = [1.0, 10.0, 5.0, 10.0 / 3.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0].map(Some);

        // When
        let (line, signal) = eom(&highs, &lows, &volumes, 3, 3, 1.0);

        // Then
        assert_eq!(line[6..9], [Some(0.0); 3]);
        assert_eq!(signal[8], Some(0.0));
        assert_eq!(line[9], Some(1.0 / 3.0));
    }
}
