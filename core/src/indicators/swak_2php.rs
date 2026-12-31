use super::{
    study::Line,
    swak::{filter, Filter},
};
use crate::utils::WindowValue;

/// Two-pole high-pass filter.
pub fn swak_2php(data: &[Option<f64>], period: usize) -> Line {
    filter_2php(data, period)
}

fn filter_2php<T: WindowValue>(data: &[T], period: usize) -> Vec<T> {
    filter(data, Filter::two_pole(period, false), input)
}

fn input(a: f64, v: f64, p: f64, q: f64) -> f64 {
    (1. - a / 2.).powi(2) * (v - 2. * p + q)
}

composite_stream!(
    Swak2php, (data), (period: usize = 20 => DEFAULT_PERIOD), 1,
    { filter: Option<super::Filter> = super::Filter::two_pole(period, false) },
    |s| { s.filter.as_mut()?.update(data, super::input) }
);

impl super::FinitePrices<'_> {
    /// Compute [`swak_2php`] on a gap-free price series.
    pub fn swak_2php(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        ((2..=10000).contains(&period)).then(|| (filter_2php(self.0, period), 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn large_constant_prices_keep_the_filter_stable() {
        for value in swak_2php(&[Some(1e308); 64], 20) {
            assert_eq!(value, Some(0.));
        }
    }

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let c = load_data_nullable(&format!("../data/{symbol}.json"), "c");
            let scores = swak_2php(&c, 20);
            assert_indicator("swak_2php", symbol, &scores);
        }
    }

    #[test]
    fn seeds_from_the_first_price_after_a_gap() {
        let x = [Some(7.), None, Some(3.)];
        let values = swak_2php(&x, 2);
        assert_eq!(values, [Some(0.), None, Some(0.)]);
    }
}
