use super::statistics::shape;

/// Adjusted Fisher-Pearson skewness, zero for constant windows.
pub fn skew(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    shape::<false, _>(data, period)
}

/// Skewness on a contiguous series, restarting at non-finite values.
pub fn skew_dense(data: &[f64], period: usize) -> Vec<Option<f64>> {
    shape::<false, _>(data, period)
}

window_stream!(Skew, skew, (close), (period: usize = 30 => DEFAULT_PERIOD), period, 1);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let c = load_data_nullable(&path, "c");
            assert_indicator("skew", symbol, &skew(&c, 30));
        }
    }

    #[test]
    fn skew_is_zero_for_a_symmetric_window_after_a_gap() {
        assert_eq!(
            skew(&[None, Some(1.), Some(2.), Some(3.)], 3),
            [None, None, None, Some(0.)]
        );
    }
}
