use super::mama::hilbert;
use crate::utils::for_each_finite_run;
use std::f64::consts::{PI, TAU};
type Line = Vec<Option<f64>>;

/// Smoothed dominant cycle length in bars.
pub fn ht_dcperiod(data: &[Option<f64>]) -> Line {
    let mut out = vec![None; data.len()];
    for_each_finite_run(data, 33, |start, x| {
        let mut length = 0.;
        hilbert(x, 12, |i, _, _, _, p| {
            length = 0.67_f64.mul_add(length, 0.33 * p);
            if i >= 32 {
                out[start + i] = Some(length);
            }
        });
    });
    out
}

/// In-phase and quadrature components of the Hilbert transform.
pub fn ht_phasor(data: &[Option<f64>]) -> (Line, Line) {
    let mut a = vec![None; data.len()];
    let mut b = a.clone();
    for_each_finite_run(data, 33, |start, x| {
        hilbert(x, 12, |i, _, u, v, _| {
            if i >= 32 {
                a[start + i] = Some(u);
                b[start + i] = Some(v);
            }
        })
    });
    (a, b)
}

/// Dominant cycle phase in degrees.
pub fn ht_dcphase(data: &[Option<f64>]) -> Line {
    let mut out = vec![None; data.len()];
    cycle(data, true, false, |i, angle, _, _| out[i] = Some(angle));
    out
}

/// Dominant cycle sine wave and its 45-degree lead.
pub fn ht_sine(data: &[Option<f64>]) -> (Line, Line) {
    let mut a = vec![None; data.len()];
    let mut b = a.clone();
    cycle(data, true, false, |i, angle, _, _| {
        a[i] = Some(angle.to_radians().sin());
        b[i] = Some((angle + 45.).to_radians().sin());
    });
    (a, b)
}

/// Instantaneous trendline over the dominant cycle.
pub fn ht_trendline(data: &[Option<f64>]) -> Line {
    let mut out = vec![None; data.len()];
    cycle(data, false, true, |i, _, line, _| out[i] = Some(line));
    out
}

/// One in trending markets and zero during cyclic movement.
pub fn ht_trendmode(data: &[Option<f64>]) -> Line {
    let mut out = vec![None; data.len()];
    cycle(data, true, true, |i, _, _, mode| out[i] = Some(mode));
    out
}

#[inline]
fn cycle(
    data: &[Option<f64>],
    phase: bool,
    trend: bool,
    mut emit: impl FnMut(usize, f64, f64, f64),
) {
    for_each_finite_run(data, 64, |start, x| {
        let waves = phase.then(harmonics);
        let mut prices = [0.; 100];
        let mut lines = [0.; 3];
        let (mut angle, mut length, mut days, mut delta) = (0., 0., 0., 0.);
        hilbert(x, 37, |i, smooth, _, _, p| {
            length = 0.67_f64.mul_add(length, 0.33 * p);
            let n = (length + 0.5) as usize;
            let old = angle;
            if let Some(weights) = waves {
                // Mirror the latest 50 prices to scan a cycle without wrapping each term.
                let index = 49 - i % 50;
                prices[index] = smooth;
                prices[index + 50] = smooth;
                let (mut re, mut im) = (0., 0.);
                for (&v, &(sin, cos)) in prices[index..index + n].iter().zip(&weights[n]) {
                    re += sin * v;
                    im += cos * v;
                }
                if im != 0. {
                    angle = (re / im).atan().to_degrees();
                } else if re != 0. {
                    angle += 90. * re.signum();
                }
                angle += 90.;
                angle += 360. / length;
                if im < 0. {
                    angle += 180.;
                }
                if angle > 315. {
                    angle -= 360.;
                }
            }
            let mut line = 0.;
            if trend {
                let avg = if n == 0 {
                    0.
                } else {
                    x[i + 1 - n..=i].iter().rev().sum::<f64>() / n as f64
                };
                line = (4. * avg + 3. * lines[0] + 2. * lines[1] + lines[2]) / 10.;
                lines = [avg, lines[0], lines[1]];
            }
            let mut mode = 0.;
            if trend && phase {
                let diff = angle.to_radians().sin() - (angle + 45.).to_radians().sin();
                let cross = (diff > 0. && delta <= 0.) || (diff < 0. && delta >= 0.);
                delta = diff;
                if cross {
                    days = 0.;
                }
                days += 1.;
                let change = angle - old;
                if !cross
                    && days >= length * 0.5
                    && !(change > 0.67 * 360. / length && change < 1.5 * 360. / length)
                    || line != 0. && ((smooth - line) / line).abs() >= 0.015
                {
                    mode = 1.;
                }
            }
            if i >= 63 {
                emit(start + i, angle, line, mode);
            }
        });
    });
}

