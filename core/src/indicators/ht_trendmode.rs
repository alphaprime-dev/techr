use super::{ht_cycle::cycle, study::Line};

/// One in trending markets and zero during cyclic movement.
pub fn ht_trendmode(data: &[Option<f64>]) -> Line {
    let mut out = vec![None; data.len()];
    cycle::<true, true>(data, |i, _, _, mode| out[i] = Some(mode));
    out
}

composite_stream!(
    HtTrendmode, (data), (), 1,
    { state: super::super::ht_cycle::State = Default::default() },
    |s| {
        super::super::ht_cycle::next::<true, true>(&mut s.state, data).map(|values| values.2)
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let c = load_data_nullable(&format!("../data/{symbol}.json"), "c");
            let scores = ht_trendmode(&c);
            assert_indicator("ht_trendmode", symbol, &scores);
        }
    }

    #[test]
    fn reports_cycle_mode_after_prices_drop_and_level_off() {
        let mut prices = [Some(10.); 80];
        prices[50..].fill(Some(2.1));
        assert_eq!(ht_trendmode(&prices)[79], Some(0.));
    }

    #[test]
    fn reports_cycle_mode_on_zero_prices() {
        let x = [Some(0.); 64];
        assert_eq!(ht_trendmode(&x)[63], Some(0.));
    }
}
