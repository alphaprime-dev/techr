use crate::utils::{for_each_finite_run, for_each_rolling_block};

pub fn cg(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 {
        return out;
    }
    for_each_finite_run(data, period, |start, x| {
        for (i, w) in x.windows(period).enumerate() {
            let (mut weighted, mut sum) = (0.0, 0.0);
            for (j, &v) in w.iter().rev().enumerate() {
                sum += v;
                weighted += v * (j + 1) as f64;
            }
            out[start + i + period - 1] = Some(if sum == 0.0 {
                -(period as f64 + 1.0) / 2.0
            } else {
                -weighted / sum
            });
        }
    });
    out
}

/// Pearson correlation with time within each window.
pub fn cti(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 {
        return out;
    }
    let n = period as f64;
    let time_ss = n * (n * n - 1.0) / 12.0;
    for_each_rolling_block(
        data.len(),
        period,
        |i| Some((1.0, data[i].filter(|v| v.is_finite())?, 0.0, 0.0)),
        |(n, a, aa, at), (m, b, bb, bt)| {
            let d = b - a;
            (
                n + m,
                a + d * m / (n + m),
                aa + bb + d * d * n * m / (n + m),
                at + bt + d * n * m / 2.0,
            )
        },
        |i, (_, _, ss, cov)| {
            out[i] = Some(if ss == 0.0 {
                0.0
            } else {
                cov / (ss * time_ss).sqrt()
            })
        },
    );
    out
}

pub fn fosc(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut forecast = crate::tsf(data, period);
    for i in (1..data.len()).rev() {
        forecast[i] = forecast[i - 1]
            .zip(data[i].filter(|x| x.is_finite()))
            .map(|(f, x)| if x == 0.0 { 0.0 } else { 100.0 * (x - f) / x });
    }
    forecast
}

pub fn vhf(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 || period >= data.len() {
        return out;
    }
    for_each_rolling_block(
        data.len(),
        period,
        |i| {
            let x = data[i].filter(|v| v.is_finite())?;
            let prev = data[i.checked_sub(1)?].filter(|v| v.is_finite())?;
            Some((x, x, (x - prev).abs()))
        },
        |(a, b, c), (d, e, f)| (a.max(d), b.min(e), c + f),
        |i, (high, low, sum)| out[i] = Some(if sum == 0.0 { 0.0 } else { (high - low) / sum }),
    );
    out
}

pub fn coppock(
    data: &[Option<f64>],
    wma_period: usize,
    roc1_period: usize,
    roc2_period: usize,
) -> Vec<Option<f64>> {
    if wma_period == 0 || wma_period > data.len() {
        return vec![None; data.len()];
    }
    let mut sum = crate::rocp(data, roc1_period);
    for (a, b) in sum.iter_mut().zip(crate::rocp(data, roc2_period)) {
        *a = a.zip(b).map(|(x, y)| 100.0 * (x + y));
    }
    crate::wma(&sum, wma_period)
}

pub fn vidya(data: &[Option<f64>], period: usize, cmo_period: usize) -> Vec<Option<f64>> {
    if period == 1 && cmo_period >= 2 {
        return crate::ema(data, 1);
    }
    let mut out = vec![None; data.len()];
    if period == 0 || cmo_period < 2 || cmo_period >= data.len() {
        return out;
    }
    let alpha = 2.0 / (period as f64 + 1.0);
    for_each_finite_run(data, cmo_period + 1, |start, x| {
        let mut avg = x[0];
        let mut total = 0.0;
        let mut last_change = 0;
        for i in 1..x.len() {
            let change = (x[i] - x[i - 1]).abs();
            if change != 0.0 {
                last_change = i;
            }
            let base = i.saturating_sub(cmo_period);
            total += change;
            if last_change <= base {
                total = 0.0;
            }
            if total > 0.0 {
                let weight = alpha * ((x[i] - x[base]).abs() / total).min(1.0);
                avg += weight * (x[i] - avg);
            }
            if i >= cmo_period {
                out[start + i] = Some(avg);
                total -= (x[base + 1] - x[base]).abs();
            }
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oscillators_restart_after_gaps_and_preserve_flat_readings() {
        let x = [
            Some(1.0),
            Some(2.0),
            Some(4.0),
            None,
            Some(2.0),
            Some(2.0),
            Some(2.0),
        ];
        for (values, first, flat) in [
            (cg(&x, 3), -11.0 / 7.0, -2.0),
            (cti(&x, 3), 3.0_f64.sqrt() * 1.5 / 7.0_f64.sqrt(), 0.0),
            (fosc(&x, 2), 25.0, 0.0),
            (vhf(&x, 2), 2.0 / 3.0, 0.0),
            (coppock(&x, 1, 1, 2), 400.0, 0.0),
            (vidya(&x, 3, 2), 2.75, 2.0),
        ] {
            assert_eq!(&values[..2], &[None; 2]);
            assert!((values[2].unwrap() - first).abs() < 1e-10);
            assert_eq!(&values[3..6], &[None; 3]);
            assert_eq!(values[6], Some(flat));
        }
    }
}
