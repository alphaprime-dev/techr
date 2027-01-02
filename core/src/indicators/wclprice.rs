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

composite_stream!(Wclprice, (highs, lows, closes), (), 1, {}, |_state| {
    let values = [highs?, lows?, closes?];
    values
        .into_iter()
        .all(f64::is_finite)
        .then(|| super::calc_wclprice(values))
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wclprice_preserves_zero_and_skips_a_missing_high() {
        let high = [Some(4.), Some(9.), None, Some(4.), Some(0.)];
        let low = [Some(2.), Some(8.), Some(2.), Some(2.), Some(0.)];

        assert_eq!(
            wclprice(&high, &low, &low),
            [Some(2.5), Some(8.25), None, Some(2.5), Some(0.)]
        );
    }
}
