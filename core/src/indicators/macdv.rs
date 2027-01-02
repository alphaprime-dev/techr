use super::momentum::{runs, seed, write_macd, Average};
use super::Series;
use crate::utils::{finite_window, WindowValue};

/// Volatility-normalized MACD, its signal and histogram.
pub fn macdv(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Series, Series, Series) {
    macdv_impl(h, l, c, fast, slow, signal)
}

/// Return [`macdv`] values and their warm-up length, or `None` to use the nullable path.
pub fn macdv_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    fast: usize,
    slow: usize,
    signal: usize,
) -> Option<([Vec<f64>; 3], usize)> {
    if fast.min(slow) < 2 || fast.max(slow) > 100_000 || !(1..=100_000).contains(&signal) {
        return None;
    }
    let warmup = fast.max(slow).checked_add(signal - 1)?;
    if !finite_window(&[h, l, c], warmup.checked_add(1)?) {
        return None;
    }
    let values = macdv_impl(h, l, c, fast, slow, signal);
    Some(([values.0, values.1, values.2], warmup))
}

fn macdv_impl<T: WindowValue>(
    h: &[T],
    l: &[T],
    c: &[T],
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Vec<T>, Vec<T>, Vec<T>) {
    let mut out = (
        vec![T::default(); c.len()],
        vec![T::default(); c.len()],
        vec![T::default(); c.len()],
    );
    let (fast, slow) = (fast.min(slow), fast.max(slow));
    if fast < 2 || slow > 100_000 || !(1..=100_000).contains(&signal) || slow >= c.len() {
        return out;
    }
    let beta = |p: usize| (p as f64 - 1.) / (p as f64 + 1.);
    let (a, b, w) = (beta(fast), beta(slow), 1. - 1. / slow as f64);
    runs([h, l, c], |r| {
        if r.len() <= slow {
            return;
        }
        let start = r.start + slow;
        let mut x = seed(&c[start + 1 - fast..=start]);
        let mut y = seed(&c[r.start + 1..=start]);
        let tr = |i: usize| {
            let hi = h[i].into().unwrap();
            let lo = l[i].into().unwrap();
            let prev = c[i - 1].into().unwrap();
            (hi - lo).max((hi - prev).abs()).max((lo - prev).abs())
        };
        let mut atr = (r.start + 1..=start).map(tr).sum::<f64>() / slow as f64;
        let mut avg = Average::new(signal);
        for (i, price) in c.iter().enumerate().take(r.end).skip(start) {
            if i > start {
                let close = (*price).into().unwrap();
                x = a.mul_add(x, (1. - a) * close);
                y = b.mul_add(y, (1. - b) * close);
                atr = w.mul_add(atr, (1. - w) * tr(i));
            }
            let eps = 1e-14 * x.abs().max(y.abs()) * (slow + 1) as f64;
            let value = if (x - y).abs() > eps && atr > eps && atr >= f64::MIN_POSITIVE {
                (x - y) / atr * 100.
            } else {
                0.
            };
            if let Some(s) = avg.update(value) {
                write_macd(&mut out, i, value, s);
            }
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l, c] = ["h", "l", "c"].map(|field| load_data_nullable(&path, field));
            let (macdv, macdvsignal, macdvhist) = macdv(&h, &l, &c, 12, 26, 9);
            assert_indicator("macdv_macdv", symbol, &macdv);
            assert_indicator("macdv_macdvsignal", symbol, &macdvsignal);
            assert_indicator("macdv_macdvhist", symbol, &macdvhist);
        }
    }

    super::super::momentum::flat_after_gap!(
        macdv_has_zero_histogram_on_zero_volatility,
        5,
        0.,
        |x| { macdv(&x, &x, &x, 2, 4, 2).2 }
    );
}

composite_stream!(
    Macdv,
    use super::super::momentum::Average;
    (high, low, close),
    (fast_period: usize = 12 => DEFAULT_FAST_PERIOD,
     slow_period: usize = 26 => DEFAULT_SLOW_PERIOD,
     signal_period: usize = 9 => DEFAULT_SIGNAL_PERIOD), 3,
    {
        prev: Option<f64> = None,
        count: usize = 0,
        short: Average = Average::new(fast_period.min(slow_period)),
        long: Average = Average::new(fast_period.max(slow_period)),
        atr: Average = Average::wilder(fast_period.max(slow_period)),
        signal: Average = Average::new(signal_period),
    },
    |s| {
        let (Some(high), Some(low), Some(close)) = (
            high.filter(|x| x.is_finite()),
            low.filter(|x| x.is_finite()),
            close.filter(|x| x.is_finite()),
        ) else {
            s.reset();
            return (None, None, None);
        };
        if !(s.fast_period.min(s.slow_period) >= 2
            && s.fast_period.max(s.slow_period) <= 100_000
            && (1..=100_000).contains(&s.signal_period))
        {
            return (None, None, None);
        }

        let Some(prev) = s.prev.replace(close) else {
            return (None, None, None);
        };
        let (fast, slow) = (
            s.fast_period.min(s.slow_period),
            s.fast_period.max(s.slow_period),
        );
        s.count += 1;
        let tr = (high - low)
            .max((high - prev).abs())
            .max((low - prev).abs());
        let atr = s.atr.update(tr);
        let y = s.long.update(close);
        if s.count <= slow - fast {
            return (None, None, None);
        }
        let x = s.short.update(close);
        let (Some(x), Some(y), Some(atr)) = (x, y, atr) else {
            return (None, None, None);
        };
        let eps = 1e-14 * x.abs().max(y.abs()) * (slow + 1) as f64;
        let line = if (x - y).abs() > eps && atr > eps && atr >= f64::MIN_POSITIVE {
            (x - y) / atr * 100.
        } else {
            0.
        };
        let Some(signal) = s.signal.update(line) else {
            return (None, None, None);
        };
        (Some(line), Some(signal), Some(line - signal))
    }
);
