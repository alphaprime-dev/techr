use super::MaType;
use crate::utils::{finite_window, WindowValue};
use std::ops::Range;

type Line = Vec<Option<f64>>;

/// Wilder's swing index relative to the daily limit move.
pub fn si(
    o: &[Option<f64>],
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    limit_move: f64,
) -> Line {
    swings::<false>(o, h, l, c, limit_move)
}

/// Return [`si`] values and their warm-up length, or `None` to use the nullable path.
pub fn si_dense(
    o: &[f64],
    h: &[f64],
    l: &[f64],
    c: &[f64],
    limit_move: f64,
) -> Option<(Vec<f64>, usize)> {
    dense_swings::<false>(o, h, l, c, limit_move)
}

/// Accumulate the swing index from zero at each continuous run of bars.
pub fn asi(
    o: &[Option<f64>],
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    limit_move: f64,
) -> Line {
    swings::<true>(o, h, l, c, limit_move)
}

/// Return [`asi`] values and their warm-up length, or `None` to use the nullable path.
pub fn asi_dense(
    o: &[f64],
    h: &[f64],
    l: &[f64],
    c: &[f64],
    limit_move: f64,
) -> Option<(Vec<f64>, usize)> {
    dense_swings::<true>(o, h, l, c, limit_move)
}

fn swings<const ACCUMULATE: bool>(
    o: &[Option<f64>],
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    limit: f64,
) -> Line {
    let len = o.len();
    if !(1e-8..=3e37).contains(&limit) || [h, l, c].iter().any(|x| x.len() != len) {
        return vec![None; len];
    }
    let mut previous = None;
    let mut sum = 0.;
    (0..len)
        .map(|i| {
            let (Some(open), Some(high), Some(low), Some(close)) = (o[i], h[i], l[i], c[i]) else {
                previous = None;
                return None;
            };
            if !(open.is_finite() & high.is_finite() & low.is_finite() & close.is_finite()) {
                previous = None;
                return None;
            }
            let current = close - open;
            let Some((prev, body)) = previous.replace((close, current)) else {
                sum = 0.;
                return ACCUMULATE.then_some(0.);
            };
            let swing = swing_index(high, low, close, prev, current, body, limit);
            sum += swing;
            Some(if ACCUMULATE { sum } else { swing })
        })
        .collect()
}

#[inline]
fn swing_index(
    high: f64,
    low: f64,
    close: f64,
    prev: f64,
    current: f64,
    body: f64,
    limit: f64,
) -> f64 {
    let up = (high - prev).abs();
    let down = (low - prev).abs();
    let k = up.max(down);
    let range = (up - 0.5 * down)
        .max(down - 0.5 * up)
        .max((high - low).abs())
        + 0.25 * body.abs();

    let n = close - prev + 0.5 * current + 0.25 * body;
    if range == 0. {
        0.
    } else {
        50. * (n / range) * (k / limit)
    }
}

fn dense_swings<const ACCUMULATE: bool>(
    o: &[f64],
    h: &[f64],
    l: &[f64],
    c: &[f64],
    limit: f64,
) -> Option<(Vec<f64>, usize)> {
    if !(1e-8..=3e37).contains(&limit) || !finite_window(&[o, h, l, c], 1) {
        return None;
    }
    // SI depends only on adjacent bars. ASI must still add each swing in time order.
    let mut values = crate::utils::map_window_chunks(c, 2, |offset, prices, rows| {
        for (j, row) in rows.iter_mut().enumerate() {
            let i = offset + j + 1;
            *row = swing_index(
                h[i],
                l[i],
                prices[j + 1],
                prices[j],
                prices[j + 1] - o[i],
                prices[j] - o[i - 1],
                limit,
            );
        }
    });
    if ACCUMULATE {
        let mut total = 0.;
        for value in &mut values {
            total += *value;
            *value = total;
        }
    }
    Some((values, usize::from(!ACCUMULATE)))
}

/// Choppiness measured against the full true-range box, including price gaps.
pub fn choptr(h: &[Option<f64>], l: &[Option<f64>], c: &[Option<f64>], period: usize) -> Line {
    choptr_impl(h, l, c, period)
}

/// Compute [`choptr`] without allocating nullable input columns.
pub fn choptr_dense(h: &[f64], l: &[f64], c: &[f64], period: usize) -> Line {
    choptr_impl(h, l, c, period)
}

