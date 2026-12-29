use crate::utils::for_each_rolling_block;
type Line = Vec<Option<f64>>;

pub(super) fn runs<const N: usize>(
    inputs: [&[Option<f64>]; N],
    min: usize,
    mut visit: impl FnMut(usize, &[[f64; N]]),
) {
    let len = inputs[0].len();
    if len < min || inputs.iter().any(|s| s.len() != len) {
        return;
    }
    let mut values = Vec::with_capacity(len);
    for i in 0..len {
        let row = inputs.map(|s| s[i].unwrap_or(f64::NAN));
        if row.iter().all(|v| v.is_finite()) {
            values.push(row);
        } else {
            if values.len() >= min {
                visit(i - values.len(), &values);
            }
            values.clear();
        }
    }
    if values.len() >= min {
        visit(len - values.len(), &values);
    }
}

/// Signed extended parabolic SAR. Each side specifies initial, step and maximum acceleration.
pub fn sarext(
    high: &[Option<f64>],
    low: &[Option<f64>],
    start_value: f64,
    offset: f64,
    long: [f64; 3],
    short: [f64; 3],
) -> Line {
    let mut out = vec![None; high.len()];
    if !start_value.is_finite()
        || long
            .into_iter()
            .chain(short)
            .chain([offset])
            .any(|v| v < 0. || !v.is_finite())
    {
        return out;
    }
    runs([high, low], 2, |start, x| {
        let mut up = if start_value == 0. {
            x[0][1] - x[1][1] <= (x[1][0] - x[0][0]).max(0.)
        } else {
            start_value > 0.
        };
        let mut ep = x[1][usize::from(!up)];
        let mut sar = if start_value == 0. {
            x[0][usize::from(up)]
        } else {
            start_value.abs()
        };
        let params = [short, long];
        let mut acc = params[up as usize][0].min(params[up as usize][2]);
        let mut prev = x[1];
        for (i, &[h, l]) in x.iter().enumerate().skip(1) {
            let hi = h.max(prev[0]);
            let lo = l.min(prev[1]);
            let flip = if up { l <= sar } else { h >= sar };
            if flip {
                up = !up;
            }
            let [initial, step, max] = params[up as usize];
            if flip {
                sar = if up { ep.min(lo) } else { ep.max(hi) };
                sar += sar * if up { -offset } else { offset };
                ep = if up { h } else { l };
                acc = initial.min(max);
            } else if (up && h > ep) || (!up && l < ep) {
                ep = if up { h } else { l };
                acc = (acc + step).min(max);
            }
            out[start + i] = Some(if up { sar } else { -sar });
            sar = acc.mul_add(ep - sar, sar);
            sar = if up { sar.min(lo) } else { sar.max(hi) };
            prev = [h, l];
        }
    });
    out
}

/// Current ZigZag pivot, direction and absolute pivot row index.
pub fn zigzag(
    high: &[Option<f64>],
    low: &[Option<f64>],
    sensitivity: f64,
    min_trend_length: usize,
) -> (Line, Line, Line) {
    let mut pivots = vec![None; high.len()];
    let mut trends = pivots.clone();
    let mut indices = pivots.clone();
    if (0.0..=100.).contains(&sensitivity) && (1..=100000).contains(&min_trend_length) {
        runs([high, low], min_trend_length + 1, |start, x| {
            let (mut up, mut pivot, mut index) = (false, x[0][1], 0);
            let fraction = sensitivity / 100.;
            for (i, &[h, l]) in x.iter().enumerate().skip(1) {
                let flip = i - index >= min_trend_length
                    && if up {
                        l <= pivot * (1. - fraction)
                    } else {
                        h >= pivot * (1. + fraction)
                    };
                if flip {
                    up = !up;
                }
                if flip || if up { h >= pivot } else { l <= pivot } {
                    pivot = if up { h } else { l };
                    index = i;
                }
                if i >= min_trend_length {
                    pivots[start + i] = Some(pivot);
                    trends[start + i] = Some(if up { 1. } else { -1. });
                    indices[start + i] = Some((start + index) as f64);
                }
            }
        });
    }
    (pivots, trends, indices)
}

