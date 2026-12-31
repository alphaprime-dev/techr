use super::{ht_cycle::cycle, study::Line};

/// Dominant cycle sine wave and its 45-degree lead.
pub fn ht_sine(data: &[Option<f64>]) -> (Line, Line) {
    let mut a = vec![None; data.len()];
    let mut b = a.clone();
    cycle::<true, false>(data, |i, angle, _, _| {
        a[i] = Some(angle.to_radians().sin());
        b[i] = Some((angle + 45.).to_radians().sin());
    });
    (a, b)
}

composite_stream!(
    HtSine, (data), (), 2,
    { state: super::super::ht_cycle::State = Default::default() },
    |s| {
        super::super::ht_cycle::next::<true, false>(&mut s.state, data)
            .map(|(angle, _, _)| {
                (
                    Some(angle.to_radians().sin()),
                    Some((angle + 45.).to_radians().sin()),
                )
            })
            .unwrap_or_default()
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
            let scores = ht_sine(&c);
            assert_indicator("ht_sine_sine", symbol, &scores.0);
            assert_indicator("ht_sine_leadsine", symbol, &scores.1);
        }
    }

    #[test]
    fn preserves_phase_on_flat_prices() {
        let x = [Some(0.); 64];
        let (wave, lead) = ht_sine(&x);
        assert!((wave[63].unwrap() + 0.49122704128834965).abs() < 1e-9);
        assert!((lead[63].unwrap() - 0.268562356953562).abs() < 1e-9);
    }
}
