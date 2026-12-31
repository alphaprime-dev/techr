use super::statistics::ratio;

/// Annualized Sharpe ratio using sample volatility and a per-bar risk-free rate.
pub fn sharpe(
    data: &[Option<f64>],
    period: usize,
    risk_free_rate: f64,
    annualization: f64,
) -> Vec<Option<f64>> {
    ratio::<false, _>(data, period, risk_free_rate, annualization)
}

/// Sharpe ratio on contiguous prices with the same gap rules as [`sharpe`].
pub fn sharpe_dense(
    data: &[f64],
    period: usize,
    risk_free_rate: f64,
    annualization: f64,
) -> Vec<Option<f64>> {
    ratio::<false, _>(data, period, risk_free_rate, annualization)
}

window_stream!(Sharpe, sharpe, (close), (period: usize = 20 => DEFAULT_PERIOD, risk_free_rate: f64 = 0.0 => DEFAULT_RISK_FREE_RATE, annualization: f64 = 252.0 => DEFAULT_ANNUALIZATION), period, 1);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let c = load_data_nullable(&path, "c");
            assert_indicator("sharpe", symbol, &sharpe(&c, 20, 0.0, 252.0));
        }
    }

    #[test]
    fn sharpe_distinguishes_zero_excess_from_positive_constant_returns() {
        let x = [1., 1., 1., 2., 4.].map(Some);
        let result = sharpe(&x, 2, 0., 1.);
        assert_eq!(result[2], None);
        assert_eq!(result[4], Some(f64::INFINITY));
    }
}
