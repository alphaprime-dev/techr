/// Return the True Strength Index from double-smoothed changes and their absolute magnitudes.
pub fn tsi(data: &[Option<f64>], first_period: usize, second_period: usize) -> Vec<Option<f64>> {
    tsi_iter(data, first_period, second_period).collect()
}

/// Yield [`tsi`] for dense or nullable prices, skipping non-finite changes.
pub fn tsi_iter<T: Copy + Into<Option<f64>>>(
    data: &[T],
    first_period: usize,
    second_period: usize,
) -> impl Iterator<Item = Option<f64>> + '_ {
    let mut state = stream::Tsi::new(first_period, second_period);
    data.iter().map(move |&v| state.commit(v))
}
#[derive(Clone)]
struct MomentumEma {
    values: [f64; 2],
    period: usize,
    remaining: usize,
    alpha: f64,
}

impl MomentumEma {
    fn new(period: usize) -> Self {
        Self {
            values: [0.0; 2],
            period,
            remaining: period,
            alpha: 2.0 / (period as f64 + 1.0),
        }
    }

    fn update(&mut self, input: [f64; 2]) -> Option<[f64; 2]> {
        if self.remaining > 0 {
            for (sum, v) in self.values.iter_mut().zip(input) {
                *sum += v;
            }
            self.remaining -= 1;
            if self.remaining > 0 {
                return None;
            }
            for sum in &mut self.values {
                *sum /= self.period as f64;
            }
        } else {
            for (avg, v) in self.values.iter_mut().zip(input) {
                *avg = self.alpha.mul_add(v - *avg, *avg);
            }
        }
        Some(self.values)
    }
}

pub mod stream {
    #[derive(Clone)]
    pub struct Tsi {
        first_period: usize,
        second_period: usize,
        first: super::MomentumEma,
        second: super::MomentumEma,
        previous: Option<f64>,
    }

    impl Default for Tsi {
        fn default() -> Self {
            Self::new(Self::DEFAULT_FIRST_PERIOD, Self::DEFAULT_SECOND_PERIOD)
        }
    }

    impl Tsi {
        pub const DEFAULT_FIRST_PERIOD: usize = 25;
        pub const DEFAULT_SECOND_PERIOD: usize = 13;
        pub fn new(first_period: usize, second_period: usize) -> Self {
            Self {
                first_period,
                second_period,
                first: super::MomentumEma::new(first_period),
                second: super::MomentumEma::new(second_period),
                previous: None,
            }
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.first_period, self.second_period);
        }

        pub fn initialize(&mut self, data: &[Option<f64>]) -> Vec<Option<f64>> {
            self.reset();
            data.iter().map(|&v| self.commit(v)).collect()
        }

        pub fn preview(&self, value: impl Into<Option<f64>>) -> Option<f64> {
            self.clone().commit(value)
        }

        pub fn commit(&mut self, value: impl Into<Option<f64>>) -> Option<f64> {
            if self.first_period < 2 || self.second_period < 2 {
                return None;
            }
            let current = value.into();
            let previous = std::mem::replace(&mut self.previous, current);
            let change = current? - previous?;
            if !change.is_finite() {
                return None;
            }
            let smoothed = self.first.update([change, change.abs()])?;
            let [momentum, magnitude] = self.second.update(smoothed)?;
            Some(if magnitude < f64::MIN_POSITIVE {
                0.
            } else {
                100. * (momentum / magnitude)
            })
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn stream_tracks_changes_across_gaps_and_reinitialization() {
        let mut data: Vec<_> = (0..100)
            .map(|i| Some(((i * 13) % 29) as f64 / 5.))
            .collect();
        data[48] = None;
        let expected = super::tsi(&data, 25, 13);
        let mut state = super::stream::Tsi::default();
        for (i, &v) in data.iter().enumerate() {
            state.preview(999.);
            let point = expected[i];
            assert_eq!(state.preview(v), point);
            assert_eq!(state.commit(v), point);
        }
        assert_eq!(state.initialize(&data), expected);
    }
}
