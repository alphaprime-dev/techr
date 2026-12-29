use super::price::transform;

/// Return the arithmetic mean of open, high, low and close for each bar.
pub fn avgprice(
    opens: &[Option<f64>],
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([opens, highs, lows, closes], 0, calc_avgprice)
}

/// Compute [`avgprice`] from `[open, high, low, close]`.
#[inline]
pub fn calc_avgprice([o, h, l, c]: [f64; 4]) -> f64 {
    (o + h + l + c) / 4.0
}

composite_stream!(
    Avgprice,
    (opens, highs, lows, closes),
    (),
    1,
    {},
    |_state| {
        let values = [opens?, highs?, lows?, closes?];
        values
            .into_iter()
            .all(f64::is_finite)
            .then(|| super::calc_avgprice(values))
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avgprice_preserves_zero_and_skips_a_missing_high() {
        let high = [Some(4.), Some(9.), None, Some(4.), Some(0.)];
        let low = [Some(2.), Some(8.), Some(2.), Some(2.), Some(0.)];

        assert_eq!(
            avgprice(&low, &high, &low, &low),
            [Some(2.5), Some(8.25), None, Some(2.5), Some(0.)]
        );
    }
}
