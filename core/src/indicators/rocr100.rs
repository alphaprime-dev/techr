use super::calc_rocr;
use super::price::relative;

/// Return the price ratio scaled to a base of 100, or zero for a zero denominator.
pub fn rocr100(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    relative(data, period, calc_rocr100)
}

/// Compute [`rocr100`] from `[current price, lagged price]`.
#[inline]
pub fn calc_rocr100(prices: [f64; 2]) -> f64 {
    calc_rocr(prices) * 100.0
}

composite_stream!(
    Rocr100,
    use crate::indicators::history::History;
    (data), (period: usize = 10 => DEFAULT_PERIOD), 1,
    { prices: History<Option<f64>> = History::new() },
    |s| {
        let previous = s.prices.lag(data, s.period)??;
        let now = data?;
        (now.is_finite() && previous.is_finite()).then(|| super::calc_rocr100([now, previous]))
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rocr100_uses_only_endpoints_and_returns_zero_for_a_zero_base() {
        let prices = [Some(0.), Some(2.), Some(3.), None, Some(6.), Some(8.)];

        assert_eq!(
            rocr100(&prices, 2),
            [None, None, Some(0.), None, Some(200.), None]
        );
    }
}
