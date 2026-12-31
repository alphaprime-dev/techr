use super::mama::{hilbert, with_hilbert_prices};
use crate::utils::for_each_finite_run;
use std::f64::consts::TAU;

#[inline(always)]
pub(super) fn cycle<const PHASE: bool, const TREND: bool>(
    data: &[Option<f64>],
    mut emit: impl FnMut(usize, f64, f64, f64),
) {
    for_each_finite_run(data, 64, |start, x| {
        with_hilbert_prices(
            &super::FinitePrices::from_finite(x),
            63,
            |x, first, scale| {
                let mut state = Cycle::default();
                if TREND {
                    for &price in &x[..37] {
                        state.push(price);
                    }
                }
                hilbert(x, 37, |i, smooth, _, _, p| {
                    if TREND {
                        state.push(x[i]);
                    }
                    let (angle, line, mode) = state.update::<PHASE, TREND>(i, smooth, p, scale);
                    if i >= first {
                        emit(start + i, angle, line, mode);
                    }
                });
            },
        );
    });
}

#[derive(Clone)]
pub(super) struct Cycle {
    prices: [f64; 100],
    lines: [f64; 3],
    recent: [f64; 50],
    cursor: usize,
    angle: f64,
    length: f64,
    days: f64,
    delta: f64,
}

impl Default for Cycle {
    fn default() -> Self {
        Self {
            prices: [0.; 100],
            lines: [0.; 3],
            recent: [0.; 50],
            cursor: 0,
            angle: 0.,
            length: 0.,
            days: 0.,
            delta: 0.,
        }
    }
}

impl Cycle {
    fn push(&mut self, price: f64) {
        self.cursor = (self.cursor + 49) % 50;
        self.recent[self.cursor] = price;
    }

    fn update<const PHASE: bool, const TREND: bool>(
        &mut self,
        i: usize,
        smooth: f64,
        p: f64,
        scale: f64,
    ) -> (f64, f64, f64) {
        self.length = 0.67_f64.mul_add(self.length, 0.33 * p);
        let n = (self.length + 0.5) as usize;
        let old = self.angle;
        if PHASE {
            let weights = harmonics();
            // Mirror the latest 50 prices to scan a cycle without wrapping each term.
            let index = 49 - i % 50;
            self.prices[index] = smooth;
            self.prices[index + 50] = smooth;
            let (mut re, mut im) = (0., 0.);
            for (&v, &(sin, cos)) in self.prices[index..index + n].iter().zip(&weights[n]) {
                re += sin * v;
                im += cos * v;
            }
            if im != 0. {
                self.angle = (re / im).atan().to_degrees();
            } else if re != 0. {
                self.angle += 90. * re.signum();
            }
            self.angle += 90.;
            self.angle += 360. / self.length;
            if im < 0. {
                self.angle += 180.;
            }
            if self.angle > 315. {
                self.angle -= 360.;
            }
        }
        let mut line = 0.;
        if TREND {
            let avg = if n == 0 {
                0.
            } else {
                self.recent[self.cursor..]
                    .iter()
                    .chain(&self.recent[..self.cursor])
                    .take(n)
                    .sum::<f64>()
                    / n as f64
            };
            line = (4. * avg + 3. * self.lines[0] + 2. * self.lines[1] + self.lines[2]) / 10.;
            self.lines = [avg, self.lines[0], self.lines[1]];
        }
        let mut mode = 0.;
        if TREND && PHASE {
            let diff = self.angle.to_radians().sin() - (self.angle + 45.).to_radians().sin();
            let cross = (diff > 0. && self.delta <= 0.) || (diff < 0. && self.delta >= 0.);
            self.delta = diff;
            if cross {
                self.days = 0.;
            }
            self.days += 1.;
            let change = self.angle - old;
            if !cross
                && self.days >= self.length * 0.5
                && !(change > 0.67 * 360. / self.length && change < 1.5 * 360. / self.length)
                || line != 0. && ((smooth - line) / line).abs() >= 0.015
            {
                mode = 1.;
            }
        }

        let line = if scale == 1. {
            line
        } else {
            (line * scale).clamp(f64::MIN, f64::MAX)
        };
        (self.angle, line, mode)
    }
}

pub(super) type State = super::mama::Transforms<Cycle>;

pub(super) fn next<const PHASE: bool, const TREND: bool>(
    state: &mut State,
    data: Option<f64>,
) -> Option<(f64, f64, f64)> {
    state.update(data, 37, |cycle, price, row, scale| {
        if TREND {
            cycle.push(price);
        }
        let row = row?;
        let values = cycle.update::<PHASE, TREND>(row.i, row.smooth, row.period, scale);
        (row.i >= 63).then_some(values)
    })
}

type Harmonics = [[(f64, f64); 50]; 51];
fn harmonics() -> &'static Harmonics {
    static WAVES: std::sync::OnceLock<Harmonics> = std::sync::OnceLock::new();
    WAVES.get_or_init(|| {
        std::array::from_fn(|n| std::array::from_fn(|j| wave(j as f64 * TAU / n.max(1) as f64)))
    })
}

// On macOS the optimizer can fuse separate sin and cos calls. Use the paired
// operation in both profiles: a one-ulp difference can rotate a flat cycle.
#[cfg(target_os = "macos")]
fn wave(angle: f64) -> (f64, f64) {
    #[repr(C)]
    struct Pair {
        sin: f64,
        cos: f64,
    }
    unsafe extern "C" {
        fn __sincos_stret(angle: f64) -> Pair;
    }
    // SAFETY: Darwin math.h declares this function with a two-double C result.
    let pair = unsafe { __sincos_stret(angle) };
    (pair.sin, pair.cos)
}

#[cfg(not(target_os = "macos"))]
fn wave(angle: f64) -> (f64, f64) {
    angle.sin_cos()
}