fn choptr_impl<T: Copy + Into<Option<f64>>>(h: &[T], l: &[T], c: &[T], period: usize) -> Line {
    let mut result = vec![None; h.len()];
    if !(2..=100_000).contains(&period)
        || period >= h.len()
        || h.len() != l.len()
        || h.len() != c.len()
    {
        return result;
    }
    let divisor = (period as f64).log10();
    crate::utils::for_each_rolling_block(
        h.len() - 1,
        period,
        |i| {
            let prev = c[i].into()?;
            let high = h[i + 1].into()?;
            let low = l[i + 1].into()?;
            let top = high.max(prev);
            let bottom = low.min(prev);
            (prev.is_finite()
                && high.is_finite()
                && low.is_finite()
                && c[i + 1].into()?.is_finite())
            .then_some((top, bottom, top - bottom))
        },
        |(x, y, z), (a, b, d)| (x.max(a), y.min(b), z + d),
        |i, (hi, lo, tr)| {
            result[i + 1] = Some(if hi > lo && tr > 0. {
                100. * ((tr / (hi - lo)).log10() / divisor)
            } else {
                100.
            });
        },
    );
    result
}

/// Connors RSI combines price RSI, streak RSI and the rank of the latest return.
pub fn crsi(c: &[Option<f64>], period: usize, streak_period: usize, rank_period: usize) -> Line {
    let mut result = vec![None; c.len()];
    if !(2..=100_000).contains(&period)
        || !(2..=100_000).contains(&streak_period)
        || !(2..=10_000).contains(&rank_period)
        || rank_period >= c.len()
    {
        return result;
    }
    runs([c], |r| {
        if r.len() <= rank_period + 1 {
            return;
        }
        let closes = &c[r.clone()];
        let rank = super::percentrank(&super::rocp(closes, 1), rank_period);
        let mut price = Strength::new(period);
        let mut trend = Strength::new(streak_period);
        let mut streak: f64 = 0.;
        for i in 1..closes.len() {
            let diff = closes[i].unwrap() - closes[i - 1].unwrap();
            let next = if diff > 0. {
                streak.max(0.) + 1.
            } else if diff < 0. {
                streak.min(0.) - 1.
            } else {
                0.
            };
            let a = price.update(diff);
            let b = if i > 1 {
                trend.update(next - streak)
            } else {
                None
            };
            streak = next;
            if let (Some(x), Some(y), Some(z)) = (a, b, rank[i]) {
                result[r.start + i] = Some((x + y + z) / 3.);
            }
        }
    });
    result
}

/// Derivative oscillator, the twice-smoothed RSI minus its simple moving average.
pub fn dosc(c: &[Option<f64>], period: usize, first: usize, second: usize, signal: usize) -> Line {
    dosc_impl(c, period, first, second, signal)
}

impl super::FinitePrices<'_> {
    /// Derivative oscillator values and the combined RSI and smoothing warm-up.
    pub fn dosc(
        &self,
        period: usize,
        first: usize,
        second: usize,
        signal: usize,
    ) -> Option<(Vec<f64>, usize)> {
        if ![period, first, second, signal]
            .iter()
            .all(|v| (2..=100_000).contains(v))
        {
            return None;
        }
        let warmup = period
            .checked_add(first - 1)?
            .checked_add(second - 1)?
            .checked_add(signal - 1)?;
        (warmup < self.0.len()).then(|| (dosc_impl(self.0, period, first, second, signal), warmup))
    }
}

fn dosc_impl<T: WindowValue>(
    c: &[T],
    period: usize,
    first: usize,
    second: usize,
    signal: usize,
) -> Vec<T> {
    let mut result = vec![T::default(); c.len()];
    if ![period, first, second, signal]
        .iter()
        .all(|v| (2..=100_000).contains(v))
        || signal > c.len()
    {
        return result;
    }
    let mut ring = vec![0.; signal];
    runs([c], |r| {
        let mut price = Strength::new(period);
        let mut a = Average::new(first);
        let mut b = Average::new(second);
        let mut sum = 0.;

        let mut count = 0;
        let mut pos = 0;
        for i in r.skip(1) {
            let Some(value) = price
                .update(c[i].into().unwrap() - c[i - 1].into().unwrap())
                .and_then(|x| a.update(x))
                .and_then(|x| b.update(x))
            else {
                continue;
            };
            sum += value;
            ring[pos] = value;
            pos += 1;
            if pos == signal {
                pos = 0;
            }
            count += 1;
            if count >= signal {
                result[i] = T::from(value - sum / signal as f64);
                sum -= ring[pos];
            }
        }
    });
    result
}

