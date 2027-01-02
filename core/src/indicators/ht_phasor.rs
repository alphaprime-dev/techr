use super::{
    mama::{hilbert, with_hilbert_prices},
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
        with_hilbert_prices(self, 32, |x, first, scale| {
            hilbert(x, 12, |i, _, u, v, _| {
                if i >= first {
                    inphase[i] = u * scale;
                    quadrature[i] = v * scale;
                }
            });
        });
        Some(([inphase, quadrature], 32))
    }
}

composite_stream!(
    HtPhasor, (data), (), 2,
    { state: super::super::mama::Transforms<()> = Default::default() },
    |s| {
        s.state.update(data, 12, |_, _, row, scale| {
            let Some(row) = row else {
                return (None, None);
            };
            if row.i < 32 {
                return (None, None);
            }
            (Some(row.in_phase * scale), Some(row.quadrature * scale))
        })
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn large_prices_preserve_the_cycle() {
        let x: [_; 80] = std::array::from_fn(|i| Some(0.7 + (i as f64 * 0.6).sin() * 0.2));
        let scale = 2_f64.powi(1023);
        let large = x.map(|v| v.map(|price| price * scale));
        let (a, b) = ht_phasor(&x);
        let (u, v) = ht_phasor(&large);
        assert_eq!(u[79], a[79].map(|price| price * scale));
        assert_eq!(v[79], b[79].map(|price| price * scale));
    }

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
