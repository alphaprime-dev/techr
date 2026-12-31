use super::{ht_cycle::cycle, study::Line};

/// Instantaneous trendline over the dominant cycle.
pub fn ht_trendline(data: &[Option<f64>]) -> Line {
    let mut out = vec![None; data.len()];
    cycle::<false, true>(data, |i, _, line, _| out[i] = Some(line));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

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
