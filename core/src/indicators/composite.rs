use super::{adaptive::studies, FinitePrices, MaType};
use crate::utils::for_each_rolling_block;
type Line = Vec<Option<f64>>;

/// Know Sure Thing and its simple moving average signal.
pub fn kst(
    data: &[Option<f64>],
    roc: [usize; 4],
    periods: [usize; 4],
    signal: usize,
) -> (Line, Line) {
    let [line, sig] = studies([data], |_, [data]| data.kst(roc, periods, signal));
    (line, sig)
}

/// Know Sure Thing with independent rate-of-change and signal smoothers.
pub fn kstext(
    data: &[Option<f64>],
    roc: [usize; 4],
    periods: [usize; 4],
    signal: usize,
    roc_ma: MaType,
    signal_ma: MaType,
) -> (Line, Line) {
    let [line, sig] = studies([data], |_, [data]| {
        data.kstext(roc, periods, signal, roc_ma, signal_ma)
    });
    (line, sig)
}
impl FinitePrices<'_> {
    /// Return [`kst`] values and the number of leading rows to mask.
    pub fn kst(
        &self,
        roc: [usize; 4],
        periods: [usize; 4],
        signal: usize,
    ) -> Option<([Vec<f64>; 2], usize)> {
        self.kst_impl(roc, periods, signal, MaType::Sma, MaType::Sma)
    }

    /// Return the dense outputs and common warm-up length for [`kstext`].
    /// NaN represents unavailable values after intermediate overflow.
    pub fn kstext(
        &self,
        roc: [usize; 4],
        periods: [usize; 4],
        signal: usize,
        roc_ma: MaType,
        signal_ma: MaType,
    ) -> Option<([Vec<f64>; 2], usize)> {
        // TA-Lib caps selectable MA periods more tightly than KST's fixed SMA.
        if periods.into_iter().chain([signal]).any(|n| n > 10_000) {
            return None;
        }
        self.kst_impl(roc, periods, signal, roc_ma, signal_ma)
    }

    fn kst_impl(
        &self,
        roc: [usize; 4],
        periods: [usize; 4],
        signal: usize,
        roc_ma: MaType,
        signal_ma: MaType,
    ) -> Option<([Vec<f64>; 2], usize)> {
        let data = self.0;
        if !roc
            .into_iter()
            .chain(periods)
            .chain([signal])
            .all(|p| (1..=100_000).contains(&p))
        {
            return None;
        }
        let back = periods.map(|n| warmup(n, roc_ma));
        let first = roc.iter().zip(back).map(|(r, b)| r + b).max().unwrap();
        let delay = warmup(signal, signal_ma);
        let len_rows = data.len();
        if len_rows < first + delay + 1 {
            return None;
        }
        let mut line = vec![0.; len_rows];
        let mut sig = vec![0.; len_rows];
        let x = data;
        let sums = &mut line[first..];
        let component = |j: usize, values: &mut [f64]| {
            let begin = first - back[j];
            let weight = (j + 1) as f64;
            let rates = x[begin..]
                .iter()
                .zip(&x[begin - roc[j]..])
                .map(|(&v, &old)| if old == 0. { 0. } else { (v / old - 1.) * 100. });
            if matches!(roc_ma, MaType::Sma | MaType::Default) {
                let rates: Vec<_> = rates.collect();
                let mut sum = rates[..back[j]].iter().sum::<f64>();
                for (value, (&new, &old)) in
                    values.iter_mut().zip(rates[back[j]..].iter().zip(&rates))
                {
                    sum += new;
                    *value += weight * (sum / periods[j] as f64);
                    sum -= old;
                }
            } else {
                let raw: Line = rates.map(Some).collect();
                let smoothed = smooth(&raw, periods[j], roc_ma);
                for (out, v) in values.iter_mut().zip(&smoothed[back[j]..]) {
                    *out += weight * v.unwrap_or(f64::NAN);
                }
            }
        };
        #[cfg(feature = "parallel")]
        if crate::utils::parallel_chunk_size(sums.len(), 1).is_some() {
            use rayon::prelude::*;
            // Reuse both output buffers, then combine the four ROC lines in fixed order.
            let second = &mut sig[first..];
            let mut third = vec![0.; sums.len()];
            let mut fourth = vec![0.; sums.len()];
            [&mut *sums, &mut *second, &mut third[..], &mut fourth[..]]
                .into_par_iter()
                .enumerate()
                .for_each(|(j, rows)| component(j, rows));
            for i in 0..sums.len() {
                sums[i] = sums[i] + second[i] + third[i] + fourth[i];
            }
        } else {
            for j in 0..4 {
                component(j, sums);
            }
        }
        #[cfg(not(feature = "parallel"))]
        for j in 0..4 {
            component(j, sums);
        }
        if matches!(signal_ma, MaType::Sma | MaType::Default) {
            let mut total = sums[..delay].iter().sum::<f64>();
            for i in delay..sums.len() {
                total += sums[i];
                sig[first + i] = total / signal as f64;
                total -= sums[i - delay];
            }
            return Some(([line, sig], first + delay));
        }
        let src: Line = sums.iter().copied().map(Some).collect();
        let averaged = smooth(&src, signal, signal_ma);
        let rows = first + delay..len_rows;

        for (v, s) in sig[rows].iter_mut().zip(&averaged[delay..]) {
            *v = s.unwrap_or(f64::NAN);
        }
        Some(([line, sig], first + delay))
    }
}

