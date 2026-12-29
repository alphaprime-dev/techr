use super::Regression;

/// Forecast the next bar by extending each rolling regression line one step.
pub fn tsf(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Forecast.nullable(data, period)
}
window_stream!(Tsf, tsf, (data), (period: usize = 14 => DEFAULT_PERIOD), period, 1);