// TA-Lib seeds Wilder averages with the first full period of differences
// and assigns neutral strength to a flat series.
struct Strength {
    period: usize,
    count: usize,
    gain: f64,
    loss: f64,
}
impl Strength {
    fn new(period: usize) -> Self {
        Self {
            period,
            count: 0,
            gain: 0.,
            loss: 0.,
        }
    }
    fn update(&mut self, d: f64) -> Option<f64> {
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

/// Fisher transform of the median price and its one-bar trigger.
pub fn fisher(h: &[Option<f64>], l: &[Option<f64>], period: usize) -> (Line, Line) {
    fisher_impl(h, l, period)
}

/// Return [`fisher`] values and their warm-up length, or `None` to use the nullable path.
pub fn fisher_dense(h: &[f64], l: &[f64], period: usize) -> Option<([Vec<f64>; 2], usize)> {
    if !(2..=100_000).contains(&period) {
        return None;
    }
    let warmup = period - 1;
    if !finite_window(&[h, l], warmup.checked_add(1)?) {
        return None;
    }
    let values = fisher_impl(h, l, period);
    Some(([values.0, values.1], warmup))
}

fn fisher_impl<T: WindowValue>(h: &[T], l: &[T], period: usize) -> (Vec<T>, Vec<T>) {
    let mut values = vec![T::default(); h.len()];
    let mut trigger = values.clone();
    if !(2..=100_000).contains(&period) || period > h.len() {
        return (values, trigger);
    }
    runs([h, l], |r| {
        let mut smoothed = 0.;
        let mut prev = 0.;
        crate::utils::for_each_rolling_block(
            r.len(),
            period,
            |i| {
                let j = r.start + i;
                let price = (h[j].into()? + l[j].into()?) * 0.5;
                Some((price, price))
            },
            |(a, b), (x, y)| (a.max(x), b.min(y)),
            |i, (hi, lo)| {
                let j = r.start + i;
                let x = (h[j].into().unwrap() + l[j].into().unwrap()) * 0.5;
                let ratio = if hi == lo { 0.5 } else { (x - lo) / (hi - lo) };
                smoothed = 0.67_f64.mul_add(smoothed, 0.66 * (ratio - 0.5));
                if smoothed.abs() > 0.99 {
                    smoothed = 0.999_f64.copysign(smoothed);
                }
                trigger[j] = T::from(prev);
                prev = 0.5 * ((1. + smoothed) / (1. - smoothed)).ln() + 0.5 * prev;
                values[j] = T::from(prev);
            },
        );
    });
    (values, trigger)
}

/// Confirm strict high and low pivots on the last bar of the right-hand window.
pub fn fractal(h: &[Option<f64>], l: &[Option<f64>], left: usize, right: usize) -> (Line, Line) {
    fractal_impl(h, l, left, right)
}

/// Return [`fractal`] values and their warm-up length, or `None` to use the nullable path.
pub fn fractal_dense(
    h: &[f64],
    l: &[f64],
    left: usize,
    right: usize,
) -> Option<([Vec<f64>; 2], usize)> {
    if !(1..=100_000).contains(&left) || !(1..=100_000).contains(&right) {
        return None;
    }
    let warmup = left.checked_add(right)?;
    if !finite_window(&[h, l], warmup.checked_add(1)?) {
        return None;
    }
    let values = fractal_impl(h, l, left, right);
    Some(([values.0, values.1], warmup))
}

fn fractal_impl<T: WindowValue>(h: &[T], l: &[T], left: usize, right: usize) -> (Vec<T>, Vec<T>) {
    let mut high = vec![T::default(); h.len()];
    let mut low = high.clone();
    let span = left.saturating_add(right);
    if !(1..=100_000).contains(&left) || !(1..=100_000).contains(&right) || span >= h.len() {
        return (high, low);
    }
    runs([h, l], |r| {
        if left == 2 && right == 2 {
            for i in r.skip(4) {
                let pivot = |x: &[T], high: bool| {
                    let center = x[i - 2].into().unwrap_or_default();
                    let test = |j: usize| {
                        let other = x[j].into().unwrap_or_default();
                        if high {
                            center > other
                        } else {
                            center < other
                        }
                    };
                    if test(i - 4) & test(i - 3) & test(i - 1) & test(i) {
                        100.
                    } else {
                        0.
                    }
                };
                high[i] = T::from(pivot(h, true));
                low[i] = T::from(pivot(l, false));
            }
            return;
        }
        for end in r.skip(span) {
            let pivot = end - right;
            let mut top = true;
            let mut bottom = true;
            for i in (end - span..pivot).chain(pivot + 1..=end) {
                top &= h[pivot].into() > h[i].into();
                bottom &= l[pivot].into() < l[i].into();
                if !(top | bottom) {
                    break;
                }
            }
            high[end] = T::from(if top { 100. } else { 0. });
            low[end] = T::from(if bottom { 100. } else { 0. });
        }
    });
    (high, low)
}

/// Stochastic K and D with a J line equal to three times K minus twice D.
#[allow(clippy::too_many_arguments)]
pub fn kdj(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    k: usize,
    k_type: MaType,
    d: usize,
    d_type: MaType,
) -> (Line, Line, Line) {
    kdj_impl(h, l, c, period, k, k_type, d, d_type)
}

/// Return [`kdj`] values and their warm-up length, or `None` to use the nullable path.
#[allow(clippy::too_many_arguments)]
pub fn kdj_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
    k: usize,
    k_type: MaType,
    d: usize,
    d_type: MaType,
) -> Option<([Vec<f64>; 3], usize)> {
    if !(1..=100_000).contains(&period)
        || k.min(d) == 0
        || k.max(d) > 10000
        || !matches!(k_type, MaType::Rma | MaType::Default)
        || !matches!(d_type, MaType::Rma | MaType::Default)
    {
        return None;
    }
    let warmup = (period - 1).checked_add(k - 1)?.checked_add(d - 1)?;
    if !finite_window(&[h, l, c], warmup.checked_add(1)?) {
        return None;
    }
    let values = kdj_impl(h, l, c, period, k, k_type, d, d_type);
    Some(([values.0, values.1, values.2], warmup))
}

#[allow(clippy::too_many_arguments)]
fn kdj_impl<T: WindowValue>(
    h: &[T],
    l: &[T],
    c: &[T],
    period: usize,
    k: usize,
    k_type: MaType,
    d: usize,
    d_type: MaType,
) -> (Vec<T>, Vec<T>, Vec<T>) {
    let mut out = (
        vec![T::default(); c.len()],
        vec![T::default(); c.len()],
        vec![T::default(); c.len()],
    );
    if !(1..=100_000).contains(&period) || k.min(d) == 0 || k.max(d) > 10000 {
        return out;
    }
    let select = |ma| {
        if ma == MaType::Default {
            MaType::Rma
        } else {
            ma
        }
    };
    runs([h, l, c], |r| {
        if r.len() < period {
            return;
        }
        let stochastic = |i: usize, hi: f64, lo: f64| {
            if hi == lo {
                0.
            } else {
                (c[i].into().unwrap() - lo) / (hi - lo) * 100.
            }
        };
        if select(k_type) == MaType::Rma && select(d_type) == MaType::Rma {
            let mut a = Average::wilder(k);
            let mut b = Average::wilder(d);
            extrema(h, l, r, period, |i, hi, lo| {
                if let Some(x) = a.update(stochastic(i, hi, lo)) {
                    if let Some(y) = b.update(x) {
                        out.0[i] = T::from(x);
                        out.1[i] = T::from(y);
                        out.2[i] = T::from(3. * x - 2. * y);
                    }
                }
            });
            return;
        }
        let mut raw = vec![None; r.len() + 1 - period];
        extrema(h, l, r.clone(), period, |i, hi, lo| {
            raw[i + 1 - period - r.start] = Some(stochastic(i, hi, lo));
        });
        let a = average(&raw, k, select(k_type));
        let Some(start) = a.iter().position(Option::is_some) else {
            return;
        };
        let b = average(&a[start..], d, select(d_type));
        for (j, (&x, y)) in a[start..].iter().zip(b).enumerate() {
            if let (Some(x), Some(y)) = (x, y) {
                let i = r.start + period - 1 + start + j;
                out.0[i] = T::from(x);
                out.1[i] = T::from(y);
                out.2[i] = T::from(3. * x - 2. * y);
            }
        }
    });
    out
}

/// MACD with independently selectable moving averages for both legs and signal.
pub fn macdext(
    c: &[Option<f64>],
    fast: usize,
    fast_type: MaType,
    slow: usize,
    slow_type: MaType,
    signal: usize,
    signal_type: MaType,
) -> (Line, Line, Line) {
    let mut out = blank(c.len());
    if fast.min(slow) < 2 || signal == 0 || fast.max(slow).max(signal) > 10000 {
        return out;
    }
    let (a, ma, b, mb) = if fast > slow {
        (slow, slow_type, fast, fast_type)
    } else {
        (fast, fast_type, slow, slow_type)
    };
    runs([c], |r| {
        let data = &c[r.clone()];
        if [ma, mb, signal_type]
            .iter()
            .all(|t| matches!(t, MaType::Sma | MaType::Default))
        {
            simple_macd(data, a, b, signal, &mut out, r.start);
            return;
        }
        let mut x = average(data, a, ma);
        let mut y = average(data, b, mb);
        let (Some(left), Some(right)) = (
            x.iter().position(Option::is_some),
            y.iter().position(Option::is_some),
        ) else {
            return;
        };
        let start = left.max(right);
        // Both averages must seed immediately before the first common output.
        if left < start {
            x = average(&data[start - left..], a, ma);
        }
        if right < start {
            y = average(&data[start - right..], b, mb);
        }
        let line = &mut x[left..];
        for (u, v) in line.iter_mut().zip(&y[right..]) {
            *u = u.zip(*v).map(|(u, v)| u - v);
        }
        let signals = average(line, signal, signal_type);
        for (i, (&u, v)) in line.iter().zip(signals).enumerate() {
            if let (Some(u), Some(v)) = (u, v) {
                write_macd(&mut out, r.start + start + i, u, v);
            }
        }
    });
    out
}

fn simple_macd(
    data: &[Option<f64>],
    fast: usize,
    slow: usize,
    signal: usize,
    out: &mut (Line, Line, Line),
    offset: usize,
) {
    let warmup = slow + signal - 2;
    if data.len() <= warmup {
        return;
    }
    let mut short = data[slow - fast..slow - 1].iter().flatten().sum::<f64>();
    let mut long = data[..slow - 1].iter().flatten().sum::<f64>();
    let mut total = 0.;
    for i in slow - 1..data.len() {
        let price = data[i].unwrap();
        short += price;
        long += price;
        let line = short / fast as f64 - long / slow as f64;
        short -= data[i + 1 - fast].unwrap();
        long -= data[i + 1 - slow].unwrap();
        total += line;
        let j = offset + i;
        out.0[j] = Some(line);
        if i >= warmup {
            let avg = total / signal as f64;
            out.1[j] = Some(avg);
            out.2[j] = Some(line - avg);
            total -= out.0[j + 1 - signal].unwrap();
        }
    }
    out.0[offset + slow - 1..offset + warmup].fill(None);
}

fn average(data: &[Option<f64>], period: usize, kind: MaType) -> Line {
    if period == 1 {
        data.to_vec()
    } else {
        kind.apply(data, period)
    }
}

/// MACD with fixed 12/26 smoothing constants of 0.15 and 0.075.
pub fn macdfix(c: &[Option<f64>], signal: usize) -> (Line, Line, Line) {
    macdfix_impl(c, signal)
}

impl super::FinitePrices<'_> {
    /// Fixed-period MACD values, signal, histogram and their common warm-up.
    pub fn macdfix(&self, signal: usize) -> Option<([Vec<f64>; 3], usize)> {
        let warmup = 24usize.checked_add(signal)?;
        if !(1..=100_000).contains(&signal) || warmup >= self.0.len() {
            return None;
        }
        let (a, b, c) = macdfix_impl(self.0, signal);
        Some(([a, b, c], warmup))
    }
}