fn smooth(x: &[Option<f64>], period: usize, ma: MaType) -> Line {
    if period == 1 {
        x.to_vec()
    } else {
        ma.apply(x, period)
    }
}
fn warmup(n: usize, ma: MaType) -> usize {
    if n == 1 {
        return 0;
    }
    match ma {
        MaType::Dema => 2 * (n - 1),
        MaType::Tema => 3 * (n - 1),
        MaType::T3 => 6 * (n - 1),
        MaType::Kama => n,
        MaType::Mama => 32,
        MaType::Hma => n + n.isqrt() - 2,
        MaType::Identity => 0,
        MaType::Zlema => n - 1 + (n - 1) / 2,
        MaType::Vidya => (3 * n + 2) / 4,
        MaType::Ssf => (n - 1).max(3),
        _ => n - 1,
    }
}

/// Schaff Trend Cycle with two smoothed stochastic stages.
pub fn stc(data: &[Option<f64>], fast_period: usize, slow_period: usize, cycle: usize) -> Line {
    let [out] = studies([data], |_, [data]| {
        data.stc(fast_period, slow_period, cycle)
    });
    out
}
impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`stc`].
    pub fn stc(
        &self,
        fast_period: usize,
        slow_period: usize,
        cycle: usize,
    ) -> Option<([Vec<f64>; 1], usize)> {
        let data = self.0;
        if ![fast_period, slow_period, cycle]
            .iter()
            .all(|n| (2..=100000).contains(n))
        {
            return None;
        }
        let (fast, slow) = (fast_period.min(slow_period), fast_period.max(slow_period));
        let lookback = slow - 1 + 2 * (cycle - 1);
        let len_rows = data.len();
        if len_rows < lookback + 1 {
            return None;
        }
        let mut out = vec![0.; len_rows];
        let x = data;
        let mut a = x[slow - fast..slow].iter().sum::<f64>() / fast as f64;
        let mut b = x[..slow].iter().sum::<f64>() / slow as f64;
        let mut line = Vec::with_capacity(len_rows - slow + 1);
        line.push(a - b);
        let f = decay(fast);
        let s = decay(slow);
        for &v in &x[slow..] {
            a = f.mul_add(a, (1. - f) * v);
            b = s.mul_add(b, (1. - s) * v);
            line.push(a - b);
        }
        let first = stochastic(&line, cycle);
        let second = stochastic(&first, cycle);
        for (i, v) in second.into_iter().enumerate() {
            out[lookback + i] = v;
        }
        Some(([out], lookback))
    }
}

fn decay(n: usize) -> f64 {
    let b = (n - 1) as f64 / (n + 1) as f64;
    if b < 0.5 {
        1. - (1. - b)
    } else {
        b
    }
}
fn stochastic(data: &[f64], cycle: usize) -> Vec<f64> {
    let mut out = Vec::with_capacity(data.len() + 1 - cycle);
    let (mut fraction, mut smooth) = (0., 0.);
    for_each_rolling_block(
        data.len(),
        cycle,
        |i| Some((data[i], data[i])),
        |(a, b), (c, d)| (a.min(c), b.max(d)),
        |i, (low, high)| {
            if high > low {
                fraction = (data[i] - low) / (high - low) * 100.;
            }
            smooth = if out.is_empty() {
                fraction
            } else {
                0.5_f64.mul_add(fraction - smooth, smooth)
            };
            out.push(smooth);
        },
    );
    out
}

