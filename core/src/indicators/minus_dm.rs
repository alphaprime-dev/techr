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

pub mod stream {
    use super::super::directional::Movement;

    #[derive(Clone)]
    pub struct MinusDm {
        movement: Movement,
    }

    impl Default for MinusDm {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl MinusDm {
        pub const DEFAULT_PERIOD: usize = 14;

        pub fn new(period: usize) -> Self {
            Self {
                movement: Movement::new(period),
            }
        }

        pub fn initialize(
            &mut self,
            highs: &[Option<f64>],
            lows: &[Option<f64>],
        ) -> Vec<Option<f64>> {
            self.reset();
            if highs.len() != lows.len() {
                return vec![None; highs.len()];
            }
            (0..highs.len())
                .map(|i| self.commit(highs[i], lows[i]))
                .collect()
        }

        pub fn preview(
            &self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
        ) -> Option<f64> {
            self.clone().commit(high, low)
        }

        pub fn commit(
            &mut self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
        ) -> Option<f64> {
            let high = high.into();
            let low = low.into();
            let bar = high
                .zip(low)
                .filter(|(h, l)| h.is_finite() && l.is_finite());
            self.movement.step(bar, false, |_, m| m)
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.movement.period);
        }
    }
}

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
