use super::{ht_cycle::cycle, study::Line};

/// Instantaneous trendline over the dominant cycle.
pub fn ht_trendline(data: &[Option<f64>]) -> Line {
    let mut out = vec![None; data.len()];
    cycle::<false, true>(data, |i, _, line, _| out[i] = Some(line));
    out
}

composite_stream!(
    HtTrendline, (data), (), 1,
    { state: super::super::ht_cycle::State = Default::default() },
    |s| {
        super::super::ht_cycle::next::<false, true>(&mut s.state, data).map(|values| values.1)
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn a_large_preview_preserves_the_unscaled_history_until_commit() {
        let mut prices: [_; 160] = std::array::from_fn(|i| Some((i % 19) as f64));
        prices[75] = Some(1e300);
        prices[83] = None;
        let expected = ht_trendline(&prices);

        let mut state = stream::HtTrendline::new();
        state.initialize(&prices[..70]);
        for i in 70..prices.len() {
            state.preview(1e308);
            assert_eq!(state.preview(prices[i]), expected[i]);
            assert_eq!(state.commit(prices[i]), expected[i]);
        }
    }

    #[test]
    fn large_flat_prices_keep_a_finite_trendline() {
        let prices = [Some(1e308); 80];
        for value in &ht_trendline(&prices)[63..] {
            assert!((value.unwrap() / 1e308 - 1.).abs() < 1e-14);
        }
    }

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let c = load_data_nullable(&format!("../data/{symbol}.json"), "c");
            let scores = ht_trendline(&c);
            assert_indicator("ht_trendline", symbol, &scores);
        }
    }

    #[test]
    fn returns_a_zero_trendline_on_zero_prices() {
        let x = [Some(0.); 64];
        assert_eq!(ht_trendline(&x)[63], Some(0.));
    }
}
