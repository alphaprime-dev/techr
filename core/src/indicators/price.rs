use crate::utils::map_window_chunks;

pub(super) fn transform<const N: usize>(
    inputs: [&[Option<f64>]; N],
    lag: usize,
    price: impl Fn([f64; N]) -> f64 + Sync,
) -> Vec<Option<f64>> {
    let len = inputs[0].len();
    if inputs.iter().any(|s| s.len() != len) {
        return vec![None; len];
    }
    // Only the last column is lagged (previous close or ratio denominator).
    map_window_chunks(inputs[0], lag.saturating_add(1), |start, _, out| {
        let cols: [_; N] = std::array::from_fn(|i| {
            let offset = if i + 1 == N { start } else { start + lag };
            &inputs[i][offset..offset + out.len()]
        });
        for (i, row) in out.iter_mut().enumerate() {
            let mut values = [0.0; N];
            let mut valid = true;
            for (v, s) in values.iter_mut().zip(cols) {
                *v = s[i].unwrap_or(f64::NAN);
                valid &= v.is_finite();
            }
            *row = valid.then(|| price(values));
        }
    })
}

pub(super) fn relative(
    data: &[Option<f64>],
    period: usize,
    ratio: impl Fn([f64; 2]) -> f64 + Sync,
) -> Vec<Option<f64>> {
    if period == 0 {
        return vec![None; data.len()];
    }
    transform([data, data], period, ratio)
}
