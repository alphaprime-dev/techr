use crate::utils::{finite_window, WindowValue};

/// Klinger volume oscillator and its exponential signal line.
pub fn kvo(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    v: &[Option<f64>],
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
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
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l, c, v] = ["h", "l", "c", "v"].map(|field| load_data_nullable(&path, field));
            let (kvo, kvosignal) = kvo(&h, &l, &c, &v, 34, 55, 13);
            assert_indicator("kvo_kvo", symbol, &kvo);
            assert_indicator("kvo_kvosignal", symbol, &kvosignal);
        }
    }

    #[test]
    fn klinger_waits_for_the_longest_period_even_with_zero_range() {
        let x = [Some(1.); 5];
        let (line, signal) = kvo(&x, &x, &x, &x, 2, 3, 4);
        assert_eq!(line, [None, None, None, None, Some(0.)]);
        assert_eq!(signal, line);
    }
}
