use crate::utils::for_each_finite_run;

pub fn linearreg(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    regression(data, period, |mean, slope, mid| mean + slope * mid)
}

pub fn linearreg_slope(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    regression(data, period, |_, slope, _| slope)
}

pub fn linearreg_angle(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    regression(data, period, |_, slope, _| slope.atan().to_degrees())
}

pub fn linearreg_intercept(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    regression(data, period, |mean, slope, mid| mean - slope * mid)
}

pub fn tsf(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    regression(data, period, |mean, slope, mid| mean + slope * (mid + 1.0))
}

pub(super) fn regression_block_size(period: usize) -> usize {
    period.max(256)
}

fn regression(
    data: &[Option<f64>],
    period: usize,
    project: impl Fn(f64, f64, f64) -> f64,
) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 {
        return out;
    }
    let n = period as f64;
    let mid = (n - 1.0) / 2.0;
    let scale = 12.0 / (n * (n * n - 1.0));
    let block_size = regression_block_size(period);
    for_each_finite_run(data, period, |offset, x| {
        // Recenter periodically to bound rounding drift in the rolling covariance.
        for start in (0..=x.len() - period).step_by(block_size) {
            let base = x[start];
            let (mut sum, mut cov) = (0.0, 0.0);
            for (j, &v) in x[start..start + period].iter().enumerate() {
                sum += v - base;
                cov += (j as f64 - mid) * (v - base);
            }
            let end = start + period - 1;
            out[offset + end] = Some(project(base + sum / n, cov * scale, mid));
            for i in end + 1..x.len().min(end + block_size) {
                let old = x[i - period] - base;
                let new = x[i] - base;
                cov += mid * (old + new) - (sum - old);
                sum += new - old;
                out[offset + i] = Some(project(base + sum / n, cov * scale, mid));
            }
        }
    });
    out
}
