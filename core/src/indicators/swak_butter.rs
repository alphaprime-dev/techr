use super::{
    study::Line,
    swak::{filter, Filter},
};
use crate::utils::WindowValue;

/// Two-pole Butterworth smoother.
pub fn swak_butter(data: &[Option<f64>], period: usize) -> Line {
    filter_butter(data, period)
}

fn filter_butter<T: WindowValue>(data: &[T], period: usize) -> Vec<T> {
    filter(data, Filter::two_pole(period, true), input)
}

fn input(a: f64, v: f64, p: f64, q: f64) -> f64 {
    a * a / 4. * (v + 2. * p + q)
}

composite_stream!(
    SwakButter, (data), (period: usize = 20 => DEFAULT_PERIOD), 1,
    { filter: Option<super::Filter> = super::Filter::two_pole(period, true) },
    |s| { s.filter.as_mut()?.update(data, super::input) }
);

impl super::FinitePrices<'_> {
    /// Compute [`swak_butter`] on a gap-free price series.
    pub fn swak_butter(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        ((2..=10000).contains(&period)).then(|| (filter_butter(self.0, period), 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn large_constant_prices_keep_the_filter_stable() {
        for value in swak_butter(&[Some(f64::MAX); 64], 20) {
            assert!((value.unwrap() / f64::MAX - 1.).abs() < 1e-14);
        }
    }

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let c = load_data_nullable(&format!("../data/{symbol}.json"), "c");
            let scores = swak_butter(&c, 20);
            assert_indicator("swak_butter", symbol, &scores);
        }
    }

    #[test]
    fn seeds_from_the_first_price_after_a_gap() {
        let x = [Some(7.), None, Some(3.)];
        let values = swak_butter(&x, 20);
        assert!((values[2].unwrap() - 3.).abs() < 1e-12);
    }
}
