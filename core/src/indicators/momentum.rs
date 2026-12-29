use super::MaType;
use crate::utils::WindowValue;
use std::ops::Range;

// TA-Lib seeds Wilder averages with the first full period of differences
// and assigns neutral strength to a flat series.
pub(super) struct Strength {
    period: usize,
    count: usize,
    gain: f64,
    loss: f64,
}

impl Strength {
    pub(super) fn new(period: usize) -> Self {
        Self {
            period,
            count: 0,
            gain: 0.,
            loss: 0.,
        }
    }

    pub(super) fn update(&mut self, d: f64) -> Option<f64> {
        let p = self.period as f64;
        let up = d.max(0.);
        let down = (-d).max(0.);
        if self.count < self.period {
            self.gain += up;
            self.loss += down;
            self.count += 1;
            if self.count < self.period {
                return None;
            }
            self.gain /= p;
            self.loss /= p;
        } else {
            self.gain = (self.gain * (p - 1.) + up) / p;
            self.loss = (self.loss * (p - 1.) + down) / p;
        }
        let total = self.gain + self.loss;
        Some(if total < f64::MIN_POSITIVE {
            50.
        } else {
            100. * (self.gain / total)
        })
    }
}

pub(super) fn average(data: &[Option<f64>], period: usize, kind: MaType) -> Vec<Option<f64>> {
    if period == 1 {
        data.to_vec()
    } else {
        kind.apply(data, period)
    }
}

pub(super) fn seed<T: Copy + Into<Option<f64>>>(prices: &[T]) -> f64 {
    prices.iter().copied().filter_map(Into::into).sum::<f64>() / prices.len() as f64
}

pub(super) fn write_macd<T: From<f64>>(
    out: &mut (Vec<T>, Vec<T>, Vec<T>),
    i: usize,
    line: f64,
    signal: f64,
) {
    out.0[i] = T::from(line);
    out.1[i] = T::from(signal);
    out.2[i] = T::from(line - signal);
}

pub(super) fn extrema<T: Copy + Into<Option<f64>>>(
    h: &[T],
    l: &[T],
    r: Range<usize>,
    period: usize,
    mut write: impl FnMut(usize, f64, f64),
) {
    crate::utils::for_each_rolling_block(
        r.len(),
        period,
        |i| Some((h[r.start + i].into()?, l[r.start + i].into()?)),
        |(x, y), (a, b)| (x.max(a), y.min(b)),
        |i, (x, y)| write(r.start + i, x, y),
    );
}

pub(super) struct Average {
    period: usize,
    count: usize,
    beta: f64,
    value: f64,
}

impl Average {
    pub(super) fn new(period: usize) -> Self {
        Self {
            period,
            count: 0,
            beta: (period as f64 - 1.) / (period as f64 + 1.),
            value: 0.,
        }
    }

    pub(super) fn wilder(period: usize) -> Self {
        Self {
            beta: 1. - 1. / period as f64,
            ..Self::new(period)
        }
    }

    pub(super) fn update(&mut self, x: f64) -> Option<f64> {
        if self.count < self.period {
            self.value += x;
            self.count += 1;
            if self.count < self.period {
                return None;
            }
            self.value /= self.period as f64;
        } else {
            self.value = self.beta.mul_add(self.value, (1. - self.beta) * x);
        }
        Some(self.value)
    }
}

pub(super) fn runs<T: WindowValue, const N: usize>(
    data: [&[T]; N],
    mut run: impl FnMut(Range<usize>),
) {
    let len = data[0].len();
    if data.iter().any(|a| a.len() != len) {
        return;
    }
    let mut start = 0;
    for i in 0..len {
        if !data.iter().all(|a| a[i].finite().is_some()) {
            if i > start {
                run(start..i);
            }
            start = i + 1;
        }
    }
    if len > start {
        run(start..len);
    }
}

#[cfg(test)]
// Each flat run is exactly long enough for a single result.
macro_rules! flat_after_gap {
    ($name:ident, $warmup:literal, $expected:expr, |$x:ident| $calc:expr) => {
        #[test]
        fn $name() {
            let mut $x = [Some(7.); 2 * $warmup + 3];
            $x[$warmup + 1] = None;
            let mut expected = [None; 2 * $warmup + 3];
            expected[$warmup] = Some($expected);
            expected[2 * $warmup + 2] = Some($expected);
            assert_eq!($calc, expected);
        }
    };
}

#[cfg(test)]
pub(super) use flat_after_gap;

#[cfg(test)]
mod tests {
    use super::super::*;
    #[test]
    fn dense_inputs_handle_nonfinite_bars_or_request_nullable_fallback() {
        let mut prices = std::array::from_fn::<_, 128, _>(|i| (i * 17 % 23) as f64 + 1.);
        prices[55] = f64::NAN;
        prices[56] = f64::INFINITY;
        let nullable = prices.map(|v| v.is_finite().then_some(v));
        let d = &prices;
        let n = &nullable;
        assert!(si_dense(d, d, d, d, 3.).is_none());
        assert!(asi_dense(d, d, d, d, 3.).is_none());
        assert_eq!(choptr_dense(d, d, d, 14), choptr(n, n, n, 14));
        assert!(pso_dense(d, d, d, 8, 5).is_none());
        assert!(fisher_dense(d, d, 10).is_none());
        assert!(fractal_dense(d, d, 2, 2).is_none());
        assert!(kdj_dense(d, d, d, 9, 3, MaType::Rma, 3, MaType::Rma).is_none());
        assert!(macdv_dense(d, d, d, 12, 26, 9).is_none());
        assert!(smi_dense(d, d, d, 13, 2, 25, 9).is_none());
        assert!(vortex_dense(d, d, d, 14).is_none());
    }
}
