/// Return Ehlers' two-pole Super Smoother, restarting after gaps.
pub fn ssf(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    ssf_from_iter(data.iter().copied(), period)
}

/// Compute [`ssf`] from a stream of nullable prices.
pub fn ssf_from_iter(
    data: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
) -> Vec<Option<f64>> {
    compute(data.map(|v| v.filter(|x| x.is_finite())), period)
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`ssf`].
    pub fn ssf(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        if !(period >= 2 && period.max(4) <= self.0.len()) {
            return None;
        }
        Some((
            compute(self.0.iter().copied().map(Some), period),
            period.max(4) - 1,
        ))
    }
}

fn compute<O: From<f64> + Default + Clone>(
    data: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
) -> Vec<O> {
    if period == 1 {
        return data.map(|v| v.map(O::from).unwrap_or_default()).collect();
    }
    let mut out = vec![O::default(); data.len()];
    if period == 0 || period > data.len() {
        return out;
    }
    let (a, b, c) = coefficients(period);
    let warmup = period.max(4);
    let mut rows = data.zip(&mut out);
    'run: loop {
        let (mut older, mut prev, mut last) = (0.0, 0.0, 0.0);
        for count in 1..=warmup {
            let Some((v, row)) = rows.next() else {
                return out;
            };
            let Some(price) = v else {
                continue 'run;
            };
            let value = if count <= 3 {
                price
            } else {
                b.mul_add(prev, c.mul_add(older, a * (price + last)))
            };
            older = prev;
            prev = value;
            last = price;
            if count == warmup {
                *row = O::from(value);
            }
        }
        // Unroll two sequential updates without reordering the recurrence.
        loop {
            for _ in 0..2 {
                let Some((v, row)) = rows.next() else {
                    return out;
                };
                let Some(price) = v else {
                    continue 'run;
                };
                let value = b.mul_add(prev, c.mul_add(older, a * (price + last)));
                older = prev;
                prev = value;
                last = price;
                *row = O::from(value);
            }
        }
    }
}

fn coefficients(period: usize) -> (f64, f64, f64) {
    // TA-Lib uses a truncated pi for decay and degrees for the phase.
    #[allow(clippy::approx_constant)]
    let decay = (-1.414 * 3.14159 / period as f64).exp();
    let phase = (1.414 * 180.0 / period as f64).to_radians();
    let b = 2.0 * decay * phase.cos();
    let c = -decay * decay;
    let a = (1.0 - b - c) * 0.5;
    (a, b, c)
}

pub mod stream {
    #[derive(Clone)]
    pub struct Ssf {
        period: usize,
        a: f64,
        b: f64,
        c: f64,
        count: usize,
        older: f64,
        prev: f64,
        last: f64,
    }

    impl Default for Ssf {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Ssf {
        pub const DEFAULT_PERIOD: usize = 10;
        pub fn new(period: usize) -> Self {
            let (a, b, c) = super::coefficients(period.max(1));
            Self {
                period,
                a,
                b,
                c,
                count: 0,
                older: 0.,
                prev: 0.,
                last: 0.,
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
            let Some(price) = value.into().filter(|v| v.is_finite()) else {
                self.count = 0;
                return None;
            };
            if self.period <= 1 {
                return (self.period == 1).then_some(price);
            }
            self.count += 1;
            let current = if self.count <= 3 {
                price
            } else {
                self.b.mul_add(
                    self.prev,
                    self.c.mul_add(self.older, self.a * (price + self.last)),
                )
            };
            self.older = self.prev;
            self.prev = current;
            self.last = price;
            (self.count >= self.period.max(4)).then_some(current)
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
        let expected = super::ssf(&data, 10);
        let mut state = super::stream::Ssf::default();
        for (i, &v) in data.iter().enumerate() {
            state.preview(999.);
            let point = expected[i];
            assert_eq!(state.preview(v), point);
            assert_eq!(state.commit(v), point);
        }
        assert_eq!(state.initialize(&data), expected);
    }
}
