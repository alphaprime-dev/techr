/// Return the Chande Momentum Oscillator using Wilder-smoothed gains and losses.
pub fn cmo(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    compute(data, period)
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`cmo`].
    pub fn cmo(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        if period < 2 || period >= self.0.len() {
            return None;
        }
        Some((compute(self.0, period), period))
    }
}

fn compute<T: Copy + Default + From<f64> + Into<Option<f64>>>(data: &[T], period: usize) -> Vec<T> {
    let mut out = vec![T::default(); data.len()];
    if period < 2 || period >= data.len() {
        return out;
    }
    let n = period as f64;
    let inv = n.recip();
    let (mut up, mut down, mut count) = (0.0, 0.0, 0);
    for (pair, value) in data.windows(2).zip(&mut out[1..]) {
        let (Some(a), Some(b)) = (
            pair[0].into().filter(|v| v.is_finite()),
            pair[1].into().filter(|v| v.is_finite()),
        ) else {
            (up, down, count) = (0.0, 0.0, 0);
            continue;
        };
        let delta = b - a;
        if count == period {
            up *= n - 1.0;
            down *= n - 1.0;
        } else {
            count += 1;
        }
        up += delta.max(0.0);
        down += (-delta).max(0.0);
        if count == period {
            up *= inv;
            down *= inv;
            *value = T::from(if up + down == 0.0 {
                0.0
            } else {
                100.0 * ((up - down) / (up + down))
            });
        }
    }
    out
}
