use super::MaType;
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

fn swings<const ACCUMULATE: bool>(
    o: &[Option<f64>],
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    limit: f64,
) -> Line {
    let mut result = vec![None; o.len()];
    if !limit.is_finite() || limit < 1e-8 {
        return result;
    }
    runs([o, h, l, c], |r| {
        let mut prev = c[r.start].unwrap();
        let mut body = prev - o[r.start].unwrap();
        let mut sum = 0.;
        if ACCUMULATE {
            result[r.start] = Some(0.);
        }
        for i in r.skip(1) {
            let close = c[i].unwrap();
            let high = h[i].unwrap();
            let low = l[i].unwrap();
            let up = (high - prev).abs();
            let down = (low - prev).abs();
            let k = up.max(down);
            let range = (up - 0.5 * down)
                .max(down - 0.5 * up)
                .max((high - low).abs())
                + 0.25 * body.abs();
            let current = close - o[i].unwrap();
            let n = close - prev + 0.5 * current + 0.25 * body;
            let swing = if range == 0. {
                0.
            } else {
                50. * (n / range) * (k / limit)
            };
            sum += swing;
            result[i] = Some(if ACCUMULATE { sum } else { swing });
            prev = close;
            body = current;
        }
    });
    result
}

/// Choppiness measured against the full true-range box, including price gaps.
pub fn choptr(h: &[Option<f64>], l: &[Option<f64>], c: &[Option<f64>], period: usize) -> Line {
    let mut result = vec![None; h.len()];
    if period < 2 || period >= h.len() || h.len() != l.len() || h.len() != c.len() {
        return result;
    }
    let divisor = (period as f64).log10();
    crate::utils::for_each_rolling_block(
        h.len() - 1,
        period,
        |i| {
            let prev = c[i]?;
            let high = h[i + 1]?;
            let low = l[i + 1]?;
            let top = high.max(prev);
            let bottom = low.min(prev);
            (prev.is_finite() && high.is_finite() && low.is_finite() && c[i + 1]?.is_finite())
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
    if period.min(streak_period).min(rank_period) < 2 || rank_period >= c.len() {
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
    let mut result = vec![None; c.len()];
    if period.min(first).min(second).min(signal) < 2 || signal > c.len() {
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
                .update(c[i].unwrap() - c[i - 1].unwrap())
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
                result[i] = Some(value - sum / signal as f64);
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
    let mut values = vec![None; h.len()];
    let mut trigger = values.clone();
    if period < 2 || period > h.len() {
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
                let price = (h[j]? + l[j]?) * 0.5;
                Some((price, price))
            },
            |(a, b), (x, y)| (a.max(x), b.min(y)),
            |i, (hi, lo)| {
                let j = r.start + i;
                let x = (h[j].unwrap() + l[j].unwrap()) * 0.5;
                let ratio = if hi == lo { 0.5 } else { (x - lo) / (hi - lo) };
                smoothed = 0.67_f64.mul_add(smoothed, 0.66 * (ratio - 0.5));
                if smoothed.abs() > 0.99 {
                    smoothed = 0.999_f64.copysign(smoothed);
                }
                trigger[j] = Some(prev);
                prev = 0.5 * ((1. + smoothed) / (1. - smoothed)).ln() + 0.5 * prev;
                values[j] = Some(prev);
            },
        );
    });
    (values, trigger)
}

/// Confirm strict high and low pivots on the last bar of the right-hand window.
pub fn fractal(h: &[Option<f64>], l: &[Option<f64>], left: usize, right: usize) -> (Line, Line) {
    let mut high = vec![None; h.len()];
    let mut low = high.clone();
    let span = left.saturating_add(right);
    if left == 0 || right == 0 || span >= h.len() {
        return (high, low);
    }
    runs([h, l], |r| {
        for end in r.skip(span) {
            let pivot = end - right;
            let mut top = true;
            let mut bottom = true;
            for i in (end - span..pivot).chain(pivot + 1..=end) {
                top &= h[pivot] > h[i];
                bottom &= l[pivot] < l[i];
                if !(top | bottom) {
                    break;
                }
            }
            high[end] = Some(if top { 100. } else { 0. });
            low[end] = Some(if bottom { 100. } else { 0. });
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
    let mut out = blank(c.len());
    if period.min(k).min(d) == 0 || k.max(d) > 10000 {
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
                (c[i].unwrap() - lo) / (hi - lo) * 100.
            }
        };
        if select(k_type) == MaType::Rma && select(d_type) == MaType::Rma {
            let mut a = Average::wilder(k);
            let mut b = Average::wilder(d);
            extrema(h, l, r, period, |i, hi, lo| {
                if let Some(x) = a.update(stochastic(i, hi, lo)) {
                    if let Some(y) = b.update(x) {
                        out.0[i] = Some(x);
                        out.1[i] = Some(y);
                        out.2[i] = Some(3. * x - 2. * y);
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
                out.0[i] = Some(x);
                out.1[i] = Some(y);
                out.2[i] = Some(3. * x - 2. * y);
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
    let mut out = blank(c.len());
    if signal == 0 {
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
                let close = price.unwrap();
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
    let mut out = blank(c.len());
    let (fast, slow) = (fast.min(slow), fast.max(slow));
    if fast < 2 || signal == 0 || slow >= c.len() {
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
            let hi = h[i].unwrap();
            let lo = l[i].unwrap();
            let prev = c[i - 1].unwrap();
            (hi - lo).max((hi - prev).abs()).max((lo - prev).abs())
        };
        let mut atr = (r.start + 1..=start).map(tr).sum::<f64>() / slow as f64;
        let mut avg = Average::new(signal);
        for (i, price) in c.iter().enumerate().take(r.end).skip(start) {
            if i > start {
                let close = price.unwrap();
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

fn seed(prices: &[Option<f64>]) -> f64 {
    prices.iter().flatten().sum::<f64>() / prices.len() as f64
}
fn blank(n: usize) -> (Line, Line, Line) {
    (vec![None; n], vec![None; n], vec![None; n])
}
fn write_macd(out: &mut (Line, Line, Line), i: usize, line: f64, signal: f64) {
    out.0[i] = Some(line);
    out.1[i] = Some(signal);
    out.2[i] = Some(line - signal);
}

/// Premier stochastic oscillator with double EMA smoothing.
pub fn pso(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    ema_period: usize,
) -> Line {
    let mut out = vec![None; h.len()];
    if period == 0 || ema_period == 0 {
        return out;
    }
    runs([h, l, c], |r| {
        let mut a = Average::new(ema_period);
        let mut b = Average::new(ema_period);
        extrema(h, l, r, period, |i, hi, lo| {
            let k = if hi == lo {
                50.
            } else {
                (c[i].unwrap() - lo) / (hi - lo) * 100.
            };
            out[i] = a
                .update(0.1 * (k - 50.))
                .and_then(|x| b.update(x))
                .map(|x| (0.5 * x).tanh());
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
    let mut line = vec![None; h.len()];
    let mut signals = line.clone();
    if period.min(fast).min(slow).min(signal) < 2 {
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
                .update(c[i].unwrap() - 0.5 * (hi + lo))
                .and_then(|x| d.update(x));
            let den = b.update(hi - lo).and_then(|x| e.update(x));
            if let (Some(x), Some(y)) = (num, den) {
                let value = if y == 0. { 0. } else { 100. * x / (0.5 * y) };
                if let Some(v) = s.update(value) {
                    line[i] = Some(value);
                    signals[i] = Some(v);
                }
            }
        });
    });
    (line, signals)
}

fn extrema(
    h: &[Option<f64>],
    l: &[Option<f64>],
    r: Range<usize>,
    period: usize,
    mut write: impl FnMut(usize, f64, f64),
) {
    crate::utils::for_each_rolling_block(
        r.len(),
        period,
        |i| Some((h[r.start + i]?, l[r.start + i]?)),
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
    let mut plus = vec![None; h.len()];
    let mut minus = plus.clone();
    if period == 0 || period >= h.len() {
        return (plus, minus);
    }
    runs([h, l, c], |r| {
        let start = r.start;
        let terms = |i: usize| {
            let hi = h[i].unwrap();
            let lo = l[i].unwrap();
            let prev = c[i - 1].unwrap();
            (
                (hi - lo).max((hi - prev).abs()).max((lo - prev).abs()),
                (hi - l[i - 1].unwrap()).abs(),
                (lo - h[i - 1].unwrap()).abs(),
            )
        };
        let (mut tr, mut pos, mut neg) = (0., 0., 0.);
        let mut zeros = 0;
        for i in r.skip(1) {
            let (t, p, n) = terms(i);
            tr += t;
            pos += p;
            neg += n;
            zeros = if t == 0. { zeros + 1 } else { 0 };
            if i - start >= period {
                if zeros >= period {
                    tr = 0.;
                }
                plus[i] = Some(if tr == 0. { 0. } else { pos / tr });
                minus[i] = Some(if tr == 0. { 0. } else { neg / tr });
                let (t, p, n) = terms(i + 1 - period);
                tr -= t;
                pos -= p;
                neg -= n;
            }
        }
    });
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

fn runs<const N: usize>(data: [&[Option<f64>]; N], mut run: impl FnMut(Range<usize>)) {
    let len = data[0].len();
    if data.iter().any(|a| a.len() != len) {
        return;
    }
    let mut start = 0;
    for i in 0..len {
        if !data.iter().all(|a| a[i].is_some_and(f64::is_finite)) {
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
