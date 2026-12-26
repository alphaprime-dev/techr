use crate::utils::for_each_finite_run;

/// Detrended price oscillator using the lagged close and current SMA.
pub fn dpo(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 {
        return out;
    }
    let lag = period / 2 + 1;
    for_each_finite_run(data, period.max(lag + 1), |start, x| {
        let mut sum: f64 = x[..period - 1].iter().sum();
        for i in period - 1..x.len() {
            sum += x[i];
            if i >= lag {
                out[start + i] = Some(x[i - lag] - sum / period as f64);
            }
            sum -= x[i + 1 - period];
        }
    });
    out
}
