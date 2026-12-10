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

    let mut valid_count = 0usize;
    let mut same_price_count = 0usize;

    for i in 0..len {
        if valid_typical_prices[i] {
            valid_count += 1;
            same_price_count = if i > 0 && typical_prices[i] == typical_prices[i - 1] {
                same_price_count + 1
            } else {
                1
            };
        } else {
            same_price_count = 0;
        }

        if i >= period && valid_typical_prices[i - period] {
            valid_count -= 1;
        }

        if i < period - 1 || valid_count != period || same_price_count >= period {
            continue;
        }

        let window = &typical_prices[i + 1 - period..=i];
        let mut sums = [0.0; 4];
        let mut chunks = window.chunks_exact(4);
        for chunk in &mut chunks {
            for (sum, value) in sums.iter_mut().zip(chunk) {
                *sum += value;
            }
        }
        let sma_tp =
            (sums.iter().sum::<f64>() + chunks.remainder().iter().sum::<f64>()) / period as f64;
        let mean_deviation = window
            .iter()
            .map(|&value| (value - sma_tp).abs())
            .sum::<f64>()
            / period as f64;

        if mean_deviation != 0.0 {
            result[i] = Some((typical_prices[i] - sma_tp) / (0.015 * mean_deviation));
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
