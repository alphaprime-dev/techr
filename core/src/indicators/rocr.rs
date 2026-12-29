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

window_stream!(Rocr, rocr, (data), (period: usize = 10 => DEFAULT_PERIOD), period, 1);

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
