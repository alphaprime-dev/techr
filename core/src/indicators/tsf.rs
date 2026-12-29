use super::Regression;

/// Forecast the next bar by extending each rolling regression line one step.
pub fn tsf(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Forecast.nullable(data, period)
}
composite_stream!(
    Tsf,
    use super::super::linearreg::RollingFit;
    use crate::Regression;
    (data), (period: usize = 14 => DEFAULT_PERIOD), 1,
    { fit: RollingFit = RollingFit::default() },
    |s| {
        s.fit.update(data, s.period, Regression::Forecast)
    }
);
