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

#[cfg(test)]
mod tests {
    use super::*;

    use super::super::test_samples::ROC_PRICES;

    #[test]
    fn rocp_uses_only_endpoints_and_returns_zero_for_a_zero_base() {
        assert_eq!(
            rocp(&ROC_PRICES, 2),
            [None, None, Some(0.), None, Some(1.), None]
        );
    }
}
