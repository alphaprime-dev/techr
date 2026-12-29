use super::price::relative;

/// Return the fractional change from the price one period ago, or zero if that price was zero.
pub fn rocp(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    relative(data, period, calc_rocp)
}

/// Compute [`rocp`] from `[current price, lagged price]`.
#[inline]
pub fn calc_rocp([x, y]: [f64; 2]) -> f64 {
    if y == 0.0 {
        0.0
    } else {
        (x - y) / y
    }
}

window_stream!(Rocp, rocp, (data), (period: usize = 10 => DEFAULT_PERIOD), period, 1);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rocp_uses_only_endpoints_and_returns_zero_for_a_zero_base() {
        let prices = [Some(0.), Some(2.), Some(3.), None, Some(6.), Some(8.)];

        assert_eq!(
            rocp(&prices, 2),
            [None, None, Some(0.), None, Some(1.), None]
        );
    }
}
