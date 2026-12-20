use crate::utils::for_each_valid_window;

/// Population standard deviation over complete windows.
pub fn stddev(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut result = vec![None; data.len()];
    for_each_valid_window(data, period, |i, window| {
        if window.iter().any(|v| !v.is_finite()) {
            return;
        }
        let mean = window.iter().sum::<f64>() / period as f64;
        result[i] =
            Some((window.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / period as f64).sqrt());
    });
    result
}
