use super::price::transform;

/// Return the midpoint of each bar's high and low.
pub fn medprice(highs: &[Option<f64>], lows: &[Option<f64>]) -> Vec<Option<f64>> {
    transform([highs, lows], 0, calc_medprice)
}

/// Compute [`medprice`] from `[high, low]`.
#[inline]
pub fn calc_medprice([h, l]: [f64; 2]) -> f64 {
    (h + l) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::super::test_samples::{H, L};

    #[test]
    fn medprice_preserves_zero_and_skips_a_missing_high() {
        assert_eq!(
            medprice(&H, &L),
            [Some(3.), Some(8.5), None, Some(3.), Some(0.)]
        );
    }
}
