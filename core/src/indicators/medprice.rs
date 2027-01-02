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

composite_stream!(Medprice, (highs, lows), (), 1, {}, |_state| {
    let values = [highs?, lows?];
    values
        .into_iter()
        .all(f64::is_finite)
        .then(|| super::calc_medprice(values))
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medprice_preserves_zero_and_skips_a_missing_high() {
        let high = [Some(4.), Some(9.), None, Some(4.), Some(0.)];
        let low = [Some(2.), Some(8.), Some(2.), Some(2.), Some(0.)];

        assert_eq!(
            medprice(&high, &low),
            [Some(3.), Some(8.5), None, Some(3.), Some(0.)]
        );
    }
}
