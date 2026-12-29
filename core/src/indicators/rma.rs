use super::ema::smooth;

/// Return Wilder's moving average seeded with the first full period of valid prices.
pub fn rma(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    smooth(
        0,
        data.iter().copied().map(|v| v.filter(|x| x.is_finite())),
        period,
        1.0 / period as f64,
    )
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`rma`].
    pub fn rma(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        if period < 2 || period > self.0.len() {
            return None;
        }
        Some((
            smooth(
                0,
                self.0.iter().copied().map(Some),
                period,
                1. / period as f64,
            ),
            period - 1,
        ))
    }
}

pub mod stream {

    #[derive(Clone)]
    pub struct Rma {
        state: crate::indicators::ema::stream::Ema,
    }

    impl Default for Rma {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Rma {
        pub const DEFAULT_PERIOD: usize = 14;

        pub fn new(period: usize) -> Self {
            Self {
                state: crate::indicators::ema::stream::Ema::wilder(period),
            }
        }

        pub fn initialize(&mut self, data: &[Option<f64>]) -> Vec<Option<f64>> {
            self.state.initialize(data)
        }

        pub fn preview(&self, value: impl Into<Option<f64>>) -> Option<f64> {
            self.state.preview(value)
        }

        pub fn commit(&mut self, value: impl Into<Option<f64>>) -> Option<f64> {
            self.state.commit(value)
        }

        pub fn reset(&mut self) {
            self.state.reset();
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn stream_tracks_latest_average_through_gaps_and_reinitialization() {
        let data = [
            Some(0.),
            Some(2.),
            Some(3.),
            None,
            Some(5.),
            Some(6.),
            Some(7.),
            Some(0.),
        ];
        for period in [0, 1, 3, 10] {
            let mut state = super::stream::Rma::new(period);
            for (i, &v) in data.iter().enumerate() {
                let expected = super::rma(&data[..=i], period)[i];
                state.preview(500.);
                assert_eq!(state.preview(v), expected);
                assert_eq!(state.commit(v), expected);
            }
            assert_eq!(state.initialize(&data[..6]), super::rma(&data[..6], period));
            assert_eq!(state.commit(7.), super::rma(&data[..7], period)[6]);
        }
    }
}
