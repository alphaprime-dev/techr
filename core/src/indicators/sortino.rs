use super::statistics::ratio;

/// Annualized Sortino ratio using a per-bar minimum acceptable return.
pub fn sortino(
    data: &[Option<f64>],
    period: usize,
    mar: f64,
    annualization: f64,
) -> Vec<Option<f64>> {
    ratio::<true, _>(data, period, mar, annualization)
}

/// Sortino ratio on contiguous prices with the same gap rules as [`sortino`].
pub fn sortino_dense(
    data: &[f64],
    period: usize,
    mar: f64,
    annualization: f64,
) -> Vec<Option<f64>> {
    ratio::<true, _>(data, period, mar, annualization)
}

composite_stream!(
    Sortino,
    use super::super::statistics::RatioWindow;
    (close),
    (period: usize = 20 => DEFAULT_PERIOD,
     mar: f64 = 0.0 => DEFAULT_MAR,
     annualization: f64 = 252.0 => DEFAULT_ANNUALIZATION), 1,
    { window: RatioWindow = RatioWindow::default() },
    |s| {
        s.window.update::<true>(close, s.period, s.mar, s.annualization)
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
            assert_indicator("sortino", symbol, &sortino(&c, 20, 0.0, 252.0));
        }
    }

    #[test]
    fn sortino_recovers_after_the_last_negative_return_expires() {
        let x = [2., 1., 2., 4.].map(Some);
        let result = sortino(&x, 2, 0., 1.);
        assert_eq!(result[..2], [None, None]);
        assert_eq!(result[2], Some(0.25 / 0.125_f64.sqrt()));
        assert_eq!(result[3], Some(f64::INFINITY));
    }
}
