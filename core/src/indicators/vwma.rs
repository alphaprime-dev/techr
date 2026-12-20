/// Volume-weighted mean over complete windows; zero total volume is unavailable.
pub fn vwma(data: &[Option<f64>], volume: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut result = vec![None; data.len()];
    if period == 0 || period > data.len() || data.len() != volume.len() {
        return result;
    }
    for i in period - 1..data.len() {
        let mut weighted = 0.0;
        let mut total = 0.0;
        let mut valid = true;
        for j in i + 1 - period..=i {
            match (data[j], volume[j]) {
                (Some(p), Some(v)) if p.is_finite() && v.is_finite() && v >= 0.0 => {
                    weighted += p * v;
                    total += v;
                }
                _ => {
                    valid = false;
                    break;
                }
            }
        }
        if valid && total > 0.0 {
            result[i] = Some(weighted / total);
        }
    }
    result
}