fn macdfix_impl<T: WindowValue>(c: &[T], signal: usize) -> (Vec<T>, Vec<T>, Vec<T>) {
    let mut out = (
        vec![T::default(); c.len()],
        vec![T::default(); c.len()],
        vec![T::default(); c.len()],
    );
    if !(1..=100_000).contains(&signal) {
        return out;
    }
    runs([c], |r| {
        if r.len() < 26 {
            return;
        }
        let mut fast = seed(&c[r.start + 14..r.start + 26]);
        let mut slow = seed(&c[r.start..r.start + 26]);
        let mut avg = Average::new(signal);
        for (i, price) in c.iter().enumerate().take(r.end).skip(r.start + 25) {
            if i > r.start + 25 {
                let close = (*price).into().unwrap();
                fast = 0.85_f64.mul_add(fast, (1. - 0.85) * close);
                slow = 0.925_f64.mul_add(slow, (1. - 0.925) * close);
            }
            let value = fast - slow;
            if let Some(s) = avg.update(value) {
                write_macd(&mut out, i, value, s);
            }
        }
    });
    out
}

/// Volatility-normalized MACD, its signal and histogram.
pub fn macdv(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Line, Line, Line) {
    macdv_impl(h, l, c, fast, slow, signal)
}

/// Return [`macdv`] values and their warm-up length, or `None` to use the nullable path.
pub fn macdv_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    fast: usize,
    slow: usize,
    signal: usize,
) -> Option<([Vec<f64>; 3], usize)> {
    if fast.min(slow) < 2 || fast.max(slow) > 100_000 || !(1..=100_000).contains(&signal) {
        return None;
    }
    let warmup = fast.max(slow).checked_add(signal - 1)?;
    if !finite_window(&[h, l, c], warmup.checked_add(1)?) {
        return None;
    }
    let values = macdv_impl(h, l, c, fast, slow, signal);
    Some(([values.0, values.1, values.2], warmup))
}

