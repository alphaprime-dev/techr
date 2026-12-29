use crate::utils::{for_each_rolling_block, map_window_chunks};
type Line = Vec<Option<f64>>;

/// Bias-corrected excess kurtosis. Constant windows have no defined kurtosis.
pub fn kurtosis(data: &[Option<f64>], period: usize) -> Line {
    shape::<true>(data, period)
}
/// Adjusted Fisher-Pearson skewness, zero for constant windows.
pub fn skew(data: &[Option<f64>], period: usize) -> Line {
    shape::<false>(data, period)
}

fn shape<const KURT: bool>(data: &[Option<f64>], p: usize) -> Line {
    if p < 3 + usize::from(KURT) {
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
            |i| Some((1., data[i].filter(|x| x.is_finite())?, 0., 0., 0., 0.)),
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

/// Annualized Sharpe ratio using sample volatility and a per-bar risk-free rate.
pub fn sharpe(
    data: &[Option<f64>],
    period: usize,
    risk_free_rate: f64,
    annualization: f64,
) -> Line {
    ratio::<false>(data, period, risk_free_rate, annualization)
}
/// Annualized Sortino ratio using a per-bar minimum acceptable return.
pub fn sortino(data: &[Option<f64>], period: usize, mar: f64, annualization: f64) -> Line {
    ratio::<true>(data, period, mar, annualization)
}
fn ratio<const DOWN: bool>(data: &[Option<f64>], p: usize, target: f64, annual: f64) -> Line {
    let mut out = vec![None; data.len()];
    if p < 2 || p >= data.len() || !target.is_finite() || !annual.is_finite() || annual < 0. {
        return out;
    }
    let scale = annual.sqrt();
    for_each_rolling_block(
        data.len() - 1,
        p,
        |i| {
            let (prev, x) = (data[i]?, data[i + 1]?);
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
                out[i + 1] = Some(result)
            }
        },
    );
    out
}

/// Annualized Rogers-Satchell volatility from intrabar logarithmic returns.
pub fn rogerssatchell(
    o: &[Option<f64>],
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    annualization: f64,
) -> Line {
    let n = o.len();
    let mut out = vec![None; n];
    if [h.len(), l.len(), c.len()] != [n; 3]
        || !annualization.is_finite()
        || annualization < 0.
        || period == 0
        || period > n
    {
        return out;
    }
    let scale = annualization.sqrt();
    let mut terms = Vec::with_capacity(n);
    for i in 0..n {
        terms.push(
            o[i].zip(h[i])
                .zip(l[i].zip(c[i]))
                .and_then(|((a, x), (y, b))| {
                    if ![a, x, y, b].into_iter().all(f64::is_finite) {
                        return None;
                    }
                    Some(if a > 0. && x > 0. && y > 0. && b > 0. {
                        (x / b).ln() * (x / a).ln() + (y / b).ln() * (y / a).ln()
                    } else {
                        0.
                    })
                }),
        );
    }
    for_each_rolling_block(
        n,
        period,
        |i| terms[i],
        |x, y| x + y,
        |i, total| out[i] = Some(scale * (total / period as f64).max(0.).sqrt()),
    );
    out
}

/// Relative volatility index from Wilder-smoothed directional deviations.
pub fn rvi(data: &[Option<f64>], period: usize, stddev_period: usize) -> Line {
    let mut out = vec![None; data.len()];
    if period == 0 || stddev_period < 2 || period > data.len() || stddev_period > data.len() {
        return out;
    }
    let (mut up, mut down, mut count, mut last) = (0., 0., 0, 0);
    let beta = (period - 1) as f64 / period as f64;
    super::stddev::for_each_mean_stddev(data, stddev_period, |i, _, dev| {
        if i != last + 1 {
            up = 0.;
            down = 0.;
            count = 0;
        }
        last = i;
        let delta = data[i].unwrap() - data[i - 1].unwrap();
        let u = if delta > 0. { dev } else { 0. };
        let d = if delta < 0. { dev } else { 0. };
        count += 1;
        if count <= period {
            up += u;
            down += d;
            if count == period {
                up /= period as f64;
                down /= period as f64;
            }
        } else {
            up = beta.mul_add(up, (1. - beta) * u);
            down = beta.mul_add(down, (1. - beta) * d);
        }
        if count >= period {
            out[i] = Some(if up + down == 0. {
                50.
            } else {
                100. * (up / (up + down))
            });
        }
    });
    out
}

/// Refined relative volatility index averaging high and low volatility signals.
pub fn rvir(
    high: &[Option<f64>],
    low: &[Option<f64>],
    period: usize,
    stddev_period: usize,
) -> Line {
    if high.len() != low.len() {
        return vec![None; high.len()];
    }
    rvi(high, period, stddev_period)
        .into_iter()
        .zip(rvi(low, period, stddev_period))
        .map(|(a, b)| Some((a? + b?) / 2.))
        .collect()
}

/// Klinger volume oscillator and its exponential signal line.
pub fn kvo(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    v: &[Option<f64>],
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Line, Line) {
    let n = h.len();
    let (mut line, mut trigger) = (vec![None; n], vec![None; n]);
    let warmup = fast.max(slow).max(signal);
    if fast.min(slow).min(signal) < 2 || warmup >= n || [l.len(), c.len(), v.len()] != [n; 3] {
        return (line, trigger);
    }
    let [a, b, s] = [fast, slow, signal].map(|p| {
        let beta = (p - 1) as f64 / (p + 1) as f64;
        1. - (1. - beta)
    });
    let (mut run, mut prev, mut range, mut trend, mut cm) = (0, 0., 0., 1., 0.);
    let (mut short, mut long, mut avg) = (0., 0., 0.);
    for i in 0..n {
        let Some(((x, y), (z, volume))) =
            h[i].zip(l[i])
                .zip(c[i].zip(v[i]))
                .filter(|((x, y), (z, w))| {
                    x.is_finite() && y.is_finite() && z.is_finite() && w.is_finite()
                })
        else {
            run = 0;
            continue;
        };
        let hlc = x + y + z;
        let dm = x - y;
        if run == 0 {
            trend = 1.;
            cm = dm;
        } else {
            let direction = if hlc > prev {
                1.
            } else if hlc < prev {
                -1.
            } else {
                trend
            };
            cm = if trend != direction {
                range + dm
            } else {
                cm + dm
            };
            trend = direction;
            let force = if cm == 0. {
                0.
            } else {
                volume * (2. * (dm / cm) - 1.).abs() * 100. * trend
            };
            if run == 1 {
                short = force;
                long = force;
                avg = 0.;
            } else {
                short = a.mul_add(short, (1. - a) * force);
                long = b.mul_add(long, (1. - b) * force);
                avg = s.mul_add(avg, (1. - s) * (short - long));
            }
            if run >= warmup {
                line[i] = Some(short - long);
                trigger[i] = Some(avg);
            }
        }
        prev = hlc;
        range = dm;
        run += 1;
    }
    (line, trigger)
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[test]
    fn one_bar_rvi_tracks_the_current_direction() {
        let x = [1., 2., 1., 1.].map(Some);
        assert_eq!(rvi(&x, 1, 2), [None, Some(100.), Some(0.), Some(50.)]);
    }

    #[test]
    fn constant_prices_have_undefined_kurtosis() {
        assert_eq!(kurtosis(&[Some(7.); 4], 4), [None; 4]);
    }
    #[test]
    fn skew_is_zero_for_a_symmetric_window_after_a_gap() {
        assert_eq!(
            skew(&[None, Some(1.), Some(2.), Some(3.)], 3),
            [None, None, None, Some(0.)]
        );
    }
    #[test]
    fn sharpe_distinguishes_zero_excess_from_positive_constant_returns() {
        let x = [1., 1., 1., 2., 4.].map(Some);
        let result = sharpe(&x, 2, 0., 1.);
        assert_eq!(result[2], None);
        assert_eq!(result[4], Some(f64::INFINITY));
    }
    #[test]
    fn sortino_recovers_after_the_last_negative_return_expires() {
        let x = [2., 1., 2., 4.].map(Some);
        let result = sortino(&x, 2, 0., 1.);
        assert_eq!(result[..2], [None, None]);
        assert_eq!(result[2], Some(0.25 / 0.125_f64.sqrt()));
        assert_eq!(result[3], Some(f64::INFINITY));
    }
    #[test]
    fn rogers_satchell_assigns_zero_variance_to_nonpositive_prices() {
        let x = [Some(0.), Some(1.)];
        assert_eq!(rogerssatchell(&x, &x, &x, &x, 2, 1.), [None, Some(0.)]);
    }
    #[test]
    fn rvi_is_neutral_when_both_directional_deviations_vanish() {
        assert_eq!(rvi(&[Some(2.); 3], 2, 2), [None, None, Some(50.)]);
    }
    #[test]
    fn refined_rvi_waits_for_both_sides_after_a_gap() {
        let low = [Some(1.), None, Some(1.), Some(1.), Some(1.)];
        assert_eq!(
            rvir(&[Some(2.); 5], &low, 2, 2),
            [None, None, None, None, Some(50.)]
        );
    }
    #[test]
    fn klinger_waits_for_the_longest_period_even_with_zero_range() {
        let x = [Some(1.); 5];
        let (line, signal) = kvo(&x, &x, &x, &x, 2, 3, 4);
        assert_eq!(line, [None, None, None, None, Some(0.)]);
        assert_eq!(signal, line);
    }
}