type Harmonics = [[(f64, f64); 50]; 51];
fn harmonics() -> &'static Harmonics {
    static WAVES: std::sync::OnceLock<Harmonics> = std::sync::OnceLock::new();
    WAVES.get_or_init(|| {
        std::array::from_fn(|n| {
            std::array::from_fn(|j| (j as f64 * TAU / n.max(1) as f64).sin_cos())
        })
    })
}

/// Ehlers single-pole high-pass filter.
pub fn swak_hp(data: &[Option<f64>], period: usize) -> Line {
    let mut out = vec![None; data.len()];
    if !(5..=100000).contains(&period) {
        return out;
    }
    let (s, c) = (PI / period as f64).sin_cos();
    let a = 2. * s * (c - s) / (1. - 2. * s * s);
    for_each_finite_run(data, 1, |start, x| {
        let (mut prev, mut y) = (x[0], 0.);
        for (i, &v) in x.iter().enumerate() {
            y = (1. - a).mul_add(y, (1. - a / 2.) * (v - prev));
            prev = v;
            out[start + i] = Some(y);
        }
    });
    out
}

/// Ehlers band-pass filter centered on the requested cycle.
pub fn swak_bp(data: &[Option<f64>], period: usize, delta: f64) -> Line {
    if !(5..=2000).contains(&period) || !(0.05..=0.5).contains(&delta) {
        return vec![None; data.len()];
    }
    let (s, c) = (4. * PI * delta / period as f64).sin_cos();
    let a = (1. - s) / c;
    filter(
        data,
        false,
        (TAU / period as f64).cos() * (1. + a),
        -a,
        |v, _, b| (1. - a) / 2. * (v - b),
    )
}

/// Two-pole high-pass filter.
pub fn swak_2php(data: &[Option<f64>], period: usize) -> Line {
    two_pole(data, period, false, |a, v, p, q| {
        (1. - a / 2.).powi(2) * (v - 2. * p + q)
    })
}

/// Two-pole Butterworth smoother.
pub fn swak_butter(data: &[Option<f64>], period: usize) -> Line {
    two_pole(data, period, true, |a, v, p, q| {
        a * a / 4. * (v + 2. * p + q)
    })
}

/// Two-pole Gaussian smoother.
pub fn swak_gauss(data: &[Option<f64>], period: usize) -> Line {
    two_pole(data, period, true, |a, v, _, _| a * a * v)
}
fn two_pole(
    data: &[Option<f64>],
    period: usize,
    low: bool,
    input: impl Fn(f64, f64, f64, f64) -> f64,
) -> Line {
    if !(2..=10000).contains(&period) {
        return vec![None; data.len()];
    }
    let s = (PI / period as f64).sin();
    let b = 2.415 * (2. * s * s);
    let a = (b * b + 2. * b).sqrt() - b;
    filter(data, low, 2. * (1. - a), -(1. - a).powi(2), |v, p, q| {
        input(a, v, p, q)
    })
}
fn filter(
    data: &[Option<f64>],
    low: bool,
    a: f64,
    b: f64,
    input: impl Fn(f64, f64, f64) -> f64,
) -> Line {
    let mut out = vec![None; data.len()];
    for_each_finite_run(data, 1, |start, x| {
        let init = if low { x[0] } else { 0. };
        let (mut p, mut q, mut y, mut z) = (x[0], x[0], init, init);
        for (i, &v) in x.iter().enumerate() {
            let next = a.mul_add(y, b.mul_add(z, input(v, p, q)));
            (p, q, y, z) = (v, p, next, y);
            out[start + i] = Some(y);
        }
    });
    out
}