fn macdv_impl<T: WindowValue>(
    h: &[T],
    l: &[T],
    c: &[T],
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Vec<T>, Vec<T>, Vec<T>) {
    let mut out = (
        vec![T::default(); c.len()],
        vec![T::default(); c.len()],
        vec![T::default(); c.len()],
    );
    let (fast, slow) = (fast.min(slow), fast.max(slow));
    if fast < 2 || slow > 100_000 || !(1..=100_000).contains(&signal) || slow >= c.len() {
        return out;
    }
    let beta = |p: usize| (p as f64 - 1.) / (p as f64 + 1.);
    let (a, b, w) = (beta(fast), beta(slow), 1. - 1. / slow as f64);
    runs([h, l, c], |r| {
        if r.len() <= slow {
            return;
        }
        let start = r.start + slow;
        let mut x = seed(&c[start + 1 - fast..=start]);
        let mut y = seed(&c[r.start + 1..=start]);
        let tr = |i: usize| {
            let hi = h[i].into().unwrap();
            let lo = l[i].into().unwrap();
            let prev = c[i - 1].into().unwrap();
            (hi - lo).max((hi - prev).abs()).max((lo - prev).abs())
        };
        let mut atr = (r.start + 1..=start).map(tr).sum::<f64>() / slow as f64;
        let mut avg = Average::new(signal);
        for (i, price) in c.iter().enumerate().take(r.end).skip(start) {
            if i > start {
                let close = (*price).into().unwrap();
                x = a.mul_add(x, (1. - a) * close);
                y = b.mul_add(y, (1. - b) * close);
                atr = w.mul_add(atr, (1. - w) * tr(i));
            }
            let eps = 1e-14 * x.abs().max(y.abs()) * (slow + 1) as f64;
            let value = if (x - y).abs() > eps && atr > eps && atr >= f64::MIN_POSITIVE {
                (x - y) / atr * 100.
            } else {
                0.
            };
            if let Some(s) = avg.update(value) {
                write_macd(&mut out, i, value, s);
            }
        }
    });
    out
}

