use super::study::Line;
use crate::utils::WindowValue;
use std::f64::consts::PI;

/// Ehlers single-pole high-pass filter.
pub fn swak_hp(data: &[Option<f64>], period: usize) -> Line {
    hp(data, period)
}

fn hp<T: WindowValue>(data: &[T], period: usize) -> Vec<T> {
    let Some(mut state) = HighPass::new(period) else {
        return vec![T::default(); data.len()];
    };
    data.iter()
        .map(|&v| state.update(v.finite()).map(T::from).unwrap_or_default())
        .collect()
}

#[derive(Clone)]
struct HighPass {
    a: f64,
    prev: Option<f64>,
    y: f64,
}

impl HighPass {
    fn new(period: usize) -> Option<Self> {
        if !(5..=100000).contains(&period) {
            return None;
        }
        let (s, c) = (PI / period as f64).sin_cos();
        let a = 2. * s * (c - s) / (1. - 2. * s * s);
        Some(Self {
            a,
            prev: None,
            y: 0.,
        })
    }

    fn update(&mut self, price: Option<f64>) -> Option<f64> {
        let Some(v) = price.finite() else {
            self.prev = None;
            self.y = 0.;
            return None;
        };
        self.y = (1. - self.a).mul_add(self.y, (1. - self.a / 2.) * (v - self.prev.unwrap_or(v)));
        self.prev = Some(v);
        Some(self.y)
    }
}

composite_stream!(
    SwakHp, (data), (period: usize = 20 => DEFAULT_PERIOD), 1,
    { filter: Option<super::HighPass> = super::HighPass::new(period) },
    |s| { s.filter.as_mut()?.update(data) }
);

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
