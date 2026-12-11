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

    let prices: Vec<_> = highs
        .iter()
        .zip(lows)
        .zip(closes)
        .map(|((&high, &low), &close)| Some((high? + low? + close?) / 3.0))
        .collect();
    for (window, point) in prices.windows(period).zip(&mut result[period - 1..]) {
        let Some(current) = window[period - 1] else {
            continue;
        };
        let mut sum = 0.0;
        let mut flat = true;
        let mut valid = true;
        for &price in window {
            let Some(price) = price else {
                valid = false;
                break;
            };
            flat &= price == current;
            sum += price;
        }
        if flat || !valid {
            continue;
        }

        let mean = sum / period as f64;
        let deviation: f64 = window
            .iter()
            .flatten()
            .map(|price| (price - mean).abs())
            .sum();
        let divisor = 0.015 * (deviation / period as f64);
        if divisor != 0.0 {
            *point = Some((current - mean) / divisor);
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
