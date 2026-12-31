use super::study::Line;
use crate::utils::WindowValue;
use std::f64::consts::PI;

/// Ehlers single-pole high-pass filter.
pub fn swak_hp(data: &[Option<f64>], period: usize) -> Line {
    hp(data, period)
}

fn hp<T: WindowValue>(data: &[T], period: usize) -> Vec<T> {
    if !(5..=100000).contains(&period) {
        return vec![T::default(); data.len()];
    }
    let (s, c) = (PI / period as f64).sin_cos();
    let a = 2. * s * (c - s) / (1. - 2. * s * s);
    let (mut prev, mut y) = (None, 0.);
    data.iter()
        .map(|&item| {
            let Some(v) = item.finite() else {
                prev = None;
                y = 0.;
                return T::default();
            };
            y = (1. - a).mul_add(y, (1. - a / 2.) * (v - prev.unwrap_or(v)));
            prev = Some(v);
            T::from(y)
        })
        .collect()
}

impl super::FinitePrices<'_> {
    /// Compute [`swak_hp`] on a gap-free price series.
    pub fn swak_hp(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        ((5..=100000).contains(&period)).then(|| (hp(self.0, period), 0))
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
            let scores = swak_hp(&c, 20);
            assert_indicator("swak_hp", symbol, &scores);
        }
    }

    #[test]
    fn seeds_from_the_first_price_after_a_gap() {
        let x = [Some(7.), None, Some(3.)];
        let values = swak_hp(&x, 5);
        assert_eq!(values, [Some(0.), None, Some(0.)]);
    }
}
