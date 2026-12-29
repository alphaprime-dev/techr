use super::Regression;

/// Return the slope of the rolling regression line in price units per bar.
pub fn linearreg_slope(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Slope.nullable(data, period)
}
window_stream!(LinearregSlope, linearreg_slope, (data), (period: usize = 14 => DEFAULT_PERIOD), period, 1);
