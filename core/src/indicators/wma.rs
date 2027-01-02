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

composite_stream!(
    Wma, batch wma;
    use crate::indicators::history::History;
    (data), (period: usize = 30 => DEFAULT_PERIOD), 1,
    {
        window: History<f64> = History::new(),
        width: usize = 0,
        sum: f64 = 0.,
        weighted: f64 = 0.,
        slides: usize = 0,
        peak: f64 = 0.,
        integral: bool = true
    },
    |s| {
        if s.period == 0 { return None; }
        // Only the initial prefix uses a shortened period. A gap never shortens it.
        s.width = (s.width + 1).min(s.period);
        let Some(x) = data else {
            s.window.clear();
            s.peak = 0.;
            s.integral = true;
            s.sum = 0.;
            s.weighted = 0.;
            s.slides = 0;
            return None;
        };
        if s.period == 1 { return Some(x); }
        s.window.push_back(x);
        s.peak = s.peak.max(x.abs());
        s.integral &= x.fract() == 0.;
        s.sum += x;
        s.weighted += s.window.len() as f64 * x;
        if s.window.len() < s.width { return None; }
        let n = s.width as f64;
        let divisor = (n + 1.) / 2. * n;
        // Subtracting two averages can expose absolute rounding error even
        // when each price has tiny relative error. Track the scale since the
        // last rebuild, including expired prices that affected the sums.
        let exact = s.integral && s.peak * divisor <= (1_u64 << 52) as f64;
        let slides = s.slides as f64;
        // Estimate one rounding per term and the accumulated sum error
        // carried into each slide. Reserve a tenth of the SDK absolute tolerance.
        let roundoff = s.peak * f64::EPSILON * (n + slides * (2. + slides / n));
        // Before the first slide, the running sum is already in batch order.
        let numerator = if s.period <= 16 || (s.slides != 0 && !exact && roundoff > 1e-9) {
            s.window.iter().enumerate().fold(0., |sum,(i,v)| sum + *v * (i+1) as f64)
        } else {
            s.weighted
        };
        let result = numerator / divisor;
        if s.width == s.period {
            // Every surviving weight decreases by one as the window advances.
            let old = s.window.pop_front()?;
            if s.period <= 16 { return Some(result); }
            s.weighted -= s.sum;
            s.sum -= old;
            s.slides += 1;
            if s.slides >= s.period.max(256) || crate::utils::needs_rebuild(s.sum, old) || !s.weighted.is_finite() {
                s.sum = 0.;
                s.weighted = 0.;
                s.peak = 0.;
                s.integral = true;
                for (i, &v) in s.window.iter().enumerate() {
                    s.peak = s.peak.max(v.abs());
                    s.integral &= v.fract() == 0.;
                    s.sum += v;
                    s.weighted += (i + 1) as f64 * v;
                }
                s.slides = 0;
            }
        }
        Some(result)
    }

    pub(crate) fn full_window(period: usize) -> Self {
        Self { width: period, ..Self::new(period) }
    }

    pub(crate) fn is_provisional(&self) -> bool {
        self.width < self.period
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn opposite_signed_prices_cancel_to_zero_after_a_slide() {
        let mut prices: Vec<_> = (0..30).map(|i| Some(1e12 + i as f64 * 0.1)).collect();
        // The last price cancels the preceding 29 weighted terms in batch order.
        let next = -14_500_000_000_028.518;
        let mut state = stream::Wma::new(30);
        state.initialize(&prices);
        prices.push(Some(next));
        assert_eq!(wma(&prices, 30)[30], Some(0.));
        assert_eq!(state.preview(next), Some(0.));
        assert_eq!(state.commit(next), Some(0.));
    }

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
