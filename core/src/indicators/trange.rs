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

pub mod stream {

    #[derive(Clone, Default)]
    pub struct Trange {
        previous: Option<f64>,
    }

    impl Trange {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn reset(&mut self) {
            self.previous = None;
        }

        pub fn initialize(
            &mut self,
            highs: &[Option<f64>],
            lows: &[Option<f64>],
            closes: &[Option<f64>],
        ) -> Vec<Option<f64>> {
            self.reset();
            if highs.len() != lows.len() || highs.len() != closes.len() {
                return vec![None; highs.len()];
            }
            (0..highs.len())
                .map(|i| self.commit(highs[i], lows[i], closes[i]))
                .collect()
        }

        pub fn preview(
            &self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
        ) -> Option<f64> {
            self.clone().commit(high, low, close)
        }

        pub fn commit(
            &mut self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
        ) -> Option<f64> {
            let previous = std::mem::replace(&mut self.previous, close.into());
            let values = [high.into()?, low.into()?, previous?];
            values
                .into_iter()
                .all(f64::is_finite)
                .then(|| super::calc_trange(values))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_preserves_previous_close_and_recovers_after_gaps() {
        let high = [
            Some(4.),
            Some(9.),
            None,
            Some(4.),
            Some(0.),
            Some(4.),
            Some(1.),
            Some(10.),
        ];
        let low = [
            Some(2.),
            Some(8.),
            Some(2.),
            Some(2.),
            Some(0.),
            None,
            Some(0.),
            Some(8.),
        ];
        let mut state = super::stream::Trange::new();
        let expected = super::trange(&high, &low, &low);
        for i in 0..high.len() {
            state.preview(100., 0., 22.);
            assert_eq!(state.preview(high[i], low[i], low[i]), expected[i]);
            assert_eq!(state.commit(high[i], low[i], low[i]), expected[i]);
        }
        assert_eq!(state.initialize(&high, &low, &low), expected);
    }

    #[test]
    fn trange_includes_overnight_moves_and_uses_the_previous_close() {
        let high = [Some(4.), Some(9.), None, Some(4.), Some(0.)];
        let low = [Some(2.), Some(8.), Some(2.), Some(2.), Some(0.)];

        assert_eq!(
            trange(&high, &low, &low),
            [None, Some(7.), None, Some(2.), Some(2.)]
        );
    }
}
