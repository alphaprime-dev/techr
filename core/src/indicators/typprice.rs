use super::price::transform;

/// Return the typical price as the mean of high, low and close.
pub fn typprice(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([highs, lows, closes], 0, calc_typprice)
}

/// Compute [`typprice`] from `[high, low, close]`.
#[inline]
pub fn calc_typprice([h, l, c]: [f64; 3]) -> f64 {
    (h + l + c) / 3.0
}

composite_stream!(Typprice, (highs, lows, closes), (), 1, {}, |_state| {
    let values = [highs?, lows?, closes?];
    values
        .into_iter()
        .all(f64::is_finite)
        .then(|| super::calc_typprice(values))
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typprice_preserves_zero_and_skips_a_missing_high() {
        let high = [Some(4.), Some(9.), None, Some(4.), Some(0.)];
        let low = [Some(2.), Some(8.), Some(2.), Some(2.), Some(0.)];

        assert_eq!(
            typprice(&high, &low, &low),
            [Some(8. / 3.), Some(25. / 3.), None, Some(8. / 3.), Some(0.)]
        );
    }
}
