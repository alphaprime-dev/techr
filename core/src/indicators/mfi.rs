pub fn mfi(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    volumes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let len = highs.len();
    let mut result = vec![None; len];
    if len != lows.len()
        || len != closes.len()
        || len != volumes.len()
        || len <= period
        || period <= 1
    {
        return result;
    }
    let typical_price_at = |i: usize| Some((highs[i]? + lows[i]? + closes[i]?) / 3.0);
    let mut previous_price = typical_price_at(0);
    let mut window: Vec<Option<(f64, f64)>> = vec![None; period];
    let mut slot_index = 0;
    let mut positive_sum = FlowTotal::default();
    let mut negative_sum = FlowTotal::default();
    let mut valid_count = 0;
    for i in 1..len {
        let slot = &mut window[slot_index];
        if let Some((positive, negative)) = slot.take() {
            positive_sum.remove(positive);
            negative_sum.remove(negative);
            valid_count -= 1;
        }
        let current_price = typical_price_at(i);
        if let (Some(prev), Some(price), Some(volume)) = (previous_price, current_price, volumes[i])
        {
            let flow = if price < prev {
                (0.0, price * volume)
            } else if price > prev {
                (price * volume, 0.0)
            } else {
                (0.0, 0.0)
            };
            positive_sum.add(flow.0);
            negative_sum.add(flow.1);
            *slot = Some(flow);
            valid_count += 1;
        }
        previous_price = current_price;
        slot_index += 1;
        if slot_index == period {
            slot_index = 0;
        }
        if valid_count == period {
            let total = positive_sum.total() + negative_sum.total();
            if total > 0.0 {
                result[i] = Some(100.0 * (positive_sum.total() / total));
            }
        }
    }
    result
}

#[derive(Default)]
struct FlowTotal {
    sum: f64,
    correction: f64,
    count: usize,
}

impl FlowTotal {
    fn add(&mut self, value: f64) {
        if value != 0.0 {
            self.count += 1;
            self.accumulate(value);
        }
    }

    fn remove(&mut self, value: f64) {
        if value != 0.0 {
            self.count -= 1;
            if self.count == 0 {
                *self = Self::default();
            } else {
                self.accumulate(-value);
            }
        }
    }

    fn total(&self) -> f64 {
        self.sum + self.correction
    }

    fn accumulate(&mut self, value: f64) {
        let next = self.sum + value;
        self.correction += if self.sum.abs() >= value.abs() {
            (self.sum - next) + value
        } else {
            (value - next) + self.sum
        };
        self.sum = next;
    }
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
        let cases = [
            (
                "ties between price changes",
                &[2.0, 4.0, 4.0, 2.0, 2.0, 2.0][..],
                &[0.0, 1.0, 10.0, 1.0, 10.0, 10.0][..],
                &[None, None, Some(100.0), Some(0.0), Some(0.0), None][..],
            ),
            (
                "zero volume followed by small positive flow",
                &[2.0, 4.0, 2.0, 4.0],
                &[0.0, 0.0, 0.0, 0.125],
                &[None, None, None, Some(100.0)],
            ),
            (
                "total flow below, at, and above one",
                &[1.0, 2.0, 1.0, 2.0, 1.0],
                &[0.0, 0.125, 0.25, 0.375, 0.5],
                &[None, None, Some(50.0), Some(75.0), Some(60.0)],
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