/// Fractal adaptive moving average of the midpoint over an even period.
pub fn frama(high: &[Option<f64>], low: &[Option<f64>], period: usize) -> Line {
    let mut out = vec![None; high.len()];
    if !period.is_multiple_of(2) || !(2..=100000).contains(&period) {
        return out;
    }
    runs([high, low], period + 1, |start, x| {
        let half = period / 2;
        let mut history = vec![[0.; 2]; half];
        let mut avg = (x[period - 1][0] + x[period - 1][1]) / 2.;
        for_each_rolling_block(
            x.len(),
            half,
            |i| Some(x[i]),
            |a, b| [a[0].max(b[0]), a[1].min(b[1])],
            |i, [h, l]| {
                let [ph, pl] = std::mem::replace(&mut history[i % half], [h, l]);
                if i < period {
                    return;
                }
                let (a, b, r) = (h - l, ph - pl, h.max(ph) - l.min(pl));
                let price = (x[i][0] + x[i][1]) / 2.;
                avg = if a > 0. && b > 0. && a + b > r {
                    let alpha = (-4.6 / std::f64::consts::LN_2 * ((a + b) / r).ln()).exp();
                    (1. - alpha).mul_add(avg, alpha * price)
                } else {
                    price
                };
                out[start + i] = Some(avg);
            },
        );
    });
    out
}

/// Williams Alligator jaw, teeth and lips in calculation order, before chart shifts.
pub fn alligator(
    high: &[Option<f64>],
    low: &[Option<f64>],
    periods: [usize; 3],
) -> (Line, Line, Line) {
    let mut jaw = vec![None; high.len()];
    let mut teeth = jaw.clone();
    let mut lips = jaw.clone();
    if periods.iter().all(|p| (1..=100000).contains(p)) {
        let len = *periods.iter().max().unwrap();
        runs([high, low], len, |start, x| {
            let [a, b, c] = averages(x, len - 1, periods, [0; 3]);
            for (j, ((u, v), w)) in a.zip(b).zip(c).enumerate() {
                let i = start + len - 1 + j;
                jaw[i] = Some(u);
                teeth[i] = Some(v);
                lips[i] = Some(w);
            }
        });
    }
    (jaw, teeth, lips)
}

/// Gator upper and lower histogram distances for displaced Alligator lines.
pub fn gator(
    high: &[Option<f64>],
    low: &[Option<f64>],
    periods: [usize; 3],
    shifts: [usize; 3],
) -> (Line, Line) {
    let mut top = vec![None; high.len()];
    let mut bottom = top.clone();
    if periods.iter().all(|p| (1..=100000).contains(p)) && shifts.iter().all(|&s| s <= 100000) {
        let [j, t, l] = shifts;
        let back = [
            j.saturating_sub(t),
            t.saturating_sub(j),
            t.saturating_sub(l),
            l.saturating_sub(t),
        ];
        let [a, b, c] = periods;
        let ps = [a, b, b, c];
        let len = ps.iter().zip(back).map(|(p, b)| p + b).max().unwrap();
        runs([high, low], len, |start, x| {
            let [a, b, c, d] = averages(x, len - 1, ps, back);
            for (j, ((u, v), (w, z))) in a.zip(b).zip(c.zip(d)).enumerate() {
                let i = start + len - 1 + j;
                top[i] = Some((u - v).abs());
                bottom[i] = Some(-(w - z).abs());
            }
        });
    }
    (top, bottom)
}

fn averages<const N: usize>(
    x: &[[f64; 2]],
    first: usize,
    periods: [usize; N],
    lags: [usize; N],
) -> [impl Iterator<Item = f64> + '_; N] {
    std::array::from_fn(|k| {
        let n = periods[k];
        let i = first - lags[k];
        let mid = |[h, l]: &[f64; 2]| (h + l) * 0.5;
        let mut avg = x[i + 1 - n..=i].iter().map(mid).sum::<f64>() / n as f64;
        let beta = (n - 1) as f64 / n as f64;
        std::iter::once(avg).chain(x[i + 1..x.len() - lags[k]].iter().map(move |v| {
            avg = beta.mul_add(avg, (1. - beta) * mid(v));
            avg
        }))
    })
}
