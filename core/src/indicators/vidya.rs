/// Return the Variable Index Dynamic Average with smoothing scaled by absolute price efficiency.
pub fn vidya(data: &[Option<f64>], period: usize, cmo_period: usize) -> Vec<Option<f64>> {
    vidya_values(data, period, cmo_period)
}

/// Compute [`vidya`] on contiguous inputs.
pub fn vidya_dense(data: &[f64], period: usize, cmo_period: usize) -> Vec<Option<f64>> {
    vidya_values(data, period, cmo_period)
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`vidya`].
    pub fn vidya(&self, period: usize, cmo_period: usize) -> Option<(Vec<f64>, usize)> {
        if period < 2 || cmo_period < 2 || cmo_period >= self.0.len() {
            return None;
        }
        let mut out = vec![0.; self.0.len()];
        vidya_run(
            self.0,
            cmo_period,
            2.0 / (period as f64 + 1.0),
            Some,
            |i, v| out[i] = v,
        );
        Some((out, cmo_period))
    }
}

pub(super) fn vidya_values<T: Copy + Into<Option<f64>>>(
    data: &[T],
    period: usize,
    cmo_period: usize,
) -> Vec<Option<f64>> {
    if period == 1 && cmo_period >= 2 {
        return data
            .iter()
            .map(|&x| x.into().filter(|v| v.is_finite()))
            .collect();
    }
    let mut out = vec![None; data.len()];
    if period == 0 || cmo_period < 2 || cmo_period >= data.len() {
        return out;
    }
    let alpha = 2. / (period as f64 + 1.);
    vidya_run(
        data,
        cmo_period,
        alpha,
        |v| v.into().filter(|x| x.is_finite()),
        |i, v| out[i] = Some(v),
    );
    out
}

pub(super) fn vidya_run<T: Copy + Into<Option<f64>>>(
    data: &[T],
    cmo_period: usize,
    alpha: f64,
    price: impl Fn(T) -> Option<f64>,
    mut emit: impl FnMut(usize, f64),
) {
    let (mut avg, mut total, mut prev) = (0., 0., 0.);
    let (mut start, mut last_change) = (0, 0);
    for (i, &value) in data.iter().enumerate() {
        let Some(x) = price(value) else {
            start = i + 1;
            continue;
        };
        if i == start {
            avg = x;
            total = 0.;
            prev = x;
            continue;
        }
        let change = (x - prev).abs();
        prev = x;
        if change != 0. {
            last_change = i;
        }
        let base = i.saturating_sub(cmo_period).max(start);
        total += change;
        let old = data[base].into().unwrap();
        if total > 0. {
            let weight = alpha * ((x - old).abs() / total).min(1.);
            avg += weight * (x - avg);
        }
        if i - start >= cmo_period {
            emit(i, avg);
            let next = base + 1;
            total =
                crate::utils::remaining_movement(total, old, &data[next..=i], last_change <= next);
        }
    }
}

#[test]
fn a_single_new_move_has_full_efficiency_after_fractional_moves_expire() {
    let prices = [1.1, 0.2, 0., 0., 1e-30].map(Some);
    assert_eq!(super::er(&prices, 2)[4], Some(1.));
    assert!((vidya_values(&prices, 3, 2)[4].unwrap() - 0.08125).abs() < 1e-15);
}

pub mod stream {
    #[derive(Clone)]
    pub struct Vidya {
        period: usize,
        cmo_period: usize,
        avg: f64,
        total: f64,
        changes: usize,
        prices: crate::indicators::history::History<f64>,
    }

    impl Default for Vidya {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD, Self::DEFAULT_CMO_PERIOD)
        }
    }

    impl Vidya {
        pub const DEFAULT_PERIOD: usize = 12;
        pub const DEFAULT_CMO_PERIOD: usize = 9;
        pub fn new(period: usize, cmo_period: usize) -> Self {
            Self {
                period,
                cmo_period,
                avg: 0.,
                total: 0.,
                changes: 0,
                prices: Default::default(),
            }
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.period, self.cmo_period);
        }

        pub fn initialize(&mut self, data: &[Option<f64>]) -> Vec<Option<f64>> {
            self.reset();
            data.iter().map(|&v| self.commit(v)).collect()
        }

        pub fn preview(&self, value: impl Into<Option<f64>>) -> Option<f64> {
            let price = value.into().filter(|v| v.is_finite())?;
            if self.cmo_period < 2 || self.period == 0 {
                return None;
            }
            if self.period == 1 {
                return Some(price);
            }
            if self.prices.len() < self.cmo_period {
                return None;
            }
            let total = self.total + (price - self.prices.back()?).abs();
            Some(self.next_average(price, total))
        }

        fn next_average(&self, price: f64, total: f64) -> f64 {
            if total == 0. {
                return self.avg;
            }
            let weight =
                (2. / (self.period as f64 + 1.)) * ((price - self.prices[0]).abs() / total).min(1.);
            self.avg + weight * (price - self.avg)
        }

        pub fn commit(&mut self, value: impl Into<Option<f64>>) -> Option<f64> {
            let Some(price) = value.into().filter(|v| v.is_finite()) else {
                self.reset();
                return None;
            };
            if self.cmo_period < 2 || self.period == 0 {
                return None;
            }
            if self.period == 1 {
                return Some(price);
            }
            let Some(&prev) = self.prices.back() else {
                self.prices.push_back(price);
                self.avg = price;
                return None;
            };
            let change = (price - prev).abs();
            self.changes += usize::from(change != 0.);
            self.total += change;
            let old = self.prices[0];
            self.avg = self.next_average(price, self.total);
            self.prices.push_back(price);
            if self.prices.len() <= self.cmo_period {
                return None;
            }
            self.prices.pop_front();
            let removed = (self.prices[0] - old).abs();
            self.changes -= usize::from(removed != 0.);
            self.total =
                crate::utils::remaining_sum(self.total, removed, self.changes == 0, || {
                    self.prices
                        .iter()
                        .zip(self.prices.iter().skip(1))
                        .map(|(a, b)| (b - a).abs())
                });
            Some(self.avg)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_tracks_changes_across_gaps_and_reinitialization() {
        let mut data: Vec<_> = (0..100)
            .map(|i| Some(((i * 13) % 29) as f64 / 5.))
            .collect();
        data[48] = None;
        let expected = super::vidya(&data, 12, 9);
        let mut state = super::stream::Vidya::default();
        for (i, &v) in data.iter().enumerate() {
            state.preview(999.);
            let point = expected[i];
            assert_eq!(state.preview(v), point);
            assert_eq!(state.commit(v), point);
        }
        assert_eq!(state.initialize(&data), expected);
    }

    #[test]
    fn vidya_restarts_after_a_gap_and_handles_flat_prices() {
        let prices = [
            Some(1.),
            Some(2.),
            Some(4.),
            None,
            Some(2.),
            Some(2.),
            Some(2.),
        ];

        let values = vidya(&prices, 3, 2);
        assert_eq!(&values[..2], &[None; 2]);
        assert!((values[2].unwrap() - (2.75)).abs() < 1e-10);
        assert_eq!(&values[3..], &[None, None, None, Some(2.)]);
    }
}
