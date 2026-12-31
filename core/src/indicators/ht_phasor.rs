use super::{
    mama::hilbert,
    study::{studies, Line},
    FinitePrices,
};

/// In-phase and quadrature components of the Hilbert transform.
pub fn ht_phasor(data: &[Option<f64>]) -> (Line, Line) {
    let [inphase, quadrature] = studies([data], |_, [x]| x.ht_phasor());
    (inphase, quadrature)
}

impl FinitePrices<'_> {
    /// Return [`ht_phasor`] and its common warm-up length.
    pub fn ht_phasor(&self) -> Option<([Vec<f64>; 2], usize)> {
        if self.0.len() < 33 {
            return None;
        }
        let mut inphase = vec![0.; self.0.len()];
        let mut quadrature = vec![0.; self.0.len()];
        hilbert(self.0, 12, |i, _, u, v, _| {
            inphase[i] = u;
            quadrature[i] = v;
        });
        Some(([inphase, quadrature], 32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let c = load_data_nullable(&format!("../data/{symbol}.json"), "c");
            let scores = ht_phasor(&c);
            assert_indicator("ht_phasor_inphase", symbol, &scores.0);
            assert_indicator("ht_phasor_quadrature", symbol, &scores.1);
        }
    }

    #[test]
    fn returns_zero_components_on_zero_prices() {
        let x = [Some(0.); 64];
        let (real, imag) = ht_phasor(&x);
        assert_eq!((real[32], imag[32]), (Some(0.), Some(0.)));
    }
}
