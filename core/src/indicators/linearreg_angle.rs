use super::Regression;

/// Return the angle of the rolling regression line in degrees.
pub fn linearreg_angle(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Angle.nullable(data, period)
}

#[test]
fn dense_regression_preserves_recenter_boundaries() {
    let x: Vec<_> = (0..40_003).map(|i| 1e9 + (i % 37) as f64 / 7.).collect();
    let data: Vec<_> = x.iter().copied().map(Some).collect();
    for period in [14, 301] {
        let (actual, warmup) = Regression::Angle.dense(&x, period).unwrap();
        assert_eq!(warmup, period - 1);
        let mut expected = vec![None; period - 1];
        for start in (0..=x.len() - period).step_by(period.max(256)) {
            let end = (start + period.max(256) + period - 1).min(x.len());
            expected.extend(
                linearreg_angle(&data[start..end], period)
                    .into_iter()
                    .skip(period - 1),
            );
        }
        assert!(actual[period - 1..]
            .iter()
            .zip(&expected[period - 1..])
            .all(|(&a, b)| a.to_bits() == b.unwrap().to_bits()));
    }
}
composite_stream!(
    LinearregAngle,
    use super::super::linearreg::RollingFit;
    use crate::Regression;
    (data), (period: usize = 14 => DEFAULT_PERIOD), 1,
    { fit: RollingFit = RollingFit::default() },
    |s| {
        s.fit.update(data, s.period, Regression::Angle)
    }
);
