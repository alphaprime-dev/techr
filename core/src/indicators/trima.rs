use crate::utils::for_each_finite_run;

/// Return the triangular moving average, giving the most weight to the center of each window.
pub fn trima(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period == 1 {
        return crate::ema(data, 1);
    }
    let mut out = vec![None; data.len()];
    if period == 0 || period > data.len() {
        return out;
    }
    for_each_finite_run(data, period, |offset, x| {
        run(x, period, |i, v| out[offset + i] = Some(v))
    });
    out
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`trima`].
    pub fn trima(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        let window = period;
        if period < 2 || window > self.0.len() {
            return None;
        }
        let mut out = vec![0.; self.0.len()];
        run(self.0, period, |i, v| out[i] = v);
        Some((out, window - 1))
    }
}

fn run(x: &[f64], period: usize, mut emit: impl FnMut(usize, f64)) {
    let left = period.div_ceil(2);
    let right = period + 1 - left;
    let scale = 1.0 / (left as f64 * right as f64);
    let block_size = period.max(256);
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
        emit(end, base + weighted * scale);
        for i in end + 1..x.len().min(end + block_size) {
            last += x[i] - base;
            weighted += last - first;
            first += x[i - right + 1] - x[i - period];
            last -= x[i - left + 1] - base;
            emit(i, base + weighted * scale);
        }
    }
}
