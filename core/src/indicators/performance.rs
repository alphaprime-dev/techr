use crate::utils::{finite_window, for_each_rolling_block, map_window_chunks, WindowValue};
type Line = Vec<Option<f64>>;

/// Bias-corrected excess kurtosis. Constant windows have no defined kurtosis.
pub fn kurtosis(data: &[Option<f64>], period: usize) -> Line {
    shape::<true, _>(data, period)
}
/// Adjusted Fisher-Pearson skewness, zero for constant windows.
pub fn skew(data: &[Option<f64>], period: usize) -> Line {
    shape::<false, _>(data, period)
}

/// Kurtosis on a contiguous series, preserving undefined windows.
pub fn kurtosis_dense(data: &[f64], period: usize) -> Line {
    shape::<true, _>(data, period)
}

/// Skewness on a contiguous series, restarting at non-finite values.
pub fn skew_dense(data: &[f64], period: usize) -> Line {
    shape::<false, _>(data, period)
}

fn shape<const KURT: bool, T: WindowValue>(data: &[T], p: usize) -> Line {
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

/// Annualized Sharpe ratio using sample volatility and a per-bar risk-free rate.
pub fn sharpe(
    data: &[Option<f64>],
    period: usize,
    risk_free_rate: f64,
    annualization: f64,
) -> Line {
    ratio::<false, _>(data, period, risk_free_rate, annualization)
}
/// Annualized Sortino ratio using a per-bar minimum acceptable return.
pub fn sortino(data: &[Option<f64>], period: usize, mar: f64, annualization: f64) -> Line {
    ratio::<true, _>(data, period, mar, annualization)
}

/// Sharpe ratio on contiguous prices with the same gap rules as [`sharpe`].
pub fn sharpe_dense(data: &[f64], period: usize, risk_free_rate: f64, annualization: f64) -> Line {
    ratio::<false, _>(data, period, risk_free_rate, annualization)
}
/// Sortino ratio on contiguous prices with the same gap rules as [`sortino`].
pub fn sortino_dense(data: &[f64], period: usize, mar: f64, annualization: f64) -> Line {
    ratio::<true, _>(data, period, mar, annualization)
}

fn ratio<const DOWN: bool, T: WindowValue>(data: &[T], p: usize, target: f64, annual: f64) -> Line {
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

/// Annualized Rogers-Satchell volatility from intrabar logarithmic returns.
pub fn rogerssatchell(
    o: &[Option<f64>],
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    annualization: f64,
) -> Line {
    rogers_impl(o, h, l, c, period, annualization)
}

/// Compute [`rogerssatchell`] on finite columns with an explicit warm-up length.
pub fn rogerssatchell_dense(
    o: &[f64],
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
    annualization: f64,
) -> Option<(Vec<f64>, usize)> {
    if !(1..=100_000).contains(&period)
        || !(0.0..=3e37).contains(&annualization)
        || !finite_window(&[o, h, l, c], period)
    {
        return None;
    }
    Some((rogers_impl(o, h, l, c, period, annualization), period - 1))
}

fn rogers_impl<T: WindowValue>(
    o: &[T],
    h: &[T],
    l: &[T],
    c: &[T],
    period: usize,
    annualization: f64,
) -> Vec<T> {
    let n = o.len();
    if [h.len(), l.len(), c.len()] != [n; 3]
        || !(1..=100_000).contains(&period)
        || !(0.0..=3e37).contains(&annualization)
    {
        return vec![T::default(); n];
    }
    let scale = annualization.sqrt();
    map_window_chunks(o, period, |offset, opens, out| {
        let terms: Vec<_> = opens
            .iter()
            .enumerate()
            .map(|(j, open)| {
                let i = offset + j;
                let (a, x, y, b) = (
                    open.finite()?,
                    h[i].finite()?,
                    l[i].finite()?,
                    c[i].finite()?,
                );
                Some(if a > 0. && x > 0. && y > 0. && b > 0. {
                    (x / b).ln() * (x / a).ln() + (y / b).ln() * (y / a).ln()
                } else {
                    0.
                })
            })
            .collect();
        for_each_rolling_block(
            terms.len(),
            period,
            |i| terms[i],
            |a, b| a + b,
            |i, total| {
                out[i + 1 - period] = T::from(scale * (total / period as f64).max(0.).sqrt())
            },
        );
    })
}

/// Relative volatility index from Wilder-smoothed directional deviations.
pub fn rvi(data: &[Option<f64>], period: usize, stddev_period: usize) -> Line {
    rvi_impl(data, period, stddev_period)
}

/// Compute [`rvi`] on finite prices and return its warm-up length.
pub fn rvi_dense(data: &[f64], period: usize, stddev_period: usize) -> Option<(Vec<f64>, usize)> {
    let warmup = rvi_warmup(&[data], period, stddev_period)?;
    Some((rvi_impl(data, period, stddev_period), warmup))
}
fn rvi_warmup(data: &[&[f64]], period: usize, stddev_period: usize) -> Option<usize> {
    if !(1..=100_000).contains(&period) || !(2..=100_000).contains(&stddev_period) {
        return None;
    }
    let warmup = period.checked_add(stddev_period - 2)?;
    finite_window(data, warmup.checked_add(1)?).then_some(warmup)
}

fn rvi_deviations<T: WindowValue>(data: &[T], stddev_period: usize) -> Vec<T> {
    // All windows in a block include its first window's last price. Center both
    // halves on it to retain small spreads and avoid subtracting expired outliers.
    let n = stddev_period as f64;
    map_window_chunks(data, stddev_period, |_, prices, out| {
        let mut suffixes = vec![(0., 0.); stddev_period];
        for (index, rows) in out.chunks_mut(stddev_period).enumerate() {
            let block = &prices[index * stddev_period..];
            let Some(base) = block[stddev_period - 1].finite() else {
                continue;
            };
            let (mut sum, mut squares) = (0., 0.);
            let mut start = 0;
            for j in (0..stddev_period - 1).rev() {
                let Some(price) = block[j].finite() else {
                    start = j + 1;
                    break;
                };
                let d = price - base;
                sum += d;
                squares += d * d;
                suffixes[j] = (sum, squares);
            }
            let (mut sum, mut squares) = (0., 0.);
            for (j, (slot, &price)) in rows.iter_mut().zip(&block[stddev_period - 1..]).enumerate()
            {
                let Some(price) = price.finite() else {
                    break;
                };
                let d = price - base;
                sum += d;
                squares += d * d;
                if j >= start {
                    let (a, b) = suffixes[j];
                    let s = sum + a;
                    *slot = T::from(((squares + b - s * s / n) / n).max(0.).sqrt());
                }
            }
        }
    })
}

fn rvi_impl<T: WindowValue>(data: &[T], period: usize, stddev_period: usize) -> Vec<T> {
    if !(1..=100_000).contains(&period)
        || !(2..=100_000).contains(&stddev_period)
        || period > data.len()
        || stddev_period > data.len()
    {
        return vec![T::default(); data.len()];
    }
    let mut out = rvi_deviations(data, stddev_period);
    let (mut up, mut down, mut count, mut last) = (0., 0., 0, 0);
    let beta = (period - 1) as f64 / period as f64;
    for (i, slot) in out.iter_mut().enumerate().skip(stddev_period - 1) {
        let Some(dev) = (*slot).into() else {
            continue;
        };
        if i != last + 1 {
            up = 0.;
            down = 0.;
            count = 0;
        }
        last = i;
        let delta = data[i].into().unwrap() - data[i - 1].into().unwrap();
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
            *slot = T::from(if up + down == 0. {
                50.
            } else {
                100. * (up / (up + down))
            });
        } else {
            *slot = T::default();
        }
    }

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
    rvir_impl(high, low, period, stddev_period)
}

/// Compute [`rvir`] on two finite price series and return its warm-up length.
pub fn rvir_dense(
    high: &[f64],
    low: &[f64],
    period: usize,
    stddev_period: usize,
) -> Option<(Vec<f64>, usize)> {
    let warmup = rvi_warmup(&[high, low], period, stddev_period)?;
    Some((rvir_impl(high, low, period, stddev_period), warmup))
}

fn rvir_impl<T: WindowValue>(high: &[T], low: &[T], period: usize, stddev_period: usize) -> Vec<T> {
    let compute = |data: &[T]| rvi_impl(data, period, stddev_period);
    #[cfg(feature = "parallel")]
    let (mut a, b) = if crate::utils::parallel_chunk_size(high.len(), 1).is_some() {
        rayon::join(|| compute(high), || compute(low))
    } else {
        (compute(high), compute(low))
    };
    #[cfg(not(feature = "parallel"))]
    let (mut a, b) = (compute(high), compute(low));
    for (x, y) in a.iter_mut().zip(b) {
        *x = match ((*x).into(), y.into()) {
            (Some(u), Some(v)) => T::from((u + v) / 2.),
            _ => T::default(),
        };
    }
    a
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
    kvo_impl(h, l, c, v, fast, slow, signal)
}

/// Compute [`kvo`] on finite columns, returning aligned values and their common warm-up length.
pub fn kvo_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    v: &[f64],
    fast: usize,
    slow: usize,
    signal: usize,
) -> Option<([Vec<f64>; 2], usize)> {
    if fast.min(slow).min(signal) < 2
        || fast.max(slow).max(signal) > 100_000
        || fast.max(slow).max(signal) >= h.len()
        || !finite_window(&[h, l, c, v], fast.max(slow).max(signal) + 1)
    {
        return None;
    }
    let values = kvo_impl(h, l, c, v, fast, slow, signal);
    Some(([values.0, values.1], fast.max(slow).max(signal)))
}

