/// Computes an exponential moving average over an aligned nullable series.
///
/// The returned vector keeps the same length as the input and emits `None`
/// until `period` valid observations have been observed. Gaps emit `None`
/// without resetting the seed or EMA state.
pub fn ema(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    smooth(
        0,
        data.iter().copied().map(|v| v.filter(|x| x.is_finite())),
        period,
        2.0 / (period as f64 + 1.0),
    )
}

pub(super) fn smooth<O: Default + From<f64> + Clone>(
    offset: usize,
    data: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
    alpha: f64,
) -> Vec<O> {
    if period == 1 && offset == 0 {
        return data.map(|v| v.map(O::from).unwrap_or_default()).collect();
    }
    let mut result = vec![O::default(); offset + data.len()];
    if period == 0 || period > data.len() {
        return result;
    }
    let mut rows = data.enumerate().filter_map(|(i, v)| Some((i, v?)));
    let mut sum = 0.;
    for _ in 1..period {
        let Some((_, price)) = rows.next() else {
            return result;
        };
        sum += price;
    }
    let Some((i, price)) = rows.next() else {
        return result;
    };
    let mut ema = (sum + price) / period as f64;
    result[offset + i] = O::from(ema);
    for (i, price) in rows {
        ema = blend(ema, price, alpha);
        result[offset + i] = O::from(ema);
    }
    result
}

fn blend(previous: f64, price: f64, alpha: f64) -> f64 {
    price * alpha + previous * (1. - alpha)
}

pub mod stream {
    #[derive(Clone)]
    pub struct Ema {
        period: usize,
        alpha: f64,
        count: usize,
        sum: f64,
        average: Option<f64>,
    }

    impl Default for Ema {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Ema {
        pub const DEFAULT_PERIOD: usize = 30;

        pub fn new(period: usize) -> Self {
            Self {
                period,
                alpha: 2. / (period as f64 + 1.),
                count: 0,
                sum: 0.,
                average: None,
            }
        }
        pub(in crate::indicators) fn wilder(period: usize) -> Self {
            Self {
                alpha: 1. / period as f64,
                ..Self::new(period)
            }
        }

        pub fn initialize(&mut self, data: &[Option<f64>]) -> Vec<Option<f64>> {
            self.reset();
            data.iter().map(|&v| self.commit(v)).collect()
        }

        pub fn preview(&self, value: impl Into<Option<f64>>) -> Option<f64> {
            self.clone().commit(value)
        }

        pub fn commit(&mut self, value: impl Into<Option<f64>>) -> Option<f64> {
            self.commit_with(value.into(), super::blend)
        }

        pub(in crate::indicators) fn commit_with(
            &mut self,
            value: Option<f64>,
            blend: impl FnOnce(f64, f64, f64) -> f64,
        ) -> Option<f64> {
            let price = value.filter(|x| x.is_finite())?;
            match self.period {
                0 => return None,
                1 => return Some(price),
                _ => {}
            }
            if let Some(previous) = self.average {
                self.average = Some(blend(previous, price, self.alpha));
            } else {
                self.sum += price;
                self.count += 1;
                if self.count == self.period {
                    self.average = Some(self.sum / self.period as f64);
                }
            }
            self.average
        }

        pub fn reset(&mut self) {
            *self = Self {
                alpha: self.alpha,
                ..Self::new(self.period)
            };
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
            let mut state = super::stream::Ema::new(period);
            for (i, &v) in data.iter().enumerate() {
                let expected = super::ema(&data[..=i], period)[i];
                state.preview(500.);
                assert_eq!(state.preview(v), expected);
                assert_eq!(state.commit(v), expected);
            }
            assert_eq!(state.initialize(&data[..6]), super::ema(&data[..6], period));
            assert_eq!(state.commit(7.), super::ema(&data[..7], period)[6]);
        }
    }

    /// Verifies the standard EMA output against fixture data.
    #[test]
    fn test_ema() {
        // Given
        let test_cases = vec!["005930", "TSLA"];

        // When
        for symbol in test_cases {
            let input = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");
            let result = ema(&input, 20);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/ema_{}.json",
                symbol
            ));

            // Then
            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "EMA test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_ema_period_one_preserves_finite_values_and_gaps() {
        let input = [
            Some(f64::NAN),
            Some(42.0),
            Some(f64::INFINITY),
            None,
            Some(f64::NEG_INFINITY),
        ];

        assert_eq!(ema(&input, 1), vec![None, Some(42.0), None, None, None]);
    }

    #[test]
    fn test_ema_with_prefix_gap() {
        let aligned = vec![None, None, Some(1.0), Some(2.0), Some(3.0), Some(4.0)];
        let expected = vec![None, None, None, Some(1.5), Some(2.5), Some(3.5)];

        let result = ema(&aligned, 2);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_ema_with_interior_gaps_resumes_from_prior_state() {
        let aligned = vec![None, None, Some(1.0), Some(2.0), None, Some(3.0), Some(4.0)];
        let expected = vec![None, None, None, Some(1.5), None, Some(2.5), Some(3.5)];

        let result = ema(&aligned, 2);

        assert_eq!(result, expected);
    }
}