/// WaveTrend oscillator and its simple moving average.
pub fn wavetrend(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    channel: usize,
    average: usize,
    signal: usize,
) -> (Line, Line) {
    let [a, b] = studies([high, low, close], |_, [high, low, close]| {
        high.wavetrend(&low, &close, channel, average, signal)
    });
    (a, b)
}
impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`wavetrend`].
    pub fn wavetrend(
        &self,
        low: &Self,
        close: &Self,
        channel: usize,
        average: usize,
        signal: usize,
    ) -> Option<([Vec<f64>; 2], usize)> {
        let high = self.0;
        let low = low.0;
        if low.len() != high.len() {
            return None;
        }
        let close = close.0;
        if close.len() != high.len() {
            return None;
        }
        if channel < 2
            || ![channel, average, signal]
                .iter()
                .all(|p| (1..=100000).contains(p))
        {
            return None;
        }
        let f = decay(channel);
        let s = decay(average);
        let first = 2 * (channel - 1) + average - 1;
        let len_rows = high.len();
        if len_rows < first + signal {
            return None;
        }
        let mut a = vec![0.; len_rows];
        let mut b = vec![0.; len_rows];
        let (mut esa, mut dev, mut wave, mut sum, mut prev) = (0., 0., 0., 0., 0.);
        let mut buffer = vec![0.; signal];
        for i in 0..len_rows {
            let (h, l, c) = (high[i], low[i], close[i]);
            let price = (h + l + c) / 3.;
            let last = esa;
            if i < channel - 1 {
                esa += price;
                prev = price;
                continue;
            }
            esa = if i == channel - 1 {
                (esa + price) / channel as f64
            } else {
                f.mul_add(esa, (1. - f) * price)
            };
            let z = if i >= channel && price == prev && last == esa {
                0.
            } else {
                price - esa
            };
            prev = price;
            if i < 2 * (channel - 1) {
                dev += z.abs();
                continue;
            }
            dev = if i == 2 * (channel - 1) {
                (dev + z.abs()) / channel as f64
            } else {
                f.mul_add(dev, (1. - f) * z.abs())
            };
            let ci = if dev * 0.015 > 0. {
                z / (0.015 * dev)
            } else {
                0.
            };
            if i < first {
                wave += ci;
                continue;
            }
            wave = if i == first {
                (wave + ci) / average as f64
            } else {
                s.mul_add(wave, (1. - s) * ci)
            };
            sum += wave;
            buffer[i % signal] = wave;
            if i + 1 >= first + signal {
                a[i] = wave;
                b[i] = sum / signal as f64;
                sum -= buffer[(i + 1) % signal];
            }
        }
        Some(([a, b], first + signal - 1))
    }
}

/// Squeeze momentum and compression level using wide, normal and narrow channel factors.
pub fn sqzmom(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    bb: usize,
    dev: f64,
    kc: usize,
    factors: [f64; 3],
) -> (Line, Line) {
    let [a, b] = studies([high, low, close], |_, [high, low, close]| {
        high.sqzmom(&low, &close, bb, dev, kc, factors)
    });
    (a, b)
}
impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`sqzmom`].
    /// NaN represents unavailable momentum after intermediate overflow.
    pub fn sqzmom(
        &self,
        low: &Self,
        close: &Self,
        bb: usize,
        dev: f64,
        kc: usize,
        factors: [f64; 3],
    ) -> Option<([Vec<f64>; 2], usize)> {
        let high = self.0;
        let low = low.0;
        if low.len() != high.len() {
            return None;
        }
        let close = close.0;
        if close.len() != high.len() {
            return None;
        }
        if factors[1] > factors[0]
            || factors[2] > factors[1]
            || ![bb, kc].iter().all(|p| (2..=100000).contains(p))
            || !factors
                .into_iter()
                .chain([dev])
                .all(|v| (0.0..=3e37).contains(&v))
        {
            return None;
        }
        let first = (bb - 1).max(2 * (kc - 1));
        let len_rows = high.len();
        if len_rows < first + 1 {
            return None;
        }
        let mut a = vec![0.; len_rows];
        let mut b = vec![0.; len_rows];
        let stage = first + 1 - kc;
        let mut diff = Vec::with_capacity(len_rows - stage);
        let mut mean = (stage + 1 - kc..stage).map(|i| close[i]).sum::<f64>();
        let mut tr = 0.;
        let mut sum = 0.;
        let mut squares = 0.;
        let range = |i: usize| high[i].max(close[i - 1]) - low[i].min(close[i - 1]);
        for &v in &close[first + 1 - bb..first] {
            sum += v;
            squares += v * v;
        }
        for_each_rolling_block(
            len_rows,
            kc,
            |i| Some((high[i], low[i])),
            |(h, l), (u, d)| (h.max(u), l.min(d)),
            |i, (h, l)| {
                if i < stage {
                    return;
                }
                let c = close[i];
                mean += c;
                tr += range(i);
                let center = mean / kc as f64;
                diff.push(c - ((h + l) / 2. + center) / 2.);
                mean -= close[i + 1 - kc];
                if i < first {
                    return;
                }
                sum += c;
                squares += c * c;
                let mid = sum / bb as f64;
                let var = squares / bb as f64 - mid * mid;
                let width = if var >= 1e-14 { var.sqrt() * dev } else { 0. };
                let band = tr / kc as f64;
                let inside =
                    |k: f64| mid - width > center - k * band && mid + width < center + k * band;
                b[i] = if inside(factors[2]) {
                    3.
                } else if inside(factors[1]) {
                    2.
                } else if inside(factors[0]) {
                    1.
                } else if mid - width < center - factors[0] * band
                    && mid + width > center + factors[0] * band
                {
                    -1.
                } else {
                    0.
                };
                let old = close[i + 1 - bb];
                sum -= old;
                squares -= old * old;
                tr -= range(i + 1 - kc);
            },
        );
        // A non-finite intermediate invalidates only its regression windows.
        // The squeeze level is independent and remains available.
        if diff.iter().fold(true, |ok, x| ok & x.is_finite()) {
            super::Regression::Value.compute(&diff, kc, &mut a[first..]);
        } else {
            let values: Line = diff.into_iter().map(Some).collect();
            for (dst, v) in a[stage..].iter_mut().zip(super::linearreg(&values, kc)) {
                *dst = v.unwrap_or(f64::NAN);
            }
        }
        Some(([a, b], first))
    }
}
