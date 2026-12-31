/// Computes a simple moving average over an aligned nullable series.
///
/// The returned vector keeps the same length as the input and emits `None`
/// until the first full `period` window has been observed.
pub fn sma(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    sma_impl(data, period)
}

impl super::FinitePrices<'_> {
    /// Return the simple moving average and the number of leading rows to mask.
    pub fn sma(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        (period > 0 && period <= self.0.len()).then(|| (sma_impl(self.0, period), period - 1))
    }
}

fn sma_impl<T: crate::utils::WindowValue>(data: &[T], period: usize) -> Vec<T> {
    let mut result = vec![T::default(); data.len()];
    if period == 0 {
        return result;
    }
    let mut sum = 0.0;
    let mut run = 0;
    let mut last_nonzero_end = 0;
    for (i, value) in data.iter().enumerate() {
        let Some(value) = (*value).into() else {
            sum = 0.0;
            run = 0;
            continue;
        };
        run += 1;
        if value != 0. {
            last_nonzero_end = i + 1;
        }
        sum += value;
        if run >= period {
            result[i] = T::from(sum / period as f64);
            let start = i + 1 - period;
            sum = crate::utils::remaining_sum(
                sum,
                data[start].into().unwrap(),
                last_nonzero_end <= start + 1,
                || data[start + 1..=i].iter().copied().filter_map(Into::into),
            );
        }
    }
    result
}

pub mod stream {

    #[derive(Clone)]
    pub struct Sma {
        period: usize,
        window: crate::indicators::history::History<f64>,
        sum: f64,
        nonzero: usize,
    }

    impl Default for Sma {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Sma {
        pub const DEFAULT_PERIOD: usize = 30;

        pub fn new(period: usize) -> Self {
            Self {
                period,
                window: Default::default(),
                sum: 0.,
                nonzero: 0,
            }
        }

        pub fn initialize(&mut self, data: &[Option<f64>]) -> Vec<Option<f64>> {
            self.reset();
            data.iter().map(|&v| self.commit(v)).collect()
        }

        pub fn preview(&self, value: impl Into<Option<f64>>) -> Option<f64> {
            let price = value.into()?;
            (self.window.len() + 1 == self.period).then(|| (self.sum + price) / self.period as f64)
        }

        pub fn commit(&mut self, value: impl Into<Option<f64>>) -> Option<f64> {
            let Some(value) = value.into() else {
                self.reset();
                return None;
            };
            let result = self.preview(value);
            if self.period > 1 {
                self.sum += value;
                self.nonzero += usize::from(value != 0.);
                self.window.push_back(value);
                if self.window.len() == self.period {
                    let old = self.window.pop_front().unwrap();
                    self.nonzero -= usize::from(old != 0.);
                    self.sum =
                        crate::utils::remaining_sum(self.sum, old, self.nonzero == 0, || {
                            self.window.iter().copied()
                        });
                }
            }
            result
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.period);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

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
            let mut state = super::stream::Sma::new(period);
            for (i, &v) in data.iter().enumerate() {
                let expected = super::sma(&data[..=i], period)[i];
                state.preview(500.);
                assert_eq!(state.preview(v), expected);
                assert_eq!(state.commit(v), expected);
            }
            assert_eq!(state.initialize(&data[..6]), super::sma(&data[..6], period));
            assert_eq!(state.commit(7.), super::sma(&data[..7], period)[6]);
        }
    }

    /// Verifies the standard SMA output against fixture data.
    #[test]
    fn test_sma() {
        // Given
        let test_cases = vec!["005930", "TSLA"];

        // When
        for symbol in test_cases {
            let input = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");
            let result = sma(&input, 20);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/sma_{}.json",
                symbol
            ));

            // Then
            assert_eq!(
                round_vec(result, 8),
                expected,
                "SMA test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_sma_with_prefix_gap() {
        let aligned = vec![None, None, Some(1.0), Some(2.0), Some(3.0), Some(4.0)];
        let expected = vec![None, None, None, Some(1.5), Some(2.5), Some(3.5)];

        let result = sma(&aligned, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_sma_with_interior_gap_invalidates_window() {
        let aligned = vec![Some(1.0), Some(2.0), None, Some(4.0), Some(5.0)];
        let expected = vec![None, Some(1.5), None, None, Some(4.5)];

        let result = sma(&aligned, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_sma_full_window_invalidation() {
        let aligned = vec![Some(1.0), None, None, Some(4.0)];
        let expected = vec![None, None, None, None];

        let result = sma(&aligned, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn sma_clears_fractional_residue_in_zero_windows() {
        let prices = [0.1, 0.2, 0., 0., 1e-30].map(Some);
        assert_eq!(&sma(&prices, 2)[3..], &[Some(0.), Some(5e-31)]);
        assert_eq!(sma(&[0.1, 0.2, 0., 1e-30].map(Some), 2)[3], Some(5e-31));
    }
}
