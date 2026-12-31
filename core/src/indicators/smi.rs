use super::momentum::{extrema, runs, Average};
use crate::utils::{finite_window, WindowValue};

/// Stochastic momentum index and its exponential signal line.
pub fn smi(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    smi_impl(h, l, c, period, fast, slow, signal)
}

/// Return [`smi`] values and their warm-up length, or `None` to use the nullable path.
pub fn smi_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
    fast: usize,
    slow: usize,
    signal: usize,
) -> Option<([Vec<f64>; 2], usize)> {
    if ![period, fast, slow, signal]
        .iter()
        .all(|v| (2..=100_000).contains(v))
    {
        return None;
    }
    let warmup = (period - 1)
        .checked_add(fast - 1)?
        .checked_add(slow - 1)?
        .checked_add(signal - 1)?;
    if !finite_window(&[h, l, c], warmup.checked_add(1)?) {
        return None;
    }
    let values = smi_impl(h, l, c, period, fast, slow, signal);
    Some(([values.0, values.1], warmup))
}

fn smi_impl<T: WindowValue>(
    h: &[T],
    l: &[T],
    c: &[T],
    period: usize,
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Vec<T>, Vec<T>) {
    let mut line = vec![T::default(); h.len()];
    let mut signals = vec![T::default(); h.len()];
    if ![period, fast, slow, signal]
        .iter()
        .all(|v| (2..=100_000).contains(v))
    {
        return (line, signals);
    }
    runs([h, l, c], |r| {
        let mut a = Average::new(slow);
        let mut b = Average::new(slow);
        let mut d = Average::new(fast);
        let mut e = Average::new(fast);
        let mut s = Average::new(signal);
        extrema(h, l, r, period, |i, hi, lo| {
            let num = a
                .update(c[i].into().unwrap() - 0.5 * (hi + lo))
                .and_then(|x| d.update(x));
            let den = b.update(hi - lo).and_then(|x| e.update(x));
            if let (Some(x), Some(y)) = (num, den) {
                // A long flat run can leave only subnormal EMA rounding noise.
                let half_range = 0.5 * y;
                let value = if half_range >= f64::MIN_POSITIVE {
                    100. * x / half_range
                } else {
                    0.
                };
                if let Some(v) = s.update(value) {
                    line[i] = T::from(value);
                    signals[i] = T::from(v);
                }
            }
        });
    });
    (line, signals)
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
            let (smi, smisignal) = smi(&h, &l, &c, 13, 2, 25, 9);
            assert_indicator("smi_smi", symbol, &smi);
            assert_indicator("smi_smisignal", symbol, &smisignal);
        }
    }

    #[test]
    fn smi_discards_subnormal_ranges_after_a_long_flat_run() {
        let mut prices = vec![Some(110.); 12_000];
        prices[..100].fill(Some(100.));
        let (line, signal) = smi(&prices, &prices, &prices, 13, 2, 25, 9);
        assert!((line[110].unwrap() - 100.).abs() < 1e-12);
        assert_eq!(line[11_999], Some(0.));
        assert!(signal[11_999].unwrap().abs() < 1e-12);
    }

    super::super::momentum::flat_after_gap!(
        smi_is_zero_after_a_flat_window_and_signal,
        5,
        0.,
        |x| smi(&x, &x, &x, 3, 2, 2, 2).0
    );
}

composite_stream!(
    Smi,
    use super::super::momentum::RangeWindow;
    use super::super::momentum::Average;
    (high, low, close),
    (period: usize = 13 => DEFAULT_PERIOD,
     fast_period: usize = 2 => DEFAULT_FAST_PERIOD,
     slow_period: usize = 25 => DEFAULT_SLOW_PERIOD,
     signal_period: usize = 9 => DEFAULT_SIGNAL_PERIOD), 2,
    {
        window: RangeWindow = RangeWindow::default(),
        num: Average = Average::new(slow_period),
        den: Average = Average::new(slow_period),
        num_fast: Average = Average::new(fast_period),
        den_fast: Average = Average::new(fast_period),
        signal: Average = Average::new(signal_period),
    },
    |s| {
        let (Some(high), Some(low), Some(close)) = (
            high.filter(|x| x.is_finite()),
            low.filter(|x| x.is_finite()),
            close.filter(|x| x.is_finite()),
        ) else {
            s.reset();
            return (None, None);
        };
        if !([s.period, s.fast_period, s.slow_period, s.signal_period]
            .iter()
            .all(|n| (2..=100_000).contains(n)))
        {
            return (None, None);
        }

        let Some((hi, lo)) = s.window.update(high, low, s.period) else {
            return (None, None);
        };
        let num = s
            .num
            .update(close - 0.5 * (hi + lo))
            .and_then(|v| s.num_fast.update(v));
        let den = s.den.update(hi - lo).and_then(|v| s.den_fast.update(v));
        let Some((x, y)) = num.zip(den) else {
            return (None, None);
        };
        let half = 0.5 * y;
        let value = if half >= f64::MIN_POSITIVE {
            100. * x / half
        } else {
            0.
        };
        let Some(signal) = s.signal.update(value) else {
            return (None, None);
        };
        (Some(value), Some(signal))
    }
);
