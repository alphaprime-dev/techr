use crate::utils::WindowValue;
use std::f64::consts::PI;

pub(super) fn two_pole<T: WindowValue>(
    data: &[T],
    period: usize,
    low: bool,
    input: impl Fn(f64, f64, f64, f64) -> f64,
) -> Vec<T> {
    if !(2..=10000).contains(&period) {
        return vec![T::default(); data.len()];
    }
    let s = (PI / period as f64).sin();
    let b = 2.415 * (2. * s * s);
    let a = (b * b + 2. * b).sqrt() - b;
    filter(data, low, 2. * (1. - a), -(1. - a).powi(2), |v, p, q| {
        input(a, v, p, q)
    })
}

pub(super) fn filter<T: WindowValue>(
    data: &[T],
    low: bool,
    a: f64,
    b: f64,
    input: impl Fn(f64, f64, f64) -> f64,
) -> Vec<T> {
    let mut out = Vec::with_capacity(data.len());
    for (index, run) in data.split(|v| v.finite().is_none()).enumerate() {
        if index > 0 {
            out.push(T::default());
        }
        let Some(first) = run.first() else {
            continue;
        };

        // Leave room for the four weighted prices in a two-pole filter.
        let v = (*first).into().unwrap() * 0.125;
        let init = if low { v } else { 0. };
        let (mut p, mut q, mut y, mut z) = (v, v, init, init);
        for &v in run {
            let v = v.into().unwrap() * 0.125;
            let next = a.mul_add(y, b.mul_add(z, input(v, p, q)));
            (p, q, y, z) = (v, p, next, y);
            let value = next * 8.;
            // Low-pass outputs cannot exceed the input range except by rounding.
            out.push(T::from(if low {
                value.clamp(f64::MIN, f64::MAX)
            } else {
                value
            }));
        }
    }
    out
}
