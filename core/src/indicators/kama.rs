use crate::utils::for_each_finite_run;

pub fn kama(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period == 1 {
        return crate::ema(data, 1);
    }
    with_efficiency(data, period, |current, prev, ratio, _| {
        let slow = 2.0 / 31.0;
        let alpha = (ratio * (2.0 / 3.0 - slow) + slow).powi(2);
        alpha.mul_add(current - prev, prev)
    })
}

/// Kaufman's efficiency ratio.
pub fn er(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    with_efficiency(data, period, |_, _, ratio, _| ratio)
}

/// Unsmoothed Chande momentum oscillator.
pub fn cmou(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    with_efficiency(data, period, |_, _, ratio, change| {
        if change == 0.0 {
            0.0
        } else {
            100.0 * ratio.copysign(change)
        }
    })
}

fn with_efficiency(
    data: &[Option<f64>],
    period: usize,
    update: impl Fn(f64, f64, f64, f64) -> f64,
) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 || period >= data.len() {
        return out;
    }
    for_each_finite_run(data, period + 1, |offset, x| {
        let mut previous = x[period - 1];
        let mut volatility = 0.0;
        let mut last_change = 0;
        for i in 1..x.len() {
            let movement = (x[i] - x[i - 1]).abs();
            if movement != 0.0 {
                last_change = i;
            }
            volatility += movement;
            if i < period {
                continue;
            }
            // Subtracting the last move can leave a residual on a flat window.
            if last_change <= i - period {
                volatility = 0.0;
            }
            let delta = x[i] - x[i - period];
            let change = delta.abs();
            let efficiency = if change >= volatility {
                1.0
            } else {
                change / volatility
            };
            previous = update(x[i], previous, efficiency, delta);
            out[offset + i] = Some(previous);
            volatility -= (x[i - period + 1] - x[i - period]).abs();
        }
    });
    out
}
