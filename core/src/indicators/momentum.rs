use super::history::History;
use super::{stream, MaType};
use crate::utils::WindowValue;
use std::ops::Range;

macro_rules! smoothers {
    ($($kind:ident),+) => {
        #[derive(Clone)]
        pub(super) enum Smoother {
            Identity,
            Mama(Box<stream::Mama>),
            Hma(Box<stream::Hma>),
            T3(Box<stream::T3>),
            $($kind(stream::$kind)),+
        }

        impl Smoother {
            pub(super) fn new(kind: MaType, period: usize) -> Self {
                if period == 1 {
                    return Self::Identity;
                }
                match kind {
                    MaType::Identity => Self::Identity,
                    MaType::Mama => Self::Mama(Box::default()),
                    MaType::Hma => Self::Hma(Box::new(stream::Hma::new(period))),
                    MaType::T3 => Self::T3(Box::new(stream::T3::new(period, 0.7))),
                    MaType::Default => Self::Sma(stream::Sma::new(period)),
                    $(MaType::$kind => Self::$kind(smoothers!(@new $kind, period))),+
                }
            }

            pub(super) fn update(&mut self, value: Option<f64>) -> Option<f64> {
                match self {
                    Self::Identity => value,
                    Self::Mama(s) => s.commit(value).0,
                    Self::Hma(s) => s.commit(value),
                    Self::T3(s) => s.commit(value),
                    $(Self::$kind(s) => s.commit(value)),+
                }
            }
        }
    };
    (@new Alma, $p:expr) => { stream::Alma::new($p, 6., 0.85) };
    (@new Vidya, $p:expr) => {
        stream::Vidya::new($p, $p.saturating_mul(3).saturating_add(2) / 4)
    };
    (@new $kind:ident, $p:expr) => { stream::$kind::new($p) };
}
smoothers!(Sma, Ema, Wma, Dema, Tema, Trima, Kama, Zlema, Rma, Vidya, Alma, Ssf);

// Each extreme candidate enters and leaves its monotone queue at most once.
#[derive(Clone, Default)]
pub(super) struct RangeWindow {
    highs: History<(usize, f64)>,
    lows: History<(usize, f64)>,
    count: usize,
}

impl RangeWindow {
    pub(super) fn update(&mut self, high: f64, low: f64, period: usize) -> Option<(f64, f64)> {
        self.push(high, low, period, false)?;
        Some((self.highs[0].1, self.lows[0].1))
    }

    pub(super) fn range(
        &mut self,
        high: Option<f64>,
        low: Option<f64>,
        period: usize,
    ) -> Option<(f64, f64)> {
        let Some((high, low)) = high.zip(low) else {
            *self = Self::default();
            return None;
        };
        self.update(high, low, period)
    }

    pub(super) fn ages(&self) -> (usize, usize) {
        (
            self.count - 1 - self.highs[0].0,
            self.count - 1 - self.lows[0].0,
        )
    }

    pub(super) fn pivots(
        &mut self,
        high: f64,
        low: f64,
        left: usize,
        right: usize,
    ) -> Option<(bool, bool)> {
        // Preserve equal prices here: a strict pivot must be the only extreme.
        self.push(high, low, left + right + 1, true)?;
        let unique = |q: &History<(usize, f64)>| {
            q[0].0 == self.count - 1 - right && (q.len() == 1 || q[1].1 != q[0].1)
        };
        Some((unique(&self.highs), unique(&self.lows)))
    }

    fn push(&mut self, high: f64, low: f64, period: usize, keep_ties: bool) -> Option<()> {
        if period == 0 {
            return None;
        }
        let i = self.count;
        self.count += 1;
        let first = self.count.saturating_sub(period);
        let advance = |q: &mut History<(usize, f64)>, value: f64, max: bool| {
            if q.front().is_some_and(|&(row, _)| row < first) {
                q.pop_front();
            }
            let superseded = |&(_, v): &(usize, f64)| {
                (!keep_ties && v == value) || if max { v < value } else { v > value }
            };
            // Repeated previews of a new extreme can discard every candidate at once.
            if q.front().is_some_and(superseded) {
                q.clear();
            } else {
                while q.back().is_some_and(superseded) {
                    q.pop_back();
                }
            }
            q.push_back((i, value));
        };
        advance(&mut self.highs, high, true);
        advance(&mut self.lows, low, false);
        (self.count >= period).then_some(())
    }
}

