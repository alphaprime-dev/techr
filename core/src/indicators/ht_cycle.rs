use super::mama::hilbert;
use crate::utils::for_each_finite_run;
use std::f64::consts::TAU;

#[inline(always)]
pub(super) fn cycle<const PHASE: bool, const TREND: bool>(
    data: &[Option<f64>],
    mut emit: impl FnMut(usize, f64, f64, f64),
) {
    for_each_finite_run(data, 64, |start, x| {
        let waves = PHASE.then(harmonics);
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
            if TREND {
                let avg = if n == 0 {
                    0.
                } else {
                    x[i + 1 - n..=i].iter().rev().sum::<f64>() / n as f64
                };
                line = (4. * avg + 3. * lines[0] + 2. * lines[1] + lines[2]) / 10.;
                lines = [avg, lines[0], lines[1]];
            }
            let mut mode = 0.;
            if TREND && PHASE {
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
