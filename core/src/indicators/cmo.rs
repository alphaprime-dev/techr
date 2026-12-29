/// Return the Chande Momentum Oscillator using Wilder-smoothed gains and losses.
pub fn cmo(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    compute(data.iter().map(|v| v.filter(|x| x.is_finite())), period)
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`cmo`].
    pub fn cmo(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        if period < 2 || period >= self.0.len() {
            return None;
        }
        Some((compute(self.0.iter().copied().map(Some), period), period))
    }
}

fn compute<T: Default + From<f64> + Copy>(
    rows: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
) -> Vec<T> {
    let mut out = vec![T::default(); rows.len()];
    if period < 2 || period >= rows.len() {
        return out;
    }
    let inv = (period as f64).recip();
    let scale = period as f64 - 1.;
    let score = |up: f64, down: f64| {
        T::from(if up + down == 0. {
            0.
        } else {
            100. * ((up - down) / (up + down))
        })
    };
    let mut rows = rows.zip(&mut out);
    // Seed each uninterrupted run with the first period of price changes.
    'runs: while let Some(mut previous) = rows.find_map(|(price, _)| price) {
        let (mut up, mut down) = (0., 0.);
        for _ in 1..period {
            let Some((Some(price), _)) = rows.next() else {
                continue 'runs;
            };
            let delta = price - previous;
            previous = price;
            up += delta.max(0.);
            down += (-delta).max(0.);
        }
        for (price, value) in rows.by_ref() {
            let Some(price) = price else {
                break;
            };
            let delta = price - previous;
            previous = price;
            up = (up + delta.max(0.)) * inv;
            down = (down + (-delta).max(0.)) * inv;
            *value = score(up, down);
            up *= scale;
            down *= scale;
        }
    }
    out
}

pub mod stream {
    #[derive(Clone)]
    pub struct Cmo {
        period: usize,
        previous: Option<f64>,
        count: usize,
        up: f64,
        down: f64,
    }

    impl Default for Cmo {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Cmo {
        pub const DEFAULT_PERIOD: usize = 14;
        pub fn new(period: usize) -> Self {
            Self {
                period,
                previous: None,
                count: 0,
                up: 0.,
                down: 0.,
            }
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.period);
        }

        pub fn initialize(&mut self, data: &[Option<f64>]) -> Vec<Option<f64>> {
            self.reset();
            data.iter().map(|&v| self.commit(v)).collect()
        }

        pub fn preview(&self, value: impl Into<Option<f64>>) -> Option<f64> {
            self.clone().commit(value)
        }

        pub fn commit(&mut self, value: impl Into<Option<f64>>) -> Option<f64> {
            if self.period < 2 {
                return None;
            }
            let Some(price) = value.into().filter(|x| x.is_finite()) else {
                self.reset();
                return None;
            };
            let delta = price - self.previous.replace(price)?;
            self.up += delta.max(0.);
            self.down += (-delta).max(0.);
            self.count += 1;
            if self.count < self.period {
                return None;
            }
            let inv = (self.period as f64).recip();
            let up = self.up * inv;
            let down = self.down * inv;
            self.up = up * (self.period as f64 - 1.);
            self.down = down * (self.period as f64 - 1.);
            Some(if up + down == 0. {
                0.
            } else {
                100. * ((up - down) / (up + down))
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
        let expected = super::cmo(&data, 14);
        let mut state = super::stream::Cmo::default();
        for (i, &v) in data.iter().enumerate() {
            state.preview(999.);
            let point = expected[i];
            assert_eq!(state.preview(v), point);
            assert_eq!(state.commit(v), point);
        }
        assert_eq!(state.initialize(&data), expected);
    }
}