#[derive(Clone)]
pub(super) enum MovingMean {
    Simple(Mean, usize),
    Selected(Smoother),
}
impl MovingMean {
    pub(super) fn new(period: usize, kind: MaType, simple: bool) -> Self {
        if simple {
            Self::Simple(Mean::default(), period)
        } else {
            Self::Selected(Smoother::new(kind, period))
        }
    }
    pub(super) fn update(&mut self, x: f64) -> Option<f64> {
        match self {
            Self::Simple(s, p) => s.update(x, *p),
            Self::Selected(s) => s.update(Some(x)),
        }
    }
}
#[derive(Clone, Default)]
pub(super) struct Mean {
    sum: f64,
    values: History<f64>,
}
impl Mean {
    pub(super) fn update(&mut self, x: f64, period: usize) -> Option<f64> {
        self.sum += x;
        self.values.push_back(x);
        if self.values.len() < period {
            return None;
        }
        let avg = self.sum / period as f64;
        let old = self.values.pop_front()?;
        self.sum = crate::utils::drop_term(self.sum, old, || self.values.iter().copied());
        Some(avg)
    }
}

// TA-Lib seeds Wilder averages with the first full period of differences
// and assigns neutral strength to a flat series.
#[derive(Clone)]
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

#[derive(Clone)]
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

    pub(super) fn with_decay(period: usize) -> Self {
        Self {
            beta: super::study::decay(period.clamp(1, 100_000)),
            ..Self::new(period)
        }
    }

    pub(super) fn update(&mut self, x: f64) -> Option<f64> {
        self.update_with_beta(x, self.beta)
    }
    pub(super) fn update_with_beta(&mut self, x: f64, beta: f64) -> Option<f64> {
        if self.count < self.period {
            self.value += x;
            self.count += 1;
            if self.count < self.period {
                return None;
            }
            self.value /= self.period as f64;
        } else {
            self.value = beta.mul_add(self.value, (1. - beta) * x);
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

#[cfg(test)]
mod stream_tests {
    use super::super::*;

    #[test]
    fn selectable_averages_preserve_alignment_after_a_gap() {
        let mut close: Vec<_> = (0..180).map(|i| Some(30. + (i * 17 % 23) as f64)).collect();
        close[78] = None;
        let high: Vec<_> = close.iter().map(|v| v.map(|x| x + 1.)).collect();
        let low: Vec<_> = close.iter().map(|v| v.map(|x| x - 2.)).collect();
        for code in 0..=16 {
            let kind = MaType::from_code(code).unwrap();
            let mut macd = stream::Macdext::new(7, kind, 3, MaType::Ema, 4, kind);
            let mut stochastic = stream::Kdj::new(5, 3, kind, 4, MaType::Ema);
            let roc = [3, 5, 7, 9];
            let periods = [2, 4, 5, 3];
            let mut curve = stream::Kstext::new(roc, periods, 4, kind, kind);
            for i in 0..close.len() {
                let prefix = &close[..=i];
                let (line, signal, hist) = macdext(prefix, 7, kind, 3, MaType::Ema, 4, kind);
                assert_eq!(
                    macd.commit(close[i]),
                    (line[i], signal[i], hist[i]),
                    "{kind:?} macdext at {i}"
                );
                let (k, d, j) = kdj(&high[..=i], &low[..=i], prefix, 5, 3, kind, 4, MaType::Ema);
                assert_eq!(
                    stochastic.commit(high[i], low[i], close[i]),
                    (k[i], d[i], j[i]),
                    "{kind:?} kdj at {i}"
                );
                let (kst, signal) = kstext(prefix, roc, periods, 4, kind, kind);
                assert_eq!(
                    curve.commit(close[i]),
                    (kst[i], signal[i]),
                    "{kind:?} kstext at {i}"
                );
            }
        }
    }
}
