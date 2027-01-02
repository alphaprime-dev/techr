use super::{
    mama::{hilbert, with_hilbert_prices},
    study::{studies, Line},
    FinitePrices,
};

/// Smoothed dominant cycle length in bars.
pub fn ht_dcperiod(data: &[Option<f64>]) -> Line {
    let [line] = studies([data], |_, [x]| x.ht_dcperiod());
    line
}

impl FinitePrices<'_> {
    /// Return [`ht_dcperiod`] and its warm-up length.
    pub fn ht_dcperiod(&self) -> Option<([Vec<f64>; 1], usize)> {
        if self.0.len() < 33 {
            return None;
        }
        let mut out = vec![0.; self.0.len()];
        with_hilbert_prices(self, 32, |x, first, _| {
            let mut length = 0.;
            hilbert(x, 12, |i, _, _, _, p| {
                length = 0.67_f64.mul_add(length, 0.33 * p);
                if i >= first {
                    out[i] = length;
                }
            });
        });
        Some(([out], 32))
    }
}

composite_stream!(
    HtDcperiod, (data), (), 1,
    { state: super::super::mama::Transforms<f64> = Default::default() },
    |s| {
        s.state.update(data, 12, |length, _, row, _| {
            let row = row?;
            *length = 0.67_f64.mul_add(*length, 0.33 * row.period);
            (row.i >= 32).then_some(*length)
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
        assert_eq!(ht_dcperiod(&large), ht_dcperiod(&x));
    }

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let c = load_data_nullable(&format!("../data/{symbol}.json"), "c");
            let scores = ht_dcperiod(&c);
            assert_indicator("ht_dcperiod", symbol, &scores);
        }
    }

    #[test]
    fn estimates_the_period_on_flat_prices() {
        let x = [Some(0.); 64];
        assert!((ht_dcperiod(&x)[32].unwrap() - 5.888993599430639).abs() < 1e-9);
    }
}
