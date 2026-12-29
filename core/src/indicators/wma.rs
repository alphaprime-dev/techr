use crate::utils::{
    can_sum_integer_prices_exactly, for_each_valid_window_sum, rolling_weighted_mean_strict,
};

pub fn wma(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let period = period.min(data.len());
    if period == 0 {
        return vec![None; data.len()];
    }
    let denominator = ((period as f64 + 1.0) / 2.0) * period as f64;
    if period.checked_mul(period + 1).is_some() && can_sum_integer_prices_exactly(data, denominator)
    {
        return rolling_weighted_mean_strict(data, period);
    }

    let mut result = vec![None; data.len()];
    let weights: Vec<_> = (1..=period).map(|weight| weight as f64).collect();
    for_each_valid_window_sum(
        data,
        period,
        |i, value| value * weights[i],
        |i, _, weighted| result[i] = Some(weighted / denominator),
    );
    result
}

pub mod stream {

    #[derive(Clone)]
    pub struct Wma {
        period: usize,
        window: std::collections::VecDeque<Option<f64>>,
    }

    impl Default for Wma {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Wma {
        pub const DEFAULT_PERIOD: usize = 30;

        pub fn new(period: usize) -> Self {
            Self {
                period,
                window: Default::default(),
            }
        }

        pub fn initialize(&mut self, data: &[Option<f64>]) -> Vec<Option<f64>> {
            self.reset();
            let start = data.len().saturating_sub(self.period.saturating_sub(1));
            self.window.extend(&data[start..]);
            super::wma(data, self.period)
        }

        pub fn preview(&self, value: impl Into<Option<f64>>) -> Option<f64> {
            if self.period == 0 {
                return None;
            }
            // The batch period is capped at the available history.
            let len = (self.window.len() + 1) as f64;
            let sum = self
                .window
                .iter()
                .copied()
                .chain([value.into()])
                .enumerate()
                .try_fold(0., |sum, (i, v)| Some(sum + v? * (i + 1) as f64))?;
            Some(sum / ((len + 1.) / 2. * len))
        }

        pub fn commit(&mut self, value: impl Into<Option<f64>>) -> Option<f64> {
            let value = value.into();
            let result = self.preview(value);
            if self.period > 1 {
                self.window.push_back(value);
                if self.window.len() == self.period {
                    self.window.pop_front();
                }
            }
            result
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.period);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn stream_tracks_latest_average_through_gaps_and_reinitialization() {
        let data = [
            Some(0.),
            Some(2.),
            Some(3.),
            None,
            Some(5.),
            Some(6.),
            Some(7.),
            Some(0.),
        ];
        for period in [0, 1, 3, 10] {
            let mut state = super::stream::Wma::new(period);
            for (i, &v) in data.iter().enumerate() {
                let expected = super::wma(&data[..=i], period)[i];
                state.preview(500.);
                assert_eq!(state.preview(v), expected);
                assert_eq!(state.commit(v), expected);
            }
            assert_eq!(state.initialize(&data[..6]), super::wma(&data[..6], period));
            assert_eq!(state.commit(7.), super::wma(&data[..7], period)[6]);
        }
    }

    #[test]
    fn test_wma() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let input = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");
            let result = wma(&input, 20);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/wma_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                expected,
                "WMA test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_wma_with_prefix_gap() {
        let aligned = vec![None, Some(1.0), Some(2.0), Some(3.0)];
        let expected = vec![None, None, Some(5.0 / 3.0), Some(8.0 / 3.0)];

        let result = wma(&aligned, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_wma_with_interior_gap_invalidates_window() {
        let aligned = vec![Some(1.0), Some(2.0), None, Some(4.0), Some(5.0)];
        let expected = vec![None, Some(5.0 / 3.0), None, None, Some(14.0 / 3.0)];

        let result = wma(&aligned, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_wma_full_window_invalidation() {
        let aligned = vec![Some(1.0), None, None, Some(4.0)];
        let expected = vec![None, None, None, None];

        let result = wma(&aligned, 2);

        assert_eq!(result, expected);
    }
}
