use super::price::transform;

/// Return the weighted close, giving the close twice the weight of the high or low.
pub fn wclprice(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([highs, lows, closes], 0, calc_wclprice)
}

/// Compute [`wclprice`] from `[high, low, close]`.
#[inline]
pub fn calc_wclprice([h, l, c]: [f64; 3]) -> f64 {
    (h + l + 2.0 * c) / 4.0
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::super::test_samples::{H, L};

    #[test]
    fn wclprice_preserves_zero_and_skips_a_missing_high() {
        assert_eq!(
            wclprice(&H, &L, &L),
            [Some(2.5), Some(8.25), None, Some(2.5), Some(0.)]
        );
    }
}
