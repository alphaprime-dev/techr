use crate::utils::for_each_finite_run;

/// Detrended price oscillator using the lagged close and current SMA.
pub fn dpo(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 {
        return out;
    }
    for_each_finite_run(data, period.max(period / 2 + 2), |offset, x| {
        run(x, period, |i, v| out[offset + i] = Some(v))
    });
    out
}

impl super::FinitePrices<'_> {
    pub fn dpo(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        let window = period.max(period / 2 + 2);
        if period < 2 || window > self.0.len() {
            return None;
        }
        let mut out = vec![0.; self.0.len()];
        run(self.0, period, |i, v| out[i] = v);
        Some((out, window - 1))
    }
}

fn run(x: &[f64], period: usize, mut emit: impl FnMut(usize, f64)) {
    let lag = period / 2 + 1;
    let mut sum: f64 = x[..period - 1].iter().sum();
    for i in period - 1..x.len() {
        sum += x[i];
        if i >= lag {
            emit(i, x[i - lag] - sum / period as f64);
        }
        sum -= x[i + 1 - period];
    }
}
