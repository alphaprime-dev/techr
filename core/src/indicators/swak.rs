use crate::utils::WindowValue;
use std::f64::consts::PI;

#[derive(Clone)]
pub(super) struct Filter {
    low: bool,
    a: f64,
    b: f64,
    gain: f64,
    history: Option<[f64; 4]>,
}

impl Filter {
    pub(super) fn new(low: bool, a: f64, b: f64, gain: f64) -> Self {
        Self {
            low,
            a,
            b,
            gain,
            history: None,
        }
    }

    pub(super) fn two_pole(period: usize, low: bool) -> Option<Self> {
        if !(2..=10000).contains(&period) {
            return None;
        }
        let s = (PI / period as f64).sin();
        let b = 2.415 * (2. * s * s);
        let a = (b * b + 2. * b).sqrt() - b;
        Some(Self::new(low, 2. * (1. - a), -(1. - a).powi(2), a))
    }

    pub(super) fn update(
        &mut self,
        price: Option<f64>,
        input: impl Fn(f64, f64, f64, f64) -> f64,
    ) -> Option<f64> {
        let Some(v) = price.finite() else {
            self.history = None;
            return None;
        };
        // Leave room for the four weighted prices in a two-pole filter.
        let v = v * 0.125;
        let init = if self.low { v } else { 0. };
        let [p, q, y, z] = self.history.unwrap_or([v, v, init, init]);
        let next = self
            .a
            .mul_add(y, self.b.mul_add(z, input(self.gain, v, p, q)));
        self.history = Some([v, p, next, y]);
        let value = next * 8.;
        // Low-pass outputs cannot exceed the input range except by rounding.
        Some(if self.low {
            value.clamp(f64::MIN, f64::MAX)
        } else {
            value
        })
    }
}

pub(super) fn filter<T: WindowValue>(
    data: &[T],
    filter: Option<Filter>,
    input: impl Fn(f64, f64, f64, f64) -> f64,
) -> Vec<T> {
    let Some(mut filter) = filter else {
        return vec![T::default(); data.len()];
    };
    data.iter()
        .map(|&v| {
            filter
                .update(v.into(), &input)
                .map(T::from)
                .unwrap_or_default()
        })
        .collect()
}
