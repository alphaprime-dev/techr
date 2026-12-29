use super::efficiency::with_efficiency;

/// Return Kaufman's adaptive moving average, with smoothing driven by price efficiency.
pub fn kama(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period == 1 {
        return crate::ema(data, 1);
    }
    with_efficiency(data, period, kama_step)
}

fn kama_step(current: f64, prev: f64, ratio: f64, _: f64) -> f64 {
    let slow = 2.0 / 31.0;
    let alpha = (ratio * (2.0 / 3.0 - slow) + slow).powi(2);
    alpha.mul_add(current - prev, prev)
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`kama`].
    pub fn kama(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        self.efficiency(period, kama_step)
    }
}

pub mod stream {
    use std::collections::VecDeque;

    #[derive(Clone)]
    pub struct Kama {
        period: usize,
        prices: VecDeque<f64>,
        volatility: f64,
        unchanged: usize,
        average: Option<f64>,
    }

    impl Default for Kama {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Kama {
        pub const DEFAULT_PERIOD: usize = 30;

        pub fn new(period: usize) -> Self {
            Self {
                period,
                prices: VecDeque::new(),
                volatility: 0.,
                unchanged: 0,
                average: None,
            }
        }

        pub fn initialize(&mut self, data: &[Option<f64>]) -> Vec<Option<f64>> {
            self.reset();
            data.iter().map(|&v| self.commit(v)).collect()
        }

        pub fn preview(&self, value: impl Into<Option<f64>>) -> Option<f64> {
            let price = value.into().filter(|x| x.is_finite())?;
            if self.period == 1 {
                return Some(price);
            }
            if self.prices.len() != self.period {
                return None;
            }
            let first = self.prices.front()?;
            let last = self.prices.back()?;
            let volatility = self.volatility + (price - last).abs();
            let change = (price - first).abs();
            let ratio = if change >= volatility {
                1.
            } else {
                change / volatility
            };
            Some(super::kama_step(
                price,
                self.average.unwrap_or(*last),
                ratio,
                price - first,
            ))
        }

        pub fn commit(&mut self, value: impl Into<Option<f64>>) -> Option<f64> {
            let Some(price) = value.into().filter(|x| x.is_finite()) else {
                self.reset();
                return None;
            };
            match self.period {
                0 => return None,
                1 => return Some(price),
                _ => {}
            }
            self.average = self.preview(price);
            if let Some(&last) = self.prices.back() {
                self.volatility += (price - last).abs();
                self.unchanged = if price == last { self.unchanged + 1 } else { 0 };
            }
            self.prices.push_back(price);
            if self.prices.len() > self.period {
                let first = self.prices.pop_front().unwrap();
                self.volatility = crate::utils::remaining_sum(
                    self.volatility,
                    (self.prices[0] - first).abs(),
                    self.unchanged >= self.period - 1,
                    || {
                        self.prices
                            .iter()
                            .zip(self.prices.iter().skip(1))
                            .map(|(a, b)| (b - a).abs())
                    },
                );
            }
            self.average
        }

        pub fn reset(&mut self) {
            self.prices.clear();
            self.average = None;
            self.volatility = 0.;
            self.unchanged = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{kama, stream::Kama};

    #[test]
    fn previews_preserve_kama_through_flat_windows_and_gaps() {
        let prices = [
            3.,
            1.,
            2.,
            4.,
            4.,
            4.,
            4.,
            5.,
            2.,
            f64::NAN,
            3.,
            4.,
            2.,
            8.,
            9.,
        ]
        .map(Some);
        for period in [0, 1, 2, 3, 4] {
            let expected = kama(&prices, period);
            let mut state = Kama::new(period);
            assert_eq!(state.initialize(&prices[..4]), expected[..4]);
            for (&price, &value) in prices[4..].iter().zip(&expected[4..]) {
                state.preview(123.);
                assert_eq!(state.preview(price), value);
                assert_eq!(state.commit(price), value);
            }
        }
    }
}