fn seed<T: Copy + Into<Option<f64>>>(prices: &[T]) -> f64 {
    prices.iter().copied().filter_map(Into::into).sum::<f64>() / prices.len() as f64
}
fn blank(n: usize) -> (Line, Line, Line) {
    (vec![None; n], vec![None; n], vec![None; n])
}
fn write_macd<T: From<f64>>(out: &mut (Vec<T>, Vec<T>, Vec<T>), i: usize, line: f64, signal: f64) {
    out.0[i] = T::from(line);
    out.1[i] = T::from(signal);
    out.2[i] = T::from(line - signal);
}

/// Premier stochastic oscillator with double EMA smoothing.
pub fn pso(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    ema_period: usize,
) -> Line {
    pso_impl(h, l, c, period, ema_period)
}

/// Return [`pso`] values and their warm-up length, or `None` to use the nullable path.
pub fn pso_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
    ema_period: usize,
) -> Option<(Vec<f64>, usize)> {
    if !(1..=100_000).contains(&period) || !(1..=100_000).contains(&ema_period) {
        return None;
    }
    let warmup = (period - 1).checked_add((ema_period - 1).checked_mul(2)?)?;
    if !finite_window(&[h, l, c], warmup.checked_add(1)?) {
        return None;
    }
    Some((pso_impl(h, l, c, period, ema_period), warmup))
}

fn pso_impl<T: WindowValue>(h: &[T], l: &[T], c: &[T], period: usize, ema_period: usize) -> Vec<T> {
    let mut out = vec![T::default(); h.len()];
    if !(1..=100_000).contains(&period) || !(1..=100_000).contains(&ema_period) {
        return out;
    }
    runs([h, l, c], |r| {
        let mut a = Average::new(ema_period);
        let mut b = Average::new(ema_period);
        extrema(h, l, r, period, |i, hi, lo| {
            let k = if hi == lo {
                50.
            } else {
                (c[i].into().unwrap() - lo) / (hi - lo) * 100.
            };
            if let Some(value) = a.update(0.1 * (k - 50.)).and_then(|x| b.update(x)) {
                out[i] = T::from((0.5 * value).tanh());
            }
        });
    });
    out
}

/// Stochastic momentum index and its exponential signal line.
pub fn smi(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Line, Line) {
    smi_impl(h, l, c, period, fast, slow, signal)
}

/// Return [`smi`] values and their warm-up length, or `None` to use the nullable path.
pub fn smi_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
    fast: usize,
    slow: usize,
    signal: usize,
) -> Option<([Vec<f64>; 2], usize)> {
    if ![period, fast, slow, signal]
        .iter()
        .all(|v| (2..=100_000).contains(v))
    {
        return None;
    }
    let warmup = (period - 1)
        .checked_add(fast - 1)?
        .checked_add(slow - 1)?
        .checked_add(signal - 1)?;
    if !finite_window(&[h, l, c], warmup.checked_add(1)?) {
        return None;
    }
    let values = smi_impl(h, l, c, period, fast, slow, signal);
    Some(([values.0, values.1], warmup))
}

