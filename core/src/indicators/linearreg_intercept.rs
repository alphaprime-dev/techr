use super::Regression;

/// Return the fitted value at the first observation of each rolling linear regression.
pub fn linearreg_intercept(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Intercept.nullable(data, period)
}
composite_stream!(
    LinearregIntercept,
    use super::super::linearreg::RollingFit;
    use crate::Regression;
    (data), (period: usize = 14 => DEFAULT_PERIOD), 1,
    { fit: RollingFit = RollingFit::default() },
    |s| {
        s.fit.update(data, s.period, Regression::Intercept)
    }
);
