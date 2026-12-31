use super::midprice;

/// Return the midpoint between the highest and lowest values in each window.
pub fn midpoint(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    midprice(data, data, period)
}

composite_stream!(
    Midpoint,
    use crate::stream::Midprice;
    (data), (period: usize = 14 => DEFAULT_PERIOD), 1,
    { range: Midprice = Midprice::new(period) },
    |s| { s.range.commit(data, data) }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midpoint_discards_expired_extremes_and_restarts_after_a_gap() {
        let x = [Some(10.), Some(2.), Some(4.), None, Some(-2.), Some(2.)];
        assert_eq!(
            midpoint(&x, 2),
            [None, Some(6.), Some(3.), None, None, Some(0.)]
        );
    }
}