fn smi_impl<T: WindowValue>(
    h: &[T],
    l: &[T],
    c: &[T],
    period: usize,
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Vec<T>, Vec<T>) {
    let mut line = vec![T::default(); h.len()];
    let mut signals = vec![T::default(); h.len()];
    if ![period, fast, slow, signal]
        .iter()
        .all(|v| (2..=100_000).contains(v))
    {
        return (line, signals);
    }
    runs([h, l, c], |r| {
        let mut a = Average::new(slow);
        let mut b = Average::new(slow);
        let mut d = Average::new(fast);
        let mut e = Average::new(fast);
        let mut s = Average::new(signal);
        extrema(h, l, r, period, |i, hi, lo| {
            let num = a
                .update(c[i].into().unwrap() - 0.5 * (hi + lo))
                .and_then(|x| d.update(x));
            let den = b.update(hi - lo).and_then(|x| e.update(x));
            if let (Some(x), Some(y)) = (num, den) {
                // A long flat run can leave only subnormal EMA rounding noise.
                let half_range = 0.5 * y;
                let value = if half_range >= f64::MIN_POSITIVE {
                    100. * x / half_range
                } else {
                    0.
                };
                if let Some(v) = s.update(value) {
                    line[i] = T::from(value);
                    signals[i] = T::from(v);
                }
            }
        });
    });
    (line, signals)
}

fn extrema<T: Copy + Into<Option<f64>>>(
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

/// Positive and negative vortex movement relative to total true range.
pub fn vortex(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
) -> (Line, Line) {
    vortex_impl(h, l, c, period)
}

/// Return [`vortex`] values and their warm-up length, or `None` to use the nullable path.
pub fn vortex_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
) -> Option<([Vec<f64>; 2], usize)> {
    if !(1..=100_000).contains(&period) {
        return None;
    }
    let warmup = period;
    if !finite_window(&[h, l, c], warmup.checked_add(1)?) {
        return None;
    }
    let values = vortex_impl(h, l, c, period);
    Some(([values.0, values.1], warmup))
}

fn vortex_impl<T: WindowValue>(h: &[T], l: &[T], c: &[T], period: usize) -> (Vec<T>, Vec<T>) {
    let mut plus = vec![T::default(); h.len()];
    let mut minus = plus.clone();
    if !(1..=100_000).contains(&period) || period >= h.len() {
        return (plus, minus);
    }
    if h.len() != l.len() || h.len() != c.len() {
        return (plus, minus);
    }
    let mut ring = vec![(0., 0., 0.); period];
    let mut prev = None;
    let (mut tr, mut pos, mut neg) = (0., 0., 0.);
    let (mut count, mut index, mut zeros) = (0, 0, 0);
    for i in 0..h.len() {
        let (Some(hi), Some(lo), Some(close)) = (h[i].finite(), l[i].finite(), c[i].finite())
        else {
            prev = None;
            continue;
        };

        let Some((ph, pl, pc)) = prev.replace((hi, lo, close)) else {
            (tr, pos, neg) = (0., 0., 0.);
            (count, index, zeros) = (0, 0, 0);
            continue;
        };
        let t = (hi - lo).max((hi - pc).abs()).max((lo - pc).abs());
        let p = (hi - pl).abs();
        let n = (lo - ph).abs();
        tr += t;
        pos += p;
        neg += n;
        zeros = if t == 0. { zeros + 1 } else { 0 };
        ring[index] = (t, p, n);
        index += 1;
        if index == period {
            index = 0;
        }
        count += 1;
        if count >= period {
            if zeros >= period {
                tr = 0.;
            }
            plus[i] = T::from(if tr == 0. { 0. } else { pos / tr });
            minus[i] = T::from(if tr == 0. { 0. } else { neg / tr });
            let (t, p, n) = ring[index];
            tr -= t;
            pos -= p;
            neg -= n;
        }
    }
    (plus, minus)
}

struct Average {
    period: usize,
    count: usize,
    beta: f64,
    value: f64,
}
impl Average {
    fn new(period: usize) -> Self {
        Self {
            period,
            count: 0,
            beta: (period as f64 - 1.) / (period as f64 + 1.),
            value: 0.,
        }
    }
    fn wilder(period: usize) -> Self {
        Self {
            beta: 1. - 1. / period as f64,
            ..Self::new(period)
        }
    }

