use super::{adaptive::runs, MaType};
use crate::utils::{for_each_finite_run, for_each_rolling_block};
type Line = Vec<Option<f64>>;

/// Know Sure Thing and its simple moving average signal.
pub fn kst(
    data: &[Option<f64>],
    roc: [usize; 4],
    periods: [usize; 4],
    signal: usize,
) -> (Line, Line) {
    kstext(data, roc, periods, signal, MaType::Sma, MaType::Sma)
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
    let mut line = vec![None; data.len()];
    let mut sig = line.clone();
    if !roc.iter().all(|p| (1..=100000).contains(p))
        || !periods
            .into_iter()
            .chain([signal])
            .all(|p| (1..=10000).contains(&p))
    {
        return (line, sig);
    }
    let back = periods.map(|n| warmup(n, roc_ma));
    let first = roc.iter().zip(back).map(|(r, b)| r + b).max().unwrap();
    let delay = warmup(signal, signal_ma);
    for_each_finite_run(data, first + delay + 1, |start, x| {
        let mut sums = vec![0.; x.len() - first];
        for j in 0..4 {
            let weight = (j + 1) as f64;
            let rate = |i: usize| {
                let old = x[i - roc[j]];
                if old == 0. {
                    0.
                } else {
                    (x[i] / old - 1.) * 100.
                }
            };
            let begin = first - back[j];
            if matches!(roc_ma, MaType::Sma | MaType::Default) {
                let rates: Vec<_> = (begin..x.len()).map(rate).collect();
                let mut sum = rates[..back[j]].iter().sum::<f64>();
                for (value, (&new, &old)) in
                    sums.iter_mut().zip(rates[back[j]..].iter().zip(&rates))
                {
                    sum += new;
                    *value += weight * (sum / periods[j] as f64);
                    sum -= old;
                }
            } else {
                let values: Line = (begin..x.len()).map(|i| Some(rate(i))).collect();
                let smoothed = smooth(&values, periods[j], roc_ma);
                for (out, v) in sums.iter_mut().zip(&smoothed[back[j]..]) {
                    *out += weight * v.unwrap_or(f64::NAN);
                }
            }
        }
        if matches!(signal_ma, MaType::Sma | MaType::Default) {
            let mut total = sums[..delay].iter().sum::<f64>();
            for i in delay..sums.len() {
                total += sums[i];
                line[start + first + i] = Some(sums[i]);
                sig[start + first + i] = Some(total / signal as f64);
                total -= sums[i - delay];
            }
            return;
        }
        let src: Line = sums.into_iter().map(Some).collect();
        let averaged = smooth(&src, signal, signal_ma);
        let rows = start + first + delay..start + x.len();
        line[rows.clone()].copy_from_slice(&src[delay..]);
        sig[rows].copy_from_slice(&averaged[delay..]);
    });
    (line, sig)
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
    let mut out = vec![None; data.len()];
    if ![fast_period, slow_period, cycle]
        .iter()
        .all(|n| (2..=100000).contains(n))
    {
        return out;
    }
    let (fast, slow) = (fast_period.min(slow_period), fast_period.max(slow_period));
    let lookback = slow - 1 + 2 * (cycle - 1);
    for_each_finite_run(data, lookback + 1, |start, x| {
        let mut a = x[slow - fast..slow].iter().sum::<f64>() / fast as f64;
        let mut b = x[..slow].iter().sum::<f64>() / slow as f64;
        let mut line = Vec::with_capacity(x.len() - slow + 1);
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
            out[start + lookback + i] = Some(v);
        }
    });
    out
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
    let mut a = vec![None; high.len()];
    let mut b = a.clone();
    if channel < 2
        || ![channel, average, signal]
            .iter()
            .all(|p| (1..=100000).contains(p))
    {
        return (a, b);
    }
    let f = decay(channel);
    let s = decay(average);
    let first = 2 * (channel - 1) + average - 1;
    runs([high, low, close], first + signal, |start, x| {
        let (mut esa, mut dev, mut wave, mut sum, mut prev) = (0., 0., 0., 0., 0.);
        let mut buffer = vec![0.; signal];
        for (i, &[h, l, c]) in x.iter().enumerate() {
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
                a[start + i] = Some(wave);
                b[start + i] = Some(sum / signal as f64);
                sum -= buffer[(i + 1) % signal];
            }
        }
    });
    (a, b)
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
    let mut a = vec![None; high.len()];
    let mut b = a.clone();
    if factors[1] > factors[0]
        || factors[2] > factors[1]
        || ![bb, kc].iter().all(|p| (2..=100000).contains(p))
        || !factors
            .into_iter()
            .chain([dev])
            .all(|v| v.is_finite() && v >= 0.)
    {
        return (a, b);
    }
    let first = (bb - 1).max(2 * (kc - 1));
    runs([high, low, close], first + 1, |start, x| {
        let stage = first + 1 - kc;
        let mut diff = Vec::with_capacity(x.len() - stage);
        let mut mean = (stage + 1 - kc..stage).map(|i| x[i][2]).sum::<f64>();
        let mut tr = 0.;
        let mut sum = 0.;
        let mut squares = 0.;
        let range = |i: usize| x[i][0].max(x[i - 1][2]) - x[i][1].min(x[i - 1][2]);
        for v in &x[first + 1 - bb..first] {
            sum += v[2];
            squares += v[2] * v[2];
        }
        for_each_rolling_block(
            x.len(),
            kc,
            |i| Some((x[i][0], x[i][1])),
            |(h, l), (u, d)| (h.max(u), l.min(d)),
            |i, (h, l)| {
                if i < stage {
                    return;
                }
                let c = x[i][2];
                mean += c;
                tr += range(i);
                let center = mean / kc as f64;
                diff.push(c - ((h + l) / 2. + center) / 2.);
                mean -= x[i + 1 - kc][2];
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
                b[start + i] = Some(if inside(factors[2]) {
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
                });
                let old = x[i + 1 - bb][2];
                sum -= old;
                squares -= old * old;
                tr -= range(i + 1 - kc);
            },
        );
        let Some((reg, warm)) = super::Regression::Value.dense(&diff, kc) else {
            return;
        };
        for (i, &v) in reg.iter().enumerate().skip(warm) {
            a[start + stage + i] = Some(v);
        }
    });
    (a, b)
}
