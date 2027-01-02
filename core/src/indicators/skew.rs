use super::statistics::shape;

/// Adjusted Fisher-Pearson skewness, zero for constant windows.
pub fn skew(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    shape::<false, _>(data, period)
}

/// Skewness on a contiguous series, restarting at non-finite values.
pub fn skew_dense(data: &[f64], period: usize) -> Vec<Option<f64>> {
    shape::<false, _>(data, period)
}

composite_stream!(
    Skew,
    use super::super::statistics::ShapeWindow;
    (close),
    (period: usize = 30 => DEFAULT_PERIOD), 1,
    { window: ShapeWindow = ShapeWindow::default() },
    |s| {
        s.window.update::<false>(close, s.period)
    }
);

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
        let expected = [None, None, None, Some(0.)];
        let data = [f64::INFINITY, 1., 2., 3.];
        assert_eq!(skew_dense(&data, 3), expected);
        assert_eq!(skew(&data.map(Some), 3), expected);
        assert_eq!(stream::Skew::new(3).initialize(&data.map(Some)), expected);
    }
}