    fn update(&mut self, x: f64) -> Option<f64> {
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

fn runs<T: WindowValue, const N: usize>(data: [&[T]; N], mut run: impl FnMut(Range<usize>)) {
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
mod tests {
    use super::*;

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

    #[test]
    fn swing_chunks_keep_the_previous_bar_and_accumulate_in_order() {
        let prices: Vec<_> = (0..40_001)
            .map(|i| 2.0 + ((i * 173) % 419) as f64 / 7.0)
            .collect();
        let shifted: Vec<_> = prices.iter().map(|v| v + 0.25).collect();
        let a: Line = prices.iter().copied().map(Some).collect();
        let b: Line = shifted.iter().copied().map(Some).collect();
        let (swing, warmup) = si_dense(&prices, &shifted, &prices, &shifted, 3.).unwrap();
        let (total, first) = asi_dense(&prices, &shifted, &prices, &shifted, 3.).unwrap();
        assert_eq!((warmup, first), (1, 0));
        let expected = si(&a, &b, &a, &b, 3.);
        let cumulative = asi(&a, &b, &a, &b, 3.);
        for i in 1..prices.len() {
            assert_eq!(Some(swing[i]), expected[i]);
            assert_eq!(Some(total[i]), cumulative[i]);
        }
    }

    #[test]
    fn smi_discards_subnormal_ranges_after_a_long_flat_run() {
        let mut prices = vec![Some(110.); 12_000];
        prices[..100].fill(Some(100.));
        let (line, signal) = smi(&prices, &prices, &prices, 13, 2, 25, 9);
        assert!((line[110].unwrap() - 100.).abs() < 1e-12);
        assert_eq!(line[11_999], Some(0.));
        assert!(signal[11_999].unwrap().abs() < 1e-12);
    }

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

    flat_after_gap!(si_is_zero_after_two_flat_bars, 1, 0., |x| si(
        &x, &x, &x, &x, 3.
    ));
    flat_after_gap!(choptr_reports_a_flat_box_as_maximum_chop, 3, 100., |x| {
        choptr(&x, &x, &x, 3)
    });
    flat_after_gap!(crsi_counts_flat_returns_as_zero_rank, 4, 100. / 3., |x| {
        crsi(&x, 2, 2, 3)
    });
    flat_after_gap!(dosc_restarts_both_averages_and_signal, 5, 0., |x| dosc(
        &x, 2, 2, 2, 2
    ));
    flat_after_gap!(fisher_restarts_with_zero_trigger, 2, 0., |x| fisher(
        &x, &x, 3
    )
    .1);
    flat_after_gap!(kdj_keeps_zero_j_on_flat_prices, 4, 0., |x| kdj(
        &x,
        &x,
        &x,
        3,
        2,
        MaType::Rma,
        2,
        MaType::Rma
    )
    .2);
    flat_after_gap!(macdext_waits_for_the_selected_signal, 4, 0., |x| macdext(
        &x,
        2,
        MaType::Sma,
        4,
        MaType::Ema,
        2,
        MaType::Sma
    )
    .0);
    flat_after_gap!(macdfix_seeds_both_legs_before_the_signal, 27, 0., |x| {
        macdfix(&x, 3).1
    });
    flat_after_gap!(macdv_has_zero_histogram_on_zero_volatility, 5, 0., |x| {
        macdv(&x, &x, &x, 2, 4, 2).2
    });
    flat_after_gap!(pso_is_neutral_for_flat_ranges, 4, 0., |x| pso(
        &x, &x, &x, 3, 2
    ));
    flat_after_gap!(smi_is_zero_after_a_flat_window_and_signal, 5, 0., |x| smi(
        &x, &x, &x, 3, 2, 2, 2
    )
    .0);
    flat_after_gap!(vortex_returns_zero_for_zero_true_range, 2, 0., |x| vortex(
        &x, &x, &x, 2
    )
    .0);

    #[test]
    fn asi_starts_at_zero_and_discards_the_pre_gap_total() {
        let prices = [Some(1.), Some(3.), None, Some(2.)];
        assert_eq!(
            asi(&prices, &prices, &prices, &prices, 2.),
            [Some(0.), Some(100.), None, Some(0.)]
        );
    }

    #[test]
    fn fractal_confirms_strict_extrema_only_after_the_right_bar() {
        let h = [1., 3., 1., 1., 1.].map(Some);
        let l = [1., 0., 1., 1., 1.].map(Some);
        let expected = [None, None, Some(100.), Some(0.), Some(0.)];
        let (upper, lower) = fractal(&h, &l, 1, 1);
        assert_eq!(upper, expected);
        assert_eq!(lower, expected);
    }
}
