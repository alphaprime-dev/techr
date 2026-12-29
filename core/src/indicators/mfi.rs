pub fn mfi(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    volumes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let len = highs.len();

    if len != lows.len()
        || len != closes.len()
        || len != volumes.len()
        || len <= period
        || period <= 1
    {
        return vec![None; len];
    }
    let typical_price_at = |i: usize| typical(highs[i], lows[i], closes[i]);
    let mut previous_price = typical_price_at(0);
    let mut flows = Vec::with_capacity(len - 1);
    let mut result = Vec::with_capacity(len);
    for (i, &volume) in volumes.iter().enumerate().skip(1) {
        let current_price = typical_price_at(i);
        let preceding_price = std::mem::replace(&mut previous_price, current_price);
        if let Some(amounts) = flow(preceding_price, current_price, volume) {
            flows.push(amounts);
        } else {
            write_money_flows(&flows, period, i, &mut result);
            flows.clear();
        }
    }
    write_money_flows(&flows, period, len, &mut result);
    result.resize(len, None);
    result
}

fn typical(high: Option<f64>, low: Option<f64>, close: Option<f64>) -> Option<f64> {
    Some((high? + low? + close?) / 3.)
}

fn flow(previous: Option<f64>, current: Option<f64>, volume: Option<f64>) -> Option<(f64, f64)> {
    let (prev, price) = (previous?, current?);
    let amount = price * volume?;
    Some((
        if price > prev { amount } else { 0. },
        if price < prev { amount } else { 0. },
    ))
}

fn write_money_flows(
    flows: &[(f64, f64)],
    period: usize,
    end_exclusive: usize,
    result: &mut Vec<Option<f64>>,
) {
    const LANES: usize = 8;
    if flows.len() < period {
        return;
    }

    let window_count = flows.len() - period + 1;
    // Pad gaps and warm-up rows before appending this run’s complete windows.
    result.resize(end_exclusive - window_count, None);
    let batched = window_count / LANES * LANES;
    for start in (0..batched).step_by(LANES) {
        let end = start + period - 1;
        let mut sums = [(0.0, 0.0); LANES];
        for row in flows[start..end + LANES].windows(LANES) {
            for ((positive, negative), &(up, down)) in
                sums.iter_mut().zip(row.first_chunk::<LANES>().unwrap())
            {
                *positive += up;
                *negative += down;
            }
        }
        result.extend(sums.map(|(positive, negative)| flow_index(positive, negative)));
    }
    for window in flows[batched..].windows(period) {
        let (positive, negative) = window
            .iter()
            .fold((0.0, 0.0), |(pos, neg), &(up, down)| (pos + up, neg + down));
        result.push(flow_index(positive, negative));
    }
}

fn flow_index(positive: f64, negative: f64) -> Option<f64> {
    let total = positive + negative;
    (total > 0.0).then(|| (positive / total) * 100.0)
}

pub mod stream {
    use std::collections::VecDeque;
    #[derive(Clone)]
    pub struct Mfi {
        period: usize,
        previous: Option<f64>,
        flows: VecDeque<(f64, f64)>,
    }

    impl Default for Mfi {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Mfi {
        pub const DEFAULT_PERIOD: usize = 14;

        pub fn new(period: usize) -> Self {
            Self {
                period,
                previous: None,
                flows: VecDeque::new(),
            }
        }

        pub fn initialize(
            &mut self,
            high: &[Option<f64>],
            low: &[Option<f64>],
            close: &[Option<f64>],
            volume: &[Option<f64>],
        ) -> Vec<Option<f64>> {
            self.reset();
            if low.len() != high.len() || close.len() != high.len() || volume.len() != high.len() {
                return vec![None; high.len()];
            }

            (0..high.len())
                .map(|i| self.commit(high[i], low[i], close[i], volume[i]))
                .collect()
        }

        pub fn preview(
            &self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
        ) -> Option<f64> {
            let current = super::typical(high.into(), low.into(), close.into());
            self.index(super::flow(self.previous, current, volume.into())?)
        }

        pub fn commit(
            &mut self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
        ) -> Option<f64> {
            let high = high.into();
            let low = low.into();
            let close = close.into();
            let volume = volume.into();
            let current = super::typical(high, low, close);
            let previous = std::mem::replace(&mut self.previous, current);
            let Some(flow) = super::flow(previous, current, volume) else {
                self.flows.clear();
                return None;
            };
            if self.period <= 1 {
                return None;
            }
            let result = self.index(flow);
            self.flows.push_back(flow);
            if self.flows.len() == self.period {
                self.flows.pop_front();
            }
            result
        }

        fn index(&self, flow: (f64, f64)) -> Option<f64> {
            if self.period <= 1 || self.flows.len() + 1 != self.period {
                return None;
            }
            let (up, down) = self
                .flows
                .iter()
                .fold((0., 0.), |(u, d), &(a, b)| (u + a, d + b));
            super::flow_index(up + flow.0, down + flow.1)
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.period);
        }
    }
}

#[cfg(test)]
mod stream_tests {
    #[test]
    fn preview_and_commit_match_history_across_gaps() {
        let mut values = [2., 4., 3., 0., 2., 3., 2., 4., 5., 3., 6., 4., 5., 7.].map(Some);
        values[4] = None;
        let low = values.map(|x| x.map(|v| v * 0.5));
        let volume = values.map(|x| x.map(|v| v * 100.));
        let expected = super::mfi(&values, &low, &values, &volume, 2);
        let mut state = super::stream::Mfi::new(2);
        assert_eq!(state.initialize(&values, &low, &values, &volume), expected);
        state.reset();
        for i in 0..values.len() {
            let expected = super::mfi(&values[..=i], &low[..=i], &values[..=i], &volume[..=i], 2);
            let point = expected[i];
            assert_eq!(
                state.preview(values[i], low[i], values[i], volume[i]),
                point
            );
            assert_eq!(state.commit(values[i], low[i], values[i], volume[i]), point);
        }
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
