use super::directional::movement;

/// Return negative directional movement as a nonnegative magnitude with Wilder smoothing.
pub fn minus_dm(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, None, period, |_, minus| minus)
}

/// Compute [`minus_dm`] on contiguous inputs.
pub fn minus_dm_dense(highs: &[f64], lows: &[f64], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, None, period, |_, minus| minus)
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`minus_dm`].
    pub fn minus_dm(&self, lows: &Self, period: usize) -> Option<(Vec<f64>, usize)> {
        self.directional(lows, None, period, |_, minus| minus)
    }
}

composite_stream!(
    MinusDm,
    use super::super::directional::Movement;
    (high, low), (period: usize = 14 => DEFAULT_PERIOD), 1,
    { movement: Movement = Movement::new(period) },
    |s| {
        let bar = high
            .zip(low)
            .filter(|(h, l)| h.is_finite() && l.is_finite());
        s.movement.step(bar, false, |_, m| m)
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minus_dm_cancels_tied_moves_and_returns_positive_magnitudes() {
        let high = [
            Some(3.),
            Some(4.),
            Some(5.),
            None,
            Some(3.),
            Some(3.),
            Some(3.),
        ];
        let low = [
            Some(2.),
            Some(1.),
            Some(1.),
            None,
            Some(2.),
            Some(1.),
            Some(1.),
        ];

        assert_eq!(
            minus_dm(&high, &low, 1),
            [None, Some(0.), Some(0.), None, None, Some(1.), Some(0.)]
        );
    }
}
