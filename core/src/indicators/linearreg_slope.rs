use super::Regression;

/// Return the slope of the rolling regression line in price units per bar.
pub fn linearreg_slope(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Slope.nullable(data, period)
}
composite_stream!(
    LinearregSlope,
    use super::super::linearreg::RollingFit;
    use crate::Regression;
    (data), (period: usize = 14 => DEFAULT_PERIOD), 1,
    { fit: RollingFit = RollingFit::default() },
    |s| {
        s.fit.update(data, s.period, Regression::Slope)
    }
);
