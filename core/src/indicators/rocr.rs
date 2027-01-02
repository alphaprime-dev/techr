use super::price::relative;

/// Return the current price divided by the price one period ago, or zero for a zero denominator.
pub fn rocr(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    relative(data, period, calc_rocr)
}

/// Compute [`rocr`] from `[current price, lagged price]`.
#[inline]
pub fn calc_rocr([x, y]: [f64; 2]) -> f64 {
    if y == 0.0 {
        0.0
    } else {
        x / y
    }
}

composite_stream!(
    Rocr,
    use crate::indicators::history::History;
    (data), (period: usize = 10 => DEFAULT_PERIOD), 1,
    { prices: History<Option<f64>> = History::new() },
    |s| {
        let previous = s.prices.lag(data, s.period)??;
        let now = data?;
        (now.is_finite() && previous.is_finite()).then(|| super::calc_rocr([now, previous]))
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rocr_uses_only_endpoints_and_returns_zero_for_a_zero_base() {
        let prices = [Some(0.), Some(2.), Some(3.), None, Some(6.), Some(8.)];

        assert_eq!(
            rocr(&prices, 2),
            [None, None, Some(0.), None, Some(2.), None]
        );
    }
}
