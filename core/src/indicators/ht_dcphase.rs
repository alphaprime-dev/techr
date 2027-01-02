use super::{ht_cycle::cycle, study::Line};

/// Dominant cycle phase in degrees.
pub fn ht_dcphase(data: &[Option<f64>]) -> Line {
    let mut out = vec![None; data.len()];
    cycle::<true, false>(data, |i, angle, _, _| out[i] = Some(angle));
    out
}

composite_stream!(
    HtDcphase, (data), (), 1,
    { state: super::super::ht_cycle::State = Default::default() },
    |s| {
        super::super::ht_cycle::next::<true, false>(&mut s.state, data).map(|values| values.0)
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[cfg(target_os = "macos")]
    #[test]
    fn decimal_plateau_uses_the_paired_harmonics() {
        let prices = [Some(50000.1); 69];
        assert!((ht_dcphase(&prices)[68].unwrap() - 275.46544851437005).abs() < 1e-9);
    }

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let c = load_data_nullable(&format!("../data/{symbol}.json"), "c");
            let scores = ht_dcphase(&c);
            assert_indicator("ht_dcphase", symbol, &scores);
        }
    }

    #[test]
    fn preserves_phase_on_flat_prices() {
        let x = [Some(0.); 64];
        assert!((ht_dcphase(&x)[63].unwrap() + 29.421263387171507).abs() < 1e-9);
    }
}
