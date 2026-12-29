use super::{study::Line, swak::filter};
use crate::utils::WindowValue;
use std::f64::consts::{PI, TAU};

/// Ehlers band-pass filter centered on the requested cycle.
pub fn swak_bp(data: &[Option<f64>], period: usize, delta: f64) -> Line {
    filter_bp(data, period, delta)
}

fn filter_bp<T: WindowValue>(data: &[T], period: usize, delta: f64) -> Vec<T> {
    if !(5..=2000).contains(&period) || !(0.05..=0.5).contains(&delta) {
        return vec![T::default(); data.len()];
    }
    let (s, c) = (4. * PI * delta / period as f64).sin_cos();
    let a = (1. - s) / c;
    filter(
        data,
        false,
        (TAU / period as f64).cos() * (1. + a),
        -a,
        |v, _, b| (1. - a) / 2. * (v - b),
    )
}

impl super::FinitePrices<'_> {
    /// Compute [`swak_bp`] on a gap-free price series.
    pub fn swak_bp(&self, period: usize, delta: f64) -> Option<(Vec<f64>, usize)> {
        ((5..=2000).contains(&period) && (0.05..=0.5).contains(&delta))
            .then(|| (filter_bp(self.0, period, delta), 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_market_prices() {
        for symbol in ["TSLA", "005930"] {
            let c = load_data_nullable(&format!("../data/{symbol}.json"), "c");
            let scores = swak_bp(&c, 20, 0.1);
            assert_indicator("swak_bp", symbol, &scores);
        }
    }

    #[test]
    fn seeds_from_the_first_price_after_a_gap() {
        let x = [Some(7.), None, Some(3.)];
        let values = swak_bp(&x, 5, 0.1);
        assert_eq!(values, [Some(0.), None, Some(0.)]);
    }
}
