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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_vwma() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let close = load_data_nullable(&path, "c");
            let volume = load_data_nullable(&path, "v");
            assert_indicator("vwma", symbol, &vwma(&close, &volume, 20));
        }
    }

    #[test]
    fn test_vwma_requires_complete_windows_and_positive_total_volume() {
        let data = [Some(1.), Some(f64::NAN), Some(3.), Some(5.)];
        assert_eq!(
            vwma(&data, &[Some(1.); 4], 2),
            vec![None, None, None, Some(4.)]
        );
        assert_eq!(vwma(&data, &[Some(0.); 4], 2), vec![None; 4]);
        assert_eq!(vwma(&data, &[], 2), vec![None; 4]);
    }
}
