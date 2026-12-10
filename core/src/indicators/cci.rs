use crate::indicators::ema::ema;

pub fn cci(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
    signal_period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let line = cci_line(highs, lows, closes, period);
    let signal = ema(&line, signal_period);

    (line, signal)
}

pub fn cci_line(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let len = highs.len();
    let mut result = vec![None; len];

    if len != lows.len() || len != closes.len() || len < period || period <= 1 {
        return result;
    }

    let mut typical_prices = Vec::with_capacity(len);
    let mut valid_typical_prices = Vec::with_capacity(len);
    for i in 0..len {
        match (highs[i], lows[i], closes[i]) {
            (Some(high), Some(low), Some(close)) => {
                typical_prices.push((high + low + close) / 3.0);
                valid_typical_prices.push(true);
            }
            _ => {
                typical_prices.push(0.0);
                valid_typical_prices.push(false);
            }
        }
    }

    // Expired prices must not contribute rounding errors to the window mean.
    let mut previous_suffixes = vec![0.0; period];
    let mut previous_origin = 0.0;
    let mut valid_start = 0usize;
    let mut same_price_count = 0usize;

    for (block_index, block) in typical_prices.chunks(period).enumerate() {
        let block_start = block_index * period;
        let origin = block[0];
        let mut prefix = 0.0;
        for (offset, &price) in block.iter().enumerate() {
            let i = block_start + offset;
            prefix += price - origin;
            if valid_typical_prices[i] {
                same_price_count = if i > 0 && price == typical_prices[i - 1] {
                    same_price_count + 1
                } else {
                    1
                };
            } else {
                valid_start = i + 1;
                same_price_count = 0;
            }

            if i + 1 - valid_start < period || same_price_count >= period {
                continue;
            }

            let tail = previous_suffixes.get(offset + 1).map_or(0.0, |suffix| {
                suffix + (previous_origin - origin) * (period - offset - 1) as f64
            });
            let mean_offset = (tail + prefix) / period as f64;
            let window = &typical_prices[i + 1 - period..=i];
            let mut deviations = [0.0; 4];
            let mut chunks = window.chunks_exact(4);
            for chunk in &mut chunks {
                for (sum, value) in deviations.iter_mut().zip(chunk) {
                    *sum += (value - origin - mean_offset).abs();
                }
            }
            let mean_deviation = (deviations.iter().sum::<f64>()
                + chunks
                    .remainder()
                    .iter()
                    .map(|value| (value - origin - mean_offset).abs())
                    .sum::<f64>())
                / period as f64;

            if mean_deviation != 0.0 {
                result[i] = Some((price - origin - mean_offset) / (0.015 * mean_deviation));
            }
        }

        previous_origin = block[block.len() - 1];
        let mut suffix = 0.0;
        for (slot, &price) in previous_suffixes.iter_mut().zip(block).rev() {
            suffix += price - previous_origin;
            *slot = suffix;
        }
    }

    result
}

pub fn cci_signal(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
    signal_period: usize,
) -> Vec<Option<f64>> {
    let line = cci_line(highs, lows, closes, period);
    ema(&line, signal_period)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_cci_extreme_three_price_window_stays_on_the_hundred_line() {
        for origin in [100.0, 100_000_000.0] {
            // Given
            let prices = [origin, origin, origin + 0.02].map(Some);
            // When
            let line = cci_line(&prices, &prices, &prices, 3);
            // Then
            assert!((line[2].unwrap() - 100.0).abs() < 1e-12);
        }
    }

    #[test]
    fn test_cci() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let high = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "h");
            let low = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "l");
            let close = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");
            let (result, signal) = cci(&high, &low, &close, 20, 9);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/cci_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "CCI test failed for symbol {}.",
                symbol
            );
            assert_eq!(signal, cci_signal(&high, &low, &close, 20, 9));
        }
    }

    #[test]
    fn test_cci_flat_window_is_missing_and_recovers() {
        // Given
        let prices = [Some(14864.666666666666), Some(0.3), Some(0.3), Some(0.5)];

        // When
        let line = cci_line(&prices, &prices, &prices, 2);

        // Then
        assert_eq!(line[2], None);
        assert!((line[3].unwrap() - 66.66666666666667).abs() < 1e-10);
    }

    #[test]
    fn test_cci_gap_invalidates_full_typical_price_window() {
        let highs = vec![Some(4.0), Some(6.0), None, Some(10.0), Some(12.0)];
        let lows = vec![Some(2.0), Some(2.0), None, Some(6.0), Some(8.0)];
        let closes = vec![Some(3.0), Some(4.0), None, Some(9.0), Some(11.0)];

        let result = round_vec(cci_line(&highs, &lows, &closes, 2), 8);

        assert_eq!(
            result,
            round_vec(
                vec![
                    None,
                    Some(66.66666666666667),
                    None,
                    None,
                    Some(66.66666666666667)
                ],
                8
            )
        );
    }

    #[test]
    fn test_cci_signal_follows_base_ema_contract() {
        let highs = vec![
            Some(4.0),
            Some(6.0),
            None,
            Some(10.0),
            Some(12.0),
            Some(14.0),
        ];
        let lows = vec![Some(2.0), Some(2.0), None, Some(6.0), Some(8.0), Some(10.0)];
        let closes = vec![
            Some(3.0),
            Some(4.0),
            None,
            Some(9.0),
            Some(11.0),
            Some(12.0),
        ];

        let line = cci_line(&highs, &lows, &closes, 2);
        let signal = cci_signal(&highs, &lows, &closes, 2, 2);
        let (composite_line, composite_signal) = cci(&highs, &lows, &closes, 2, 2);

        assert_eq!(signal, ema(&line, 2));
        assert_eq!(composite_line, line);
        assert_eq!(composite_signal, signal);
    }
}
