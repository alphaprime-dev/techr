use super::Regression;

/// Return the fitted value at the first observation of each rolling linear regression.
pub fn linearreg_intercept(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Intercept.nullable(data, period)
}
window_stream!(LinearregIntercept, linearreg_intercept, (data), (period: usize = 14 => DEFAULT_PERIOD), period, 1);
