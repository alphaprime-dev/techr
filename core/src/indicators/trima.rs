use crate::utils::for_each_finite_run;

pub fn trima(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period == 1 {
        return crate::ema(data, 1);
    }
    let mut out = vec![None; data.len()];
    if period == 0 || period > data.len() {
        return out;
    }
    let left = period.div_ceil(2);
    let right = period + 1 - left;
    let scale = 1.0 / (left as f64 * right as f64);
    let block_size = period.max(256);
    for_each_finite_run(data, period, |offset, x| {
        // The triangular weights are the convolution of two box windows.
        for start in (0..=x.len() - period).step_by(block_size) {
            let base = x[start];
            let mut weighted = 0.0;
            let mut first = 0.0;
            let mut last = 0.0;
            for (j, &v) in x[start..start + period].iter().enumerate() {
                weighted += (v - base) * (j + 1).min(period - j) as f64;
                if j < left {
                    first += v - base;
                }
                if j >= right {
                    last += v - base;
                }
            }
            let end = start + period - 1;
            out[offset + end] = Some(base + weighted * scale);
            for i in end + 1..x.len().min(end + block_size) {
                last += x[i] - base;
                weighted += last - first;
                first += x[i - right + 1] - x[i - period];
                last -= x[i - left + 1] - base;
                out[offset + i] = Some(base + weighted * scale);
            }
        }
    });
    out
}
