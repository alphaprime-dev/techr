use super::statistics::shape;

/// Bias-corrected excess kurtosis. Constant windows have no defined kurtosis.
pub fn kurtosis(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    shape::<true, _>(data, period)
}

/// Kurtosis on a contiguous series, preserving undefined windows.
pub fn kurtosis_dense(data: &[f64], period: usize) -> Vec<Option<f64>> {
    shape::<true, _>(data, period)
}

window_stream!(Kurtosis, kurtosis, (close), (period: usize = 30 => DEFAULT_PERIOD), period, 1);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let c = load_data_nullable(&path, "c");
            assert_indicator("kurtosis", symbol, &kurtosis(&c, 30));
        }
    }

    #[test]
    fn constant_prices_have_undefined_kurtosis() {
        assert_eq!(kurtosis(&[Some(7.); 4], 4), [None; 4]);
    }
}
