use super::directional::movement;

/// Return positive directional movement with Wilder smoothing.
pub fn plus_dm(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, None, period, |plus, _| plus)
}

/// Compute [`plus_dm`] on contiguous inputs.
pub fn plus_dm_dense(highs: &[f64], lows: &[f64], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, None, period, |plus, _| plus)
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`plus_dm`].
    pub fn plus_dm(&self, lows: &Self, period: usize) -> Option<(Vec<f64>, usize)> {
        self.directional(lows, None, period, |plus, _| plus)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plus_dm_cancels_tied_moves_and_restarts_wilder_smoothing() {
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
            plus_dm(&high, &low, 2),
            [None, Some(0.), Some(1.), None, None, Some(0.), Some(0.)]
        );
    }
}
