use super::price::transform;

/// Return the true range spanning the current high, low and previous close.
pub fn trange(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([highs, lows, closes], 1, calc_trange)
}

/// Compute [`trange`] from `[high, low, previous close]`.
#[inline]
pub fn calc_trange([h, l, c]: [f64; 3]) -> f64 {
    h.max(c) - l.min(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::super::test_samples::{H, L};

    #[test]
    fn trange_includes_overnight_moves_and_uses_the_previous_close() {
        assert_eq!(
            trange(&H, &L, &L),
            [None, Some(7.), None, Some(2.), Some(2.)]
        );
    }
}