fn kvo_impl<T: WindowValue>(
    h: &[T],
    l: &[T],
    c: &[T],
    v: &[T],
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Vec<T>, Vec<T>) {
    let n = h.len();
    let (mut line, mut trigger) = (vec![T::default(); n], vec![T::default(); n]);
    let warmup = fast.max(slow).max(signal);
    if fast.min(slow).min(signal) < 2
        || fast.max(slow).max(signal) > 100_000
        || warmup >= n
        || [l.len(), c.len(), v.len()] != [n; 3]
    {
        return (line, trigger);
    }
    let [a, b, s] = [fast, slow, signal].map(|p| {
        let beta = (p - 1) as f64 / (p + 1) as f64;
        1. - (1. - beta)
    });
    let (mut run, mut prev, mut range, mut trend, mut cm) = (0, 0., 0., 1., 0.);
    let (mut short, mut long, mut avg) = (0., 0., 0.);
    for i in 0..n {
        let Some(((x, y), (z, volume))) = h[i]
            .finite()
            .zip(l[i].finite())
            .zip(c[i].finite().zip(v[i].finite()))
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
                line[i] = T::from(short - long);
                trigger[i] = T::from(avg);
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
    fn rvi_preserves_small_price_changes_on_a_large_base() {
        let prices: Vec<_> = (0..120)
            .map(|i| Some(100. + ((i * 17) % 23) as f64 * 1e-8))
            .collect();
        let centered: Vec<_> = prices.iter().map(|v| v.map(|p| p - 100.)).collect();
        assert_eq!(rvi(&prices, 14, 10), rvi(&centered, 14, 10));
    }

    #[test]
    fn rvi_recovers_after_a_gap_and_an_expired_outlier() {
        let mut prices = [1., 2., 3., 4., 0., 1e40, 1., 2., 1., 2., 3., 4.].map(Some);
        prices[4] = None;
        let result = rvi(&prices, 2, 3);
        assert_eq!(&result[4..8], &[None; 4]);
        assert_eq!(&result[5..], rvi(&prices[5..], 2, 3));
        assert_eq!(rvi(&prices, 1, 3)[8], Some(0.));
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
