use crate::utils::{for_each_valid_window_batch, sum_window_batch, WINDOW_BATCH_SIZE};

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
    for_each_valid_window_batch(&prices, period, |i, values| {
        if values.len() == period {
            let current = values[period - 1];
            if values.iter().all(|&price| price == current) {
                return;
            }
            let mean = values.iter().sum::<f64>() / period as f64;
            let deviation = values.iter().map(|price| (price - mean).abs()).sum();
            result[i] = cci_point(current, mean, deviation, period);
            return;
        }

        if values[0] == values[values.len() - 1] && values.iter().all(|&price| price == values[0]) {
            return;
        }

        let flat: [bool; WINDOW_BATCH_SIZE] = std::array::from_fn(|lane| {
            let window = &values[lane..lane + period];
            let current = window[period - 1];
            window[0] == current && window.iter().all(|&price| price == current)
        });
        if flat.iter().all(|&same| same) {
            return;
        }
        let means = sum_window_batch(values, -0.0, |_, price| price).map(|sum| sum / period as f64);
        let deviations = sum_window_batch(values, -0.0, |lane, price| (price - means[lane]).abs());
        for lane in 0..WINDOW_BATCH_SIZE {
            if !flat[lane] {
                result[i + lane] = cci_point(
                    values[lane + period - 1],
                    means[lane],
                    deviations[lane],
                    period,
                );
            }
        }
    });

    result
}

fn cci_point(current: f64, mean: f64, deviation: f64, period: usize) -> Option<f64> {
    let divisor = 0.015 * (deviation / period as f64);
    (divisor != 0.0).then(|| (current - mean) / divisor)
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

composite_stream!(
    Cci,
    use crate::stream::Ema;
    (highs, lows, closes),
    (period: usize = 14 => DEFAULT_PERIOD, signal_period: usize = 9 => DEFAULT_SIGNAL_PERIOD),
    2,
    {
        prices: std::collections::VecDeque<Option<f64>> = Default::default(),
        signal: Ema = Ema::new(signal_period),
    },
    |s| {
        let price = highs
            .zip(lows)
            .zip(closes)
            .map(|((h, l), c)| (h + l + c) / 3.);
        s.prices.push_back(price);
        if s.prices.len() > s.period {
            s.prices.pop_front();
        }
        let v = (|| {
            if s.period <= 1 || s.prices.len() != s.period || s.prices.iter().all(|p| *p == price) {
                return None;
            }
            let mean = s.prices.iter().copied().sum::<Option<f64>>()? / s.period as f64;
            let dev = s.prices.iter().flatten().map(|p| (p - mean).abs()).sum();
            super::cci_point(price?, mean, dev, s.period)
        })();
        (v, s.signal.commit(v))
    }
);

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
