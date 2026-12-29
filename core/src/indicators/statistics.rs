use crate::utils::{for_each_rolling_block, map_window_chunks, WindowValue};

pub(super) fn shape<const KURT: bool, T: WindowValue>(data: &[T], p: usize) -> Vec<Option<f64>> {
    if p < 3 + usize::from(KURT) || p > if KURT { 10_000 } else { 100_000 } {
        return vec![None; data.len()];
    }
    let n = p as f64;
    let a = n * (n + 1.) / ((n - 1.) * (n - 2.) * (n - 3.));
    let b = 3. * (n - 1.).powi(2) / ((n - 2.) * (n - 3.));
    let scale = n * (n - 1.).sqrt() / (n - 2.);
    // Keep the origin inside each partial window so large expired outliers
    // cannot leave cancellation errors in the next window.
    map_window_chunks(data, p, |_, data, out| {
        for_each_rolling_block(
            data.len(),
            p,
            |i| {
                Some((
                    1.,
                    data[i].into().filter(|x| x.is_finite())?,
                    0.,
                    0.,
                    0.,
                    0.,
                ))
            },
            |(n, a, x, x2, x3, x4), (m, b, y, y2, y3, y4)| {
                let d = b - a;
                let d2 = d * d;
                (
                    n + m,
                    a,
                    x + y + m * d,
                    x2 + y2 + d * (2. * y + m * d),
                    x3 + y3 + d * (3. * y2 + d * (3. * y + m * d)),
                    if KURT {
                        x4 + y4 + 4. * d * y3 + d2 * (6. * y2 + d * (4. * y + m * d))
                    } else {
                        0.
                    },
                )
            },
            |i, (_, _, s, s2, s3, s4)| {
                let d = s / n;
                let m2 = s2 - d * s;
                out[i + 1 - p] = if m2 <= 0. {
                    (!KURT).then_some(0.)
                } else if KURT {
                    let m4 = s4 - 4. * d * s3 + d * d * (6. * s2 - 3. * d * s);
                    Some(a * (m4 / (m2 / (n - 1.)).powi(2)) - b)
                } else {
                    Some(scale * (s3 - d * (3. * s2 - 2. * d * s)) / (m2 * m2.sqrt()))
                };
            },
        );
    })
}

pub(super) fn ratio<const DOWN: bool, T: WindowValue>(
    data: &[T],
    p: usize,
    target: f64,
    annual: f64,
) -> Vec<Option<f64>> {
    if !(2..=100_000).contains(&p)
        || p >= data.len()
        || !(-3e37..=3e37).contains(&target)
        || !(0.0..=3e37).contains(&annual)
    {
        return vec![None; data.len()];
    }
    let scale = annual.sqrt();
    // Partition by return windows so merging stays aligned with the serial calculation.
    let mut out = vec![None; data.len()];
    crate::utils::fill_window_chunks(&data[1..], p, &mut out[1..], |offset, prices, rows| {
        for_each_rolling_block(
            prices.len(),
            p,
            |i| {
                let (prev, x) = (data[offset + i].into()?, prices[i].into()?);
                let r = if prev == 0. { 0. } else { (x - prev) / prev };
                (prev.is_finite() && x.is_finite()).then_some((
                    1.,
                    r,
                    if DOWN {
                        (r - target).min(0.).powi(2)
                    } else {
                        0.
                    },
                ))
            },
            |(n, a, s), (m, b, t)| {
                let d = b - a;
                (
                    n + m,
                    a + d * (m / (n + m)),
                    s + t + if DOWN { 0. } else { d * d * (n * m / (n + m)) },
                )
            },
            |i, (n, mean, m2): (f64, f64, f64)| {
                let std = (m2 / if DOWN { n } else { n - 1. }).sqrt();
                let result = scale * ((mean - target) / std);
                if !result.is_nan() {
                    rows[i + 1 - p] = Some(result)
                }
            },
        );
    });
    out
}

#[cfg(test)]
mod tests {
    use super::super::{rogerssatchell, sharpe, sortino};
    #[test]
    fn zero_annualization_scales_defined_ratios_and_volatility_to_zero() {
        let x = [1., 2., 1., 2.].map(Some);
        let expected = [None, None, Some(0.), Some(0.)];
        assert_eq!(sharpe(&x, 2, 0., 0.), expected);
        assert_eq!(sortino(&x, 2, 0., 0.), expected);
        assert_eq!(
            rogerssatchell(&x, &[Some(3.); 4], &[Some(0.5); 4], &x, 2, 0.),
            [None, Some(0.), Some(0.), Some(0.)]
        );
    }
}
