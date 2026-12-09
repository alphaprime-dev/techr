pub fn mfi(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    volumes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let mut mfi = vec![None; highs.len()];
    let len = highs.len();

    if len != lows.len()
        || len != closes.len()
        || len != volumes.len()
        || len <= period
        || period <= 1
    {
        return mfi;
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

    let money_flow_at = |i: usize| -> Option<(f64, f64)> {
        if i == 0 || !valid_typical_prices[i - 1] || !valid_typical_prices[i] {
            return None;
        }

        let prev_tp = typical_prices[i - 1];
        let curr_tp = typical_prices[i];
        let volume = volumes[i]?;
        let raw_money_flow = curr_tp * volume;

        if curr_tp < prev_tp {
            Some((0.0, raw_money_flow))
        } else if curr_tp > prev_tp {
            Some((raw_money_flow, 0.0))
        } else {
            Some((0.0, 0.0))
        }
    };

    let mut positive_sum = 0.0;
    let mut negative_sum = 0.0;
    let mut valid_count = 0usize;

    for i in 1..len {
        // Remove the outgoing flow first to match TA-Lib's floating-point rounding.
        if i > period {
            if let Some((positive, negative)) = money_flow_at(i - period) {
                positive_sum -= positive;
                negative_sum -= negative;
                valid_count -= 1;
            }
        }

        if let Some((positive, negative)) = money_flow_at(i) {
            positive_sum += positive;
            negative_sum += negative;
            valid_count += 1;
        }

        if i < period || valid_count != period {
            continue;
        }

        let total_flow = positive_sum + negative_sum;
        mfi[i] = Some(if total_flow < 1.0 {
            0.0
        } else {
            100.0 * (positive_sum / total_flow)
        });
    }

    mfi
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_mfi() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let high = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "h");
            let low = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "l");
            let close = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");
            let volume = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "v");
            let result = mfi(&high, &low, &close, &volume, 14);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/mfi_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "MFI test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_mfi_money_flow_boundaries() {
        // Expected values are from TA-Lib 0.6.4 with period 2.
        let cases = [
            (
                "ties between price changes",
                &[2.0, 4.0, 4.0, 2.0, 2.0, 2.0][..],
                &[0.0, 1.0, 10.0, 1.0, 10.0, 10.0][..],
                &[None, None, Some(100.0), Some(0.0), Some(0.0), Some(0.0)][..],
            ),
            (
                "zero volume followed by small positive flow",
                &[2.0, 4.0, 2.0, 4.0],
                &[0.0, 0.0, 0.0, 0.125],
                &[None, None, Some(0.0), Some(0.0)],
            ),
            (
                "total flow below, at, and above one",
                &[1.0, 2.0, 1.0, 2.0, 1.0],
                &[0.0, 0.125, 0.25, 0.375, 0.5],
                &[None, None, Some(0.0), Some(75.0), Some(60.0)],
            ),
            (
                "small flow after a large flow leaves the window",
                &[1.0, 2.0, 2.0, 3.0],
                &[0.0, 2.0_f64.powi(54), 0.0, 0.5],
                &[None, None, Some(100.0), Some(100.0)],
            ),
        ];

        for (scenario, prices, volumes, expected) in cases {
            let prices = prices.iter().copied().map(Some).collect::<Vec<_>>();
            let volumes = volumes.iter().copied().map(Some).collect::<Vec<_>>();

            let result = mfi(&prices, &prices, &prices, &volumes, 2);
            assert_eq!(result, expected, "{scenario}");
        }
    }

    #[test]
    fn test_mfi_resumes_after_missing_price_or_volume() {
        let prices = [
            Some(1.0),
            Some(2.0),
            Some(3.0),
            None,
            Some(4.0),
            Some(5.0),
            Some(6.0),
            Some(6.0),
            Some(7.0),
            Some(8.0),
        ];
        let mut volumes = [Some(1.0); 10];
        volumes[7] = None;

        let result = mfi(&prices, &prices, &prices, &volumes, 2);

        assert_eq!(
            result,
            [
                None,
                None,
                Some(100.0),
                None,
                None,
                None,
                Some(100.0),
                None,
                None,
                Some(100.0)
            ]
        );
    }
}
