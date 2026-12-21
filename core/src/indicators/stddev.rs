use crate::utils::for_each_valid_window;

/// Population standard deviation over complete windows.
pub fn stddev(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut result = vec![None; data.len()];
    for_each_valid_window(data, period, |i, window| {
        if window.iter().any(|v| !v.is_finite()) {
            return;
        }
        let mean = window.iter().sum::<f64>() / period as f64;
        result[i] = Some(population_stddev(window, mean));
    });
    result
}

pub(super) fn population_stddev(window: &[f64], mean: f64) -> f64 {
    let variance: f64 = window
        .iter()
        .map(|price| {
            let offset = price - mean;
            offset * offset
        })
        .sum();
    (variance / window.len() as f64).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_stddev() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let close = load_data_nullable(&path, "c");
            assert_indicator("stddev", symbol, &stddev(&close, 20));
        }
    }

    #[test]
    fn test_stddev_recovers_after_missing_or_nonfinite_prices() {
        for gap in [None, Some(f64::NAN)] {
            let data = [Some(1.), gap, Some(3.), Some(5.)];
            assert_eq!(stddev(&data, 2), vec![None, None, None, Some(1.)]);
            assert_eq!(stddev(&data, 1), vec![Some(0.), None, Some(0.), Some(0.)]);
            assert_eq!(stddev(&data, 0), vec![None; 4]);
        }
    }
}
