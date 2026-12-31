use super::Series;
use crate::utils::{
    can_sum_integer_prices_exactly, for_each_rolling_mean_strict, for_each_valid_window_sum,
};

pub fn env(data: &[Option<f64>], period: usize, shift_percentage: f64) -> (Series, Series, Series) {
    let len = data.len();
    let mut env_upper = vec![None; len];
    let mut env_lower = vec![None; len];
    let mut sma_values = vec![None; len];

    let shift = shift_percentage / 100.0;
    for_each_mean(data, period, |i, mean| {
        sma_values[i] = Some(mean);
        env_upper[i] = Some(mean * (1.0 + shift));
        env_lower[i] = Some(mean * (1.0 - shift));
    });

    (env_upper, sma_values, env_lower)
}

pub fn env_upper(data: &[Option<f64>], period: usize, shift_percentage: f64) -> Vec<Option<f64>> {
    env_band(data, period, 1.0 + shift_percentage / 100.0)
}

pub fn env_middle(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    env_band(data, period, 1.0)
}

pub fn env_lower(data: &[Option<f64>], period: usize, shift_percentage: f64) -> Vec<Option<f64>> {
    env_band(data, period, 1.0 - shift_percentage / 100.0)
}

fn env_band(data: &[Option<f64>], period: usize, factor: f64) -> Vec<Option<f64>> {
    let mut result = vec![None; data.len()];
    for_each_mean(data, period, |i, mean| result[i] = Some(mean * factor));
    result
}

fn for_each_mean(data: &[Option<f64>], period: usize, mut visit: impl FnMut(usize, f64)) {
    if period == 0 || period > data.len() {
        return;
    }
    if can_sum_integer_prices_exactly(data, period as f64 + 1.0) {
        for_each_rolling_mean_strict(data, period, visit);
        return;
    }

    for_each_valid_window_sum(
        data,
        period,
        |_, value| value,
        |i, _, sum| visit(i, sum / period as f64),
    );
}

// Opposite signs can cancel to exactly zero in one summation order but not
// another. Keep the original bars to replay just those windows in batch order.
#[derive(Clone, Default)]
pub(super) struct SignedWindow {
    values: super::history::History<f64>,
    positive: usize,
    negative: usize,
}

impl SignedWindow {
    pub(super) fn update(
        &mut self,
        value: Option<f64>,
        period: usize,
    ) -> Option<impl DoubleEndedIterator<Item = f64> + '_> {
        let Some(value) = value else {
            self.values.clear();
            self.positive = 0;
            self.negative = 0;
            return None;
        };
        if let Some(old) = self.values.lag(value, period) {
            self.positive -= usize::from(old > 0.);
            self.negative -= usize::from(old < 0.);
        }
        self.positive += usize::from(value > 0.);
        self.negative += usize::from(value < 0.);
        (self.values.len() == period && self.positive > 0 && self.negative > 0)
            .then(|| self.values.iter().copied())
    }
}

#[derive(Clone, Default)]
pub(super) struct PriceMean {
    window: SignedWindow,
    sums: super::statistics::Block<f64>,
}

impl PriceMean {
    pub(super) fn update(&mut self, data: Option<f64>, period: usize) -> Option<f64> {
        if period == 0 {
            return None;
        }
        let mixed = self.window.update(data, period);
        let sum = self.sums.update(period, data, |a, b| a + b)?;
        Some(mixed.map_or(sum, |rows| rows.sum()) / period as f64)
    }
}

composite_stream!(
    Env,
    use super::PriceMean;
    (data), (period: usize = 20 => DEFAULT_PERIOD, shift_percentage: f64 = 5.0 => DEFAULT_SHIFT_PERCENTAGE), 3,
    {
        mean: PriceMean = PriceMean::default(),
    },
    |s| {
        let mean = s.mean.update(data, s.period);
        let shift = s.shift_percentage / 100.;
        (mean.map(|v| v * (1. + shift)), mean, mean.map(|v| v * (1. - shift)))
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{round_vec, testutils};

    #[test]
    fn signed_prices_keep_batch_summation_order_until_the_negative_price_expires() {
        // The left fold retains 3 after cancellation. Reversing the sum loses it.
        let prices = [1e20, -1e20, 3., 4., 5.].map(Some);
        let mut envelope = stream::Env::new(3, 5.);
        let mut disparity = crate::stream::Disparity::new(3);
        let means = envelope.initialize(&prices[..3]).1;
        assert_eq!(means[2], Some(1.));
        assert_eq!(disparity.initialize(&prices[..3])[2], Some(300.));
        envelope.commit(4.);
        disparity.commit(4.);
        assert_eq!(envelope.preview(5.).1, Some(4.));
        assert_eq!(disparity.preview(5.), Some(125.));
        assert_eq!(envelope.commit(5.).1, Some(4.));
        assert_eq!(disparity.commit(5.), Some(125.));
    }

    #[test]
    fn test_env() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let input = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");
            let result = env(&input, 20, 10.0);

            let (env_upper, sma_values, env_lower) = result;

            let expected_upper: Vec<Option<f64>> =
                testutils::load_expected(&format!("../data/expected/env_upper_{}.json", symbol));
            let expected_lower: Vec<Option<f64>> =
                testutils::load_expected(&format!("../data/expected/env_lower_{}.json", symbol));
            let expected_middle = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/sma_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(env_upper, 8),
                round_vec(expected_upper, 8),
                "ENV upper test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(sma_values, 8),
                round_vec(expected_middle, 8),
                "ENV middle (SMA) test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(env_lower, 8),
                round_vec(expected_lower, 8),
                "ENV lower test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_env_with_interior_gap_invalidates_window() {
        let input = vec![Some(1.0), Some(2.0), None, Some(4.0), Some(5.0)];

        let (upper, middle, lower) = env(&input, 2, 10.0);

        assert_eq!(middle, vec![None, Some(1.5), None, None, Some(4.5)]);
        assert_eq!(
            round_vec(upper, 8),
            vec![None, Some(1.65), None, None, Some(4.95)]
        );
        assert_eq!(
            round_vec(lower, 8),
            vec![None, Some(1.35), None, None, Some(4.05)]
        );
    }

    #[test]
    fn test_env_full_window_invalidation() {
        let input = vec![None, Some(2.0), None, Some(4.0)];

        let (upper, middle, lower) = env(&input, 2, 10.0);

        assert_eq!(upper, vec![None, None, None, None]);
        assert_eq!(middle, vec![None, None, None, None]);
        assert_eq!(lower, vec![None, None, None, None]);
    }
}
