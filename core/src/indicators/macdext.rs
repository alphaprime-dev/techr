use super::momentum::{runs, write_macd};
use super::MaType;
use crate::utils::{finite_window, WindowValue};

type Lines<T> = (Vec<T>, Vec<T>, Vec<T>);

fn simple(types: [MaType; 3]) -> bool {
    types
        .iter()
        .all(|t| matches!(t, MaType::Sma | MaType::Default))
}

fn valid(fast: usize, slow: usize, signal: usize) -> bool {
    fast.min(slow) >= 2 && signal != 0 && fast.max(slow).max(signal) <= 10000
}

/// MACD with independently selectable moving averages for both legs and signal.
pub fn macdext(
    c: &[Option<f64>],
    fast: usize,
    fast_type: MaType,
    slow: usize,
    slow_type: MaType,
    signal: usize,
    signal_type: MaType,
) -> Lines<Option<f64>> {
    let mut out = blank(c.len());
    if !valid(fast, slow, signal) {
        return out;
    }
    let (a, ma, b, mb) = if fast > slow {
        (slow, slow_type, fast, fast_type)
    } else {
        (fast, fast_type, slow, slow_type)
    };
    runs([c], |r| {
        let data = &c[r.clone()];
        if simple([ma, mb, signal_type]) {
            simple_macd(data, a, b, signal, &mut out, r.start);
            return;
        }
        let start = ma.lookback(a).max(mb.lookback(b));
        if start >= data.len() {
            return;
        }
        let (mut x, left) = ma.aligned(data, a, start);
        let (y, right) = mb.aligned(data, b, start);
        let line = &mut x[start - left..];
        for (u, v) in line.iter_mut().zip(&y[start - right..]) {
            *u = u.zip(*v).map(|(u, v)| u - v);
        }
        let signals = signal_type.smooth(line, signal);
        for (i, (&u, v)) in line.iter().zip(signals).enumerate() {
            if let (Some(u), Some(v)) = (u, v) {
                write_macd(&mut out, r.start + start + i, u, v);
            }
        }
    });
    out
}

/// Return the three MACD lines and warm-up length for finite SMA inputs.
/// Other smoothing modes and gaps use the nullable implementation.
pub fn macdext_dense(
    c: &[f64],
    fast: usize,
    fast_type: MaType,
    slow: usize,
    slow_type: MaType,
    signal: usize,
    signal_type: MaType,
) -> Option<([Vec<f64>; 3], usize)> {
    if !valid(fast, slow, signal) || !simple([fast_type, slow_type, signal_type]) {
        return None;
    }
    let warmup = fast.max(slow) + signal - 2;
    if !finite_window(&[c], warmup + 1) {
        return None;
    }
    let mut out = (vec![0.; c.len()], vec![0.; c.len()], vec![0.; c.len()]);
    simple_macd(c, fast.min(slow), fast.max(slow), signal, &mut out, 0);
    Some(([out.0, out.1, out.2], warmup))
}

fn simple_macd<T: WindowValue>(
    data: &[T],
    fast: usize,
    slow: usize,
    signal: usize,
    out: &mut Lines<T>,
    offset: usize,
) {
    let warmup = slow + signal - 2;
    if data.len() <= warmup {
        return;
    }
    let price = |v: &T| (*v).into().unwrap();
    let mut short = data[slow - fast..slow - 1].iter().map(price).sum::<f64>();
    let mut long = data[..slow - 1].iter().map(price).sum::<f64>();
    let mut total = 0.;
    for i in slow - 1..data.len() {
        let current = price(&data[i]);
        short += current;
        long += current;
        let line = short / fast as f64 - long / slow as f64;
        short = crate::utils::drop_term(short, data[i + 1 - fast].into().unwrap(), || {
            data[i + 2 - fast..=i].iter().map(price)
        });
        long = crate::utils::drop_term(long, data[i + 1 - slow].into().unwrap(), || {
            data[i + 2 - slow..=i].iter().map(price)
        });
        total += line;
        let j = offset + i;
        out.0[j] = T::from(line);
        if i >= warmup {
            let avg = total / signal as f64;
            out.1[j] = T::from(avg);
            out.2[j] = T::from(line - avg);
            total = crate::utils::drop_term(total, out.0[j + 1 - signal].into().unwrap(), || {
                out.0[j + 2 - signal..=j].iter().map(price)
            });
        }
    }
    out.0[offset + slow - 1..offset + warmup].fill(T::default());
}

fn blank(n: usize) -> Lines<Option<f64>> {
    (vec![None; n], vec![None; n], vec![None; n])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn weighted_legs_converge_to_zero_when_prices_flatten() {
        use MaType::{Hma, Sma, Wma};
        let mut prices: Vec<_> = (0..60).map(|i| Some(1e9 + (i % 7) as f64 * 0.1)).collect();
        prices.resize(150, Some(1e9));
        for (kind, fast, slow) in [(Wma, 17, 30), (Hma, 20, 36)] {
            let (line, signal, hist) = macdext(&prices, fast, kind, slow, kind, 2, Sma);
            let mut state = stream::Macdext::new(fast, kind, slow, kind, 2, Sma);
            state.initialize(&prices[..149]);
            let expected = (line[149], signal[149], hist[149]);
            assert_eq!(expected, (Some(0.), Some(0.), Some(0.)));
            assert_eq!(state.preview(1e9), expected);
            assert_eq!(state.commit(1e9), expected);
        }
    }

    #[test]
    fn recovers_after_dominant_value_expires() {
        let x = [1e20, 1., 1., 1., 1., 1.].map(Some);
        for signal in [1, 2] {
            let (line, avg, hist) =
                macdext(&x, 2, MaType::Sma, 3, MaType::Sma, signal, MaType::Sma);
            for values in [line, avg, hist] {
                assert!(values[2 + signal..].iter().all(|&v| v == Some(0.)));
            }
        }
    }

    #[test]
    fn successive_drops_do_not_amplify_residuals() {
        let x = [1e20, 1e16, 1e12, 1e8, 1e4, 1., 1., 1., 1.];
        let (lines, _) = macdext_dense(&x, 2, MaType::Sma, 3, MaType::Sma, 2, MaType::Sma).unwrap();
        for line in lines {
            assert_eq!(line[8], 0.);
        }
    }

    #[test]
    fn dense_swaps_periods_and_falls_back_on_missing_values() {
        let x = [1e20, 1., 1., 1., 1.];
        let dense = |x: &[f64]| macdext_dense(x, 3, MaType::Sma, 2, MaType::Sma, 1, MaType::Sma);
        let (lines, warmup) = dense(&x).unwrap();
        assert_eq!(warmup, 2);
        for line in lines {
            assert_eq!(line[3..], [0., 0.]);
        }
        assert!(dense(&[1., 2., f64::NAN]).is_none());
    }

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let c = load_data_nullable(&path, "c");
            let (macd, macdsignal, macdhist) =
                macdext(&c, 12, MaType::Sma, 26, MaType::Sma, 9, MaType::Sma);
            assert_indicator("macdext_macd", symbol, &macd);
            assert_indicator("macdext_macdsignal", symbol, &macdsignal);
            assert_indicator("macdext_macdhist", symbol, &macdhist);
        }
    }

    #[test]
    fn seeds_the_shorter_ema_at_the_common_output() {
        let close = [1., 2., 8., 10., 6.].map(Some);
        let (line, signal, histogram) =
            macdext(&close, 2, MaType::Ema, 4, MaType::Sma, 2, MaType::Sma);
        assert_eq!(line, [None, None, None, None, Some(0.5)]);
        assert_eq!(signal[4], Some(2.125));
        assert_eq!(histogram[4], Some(-1.625));
    }

    super::super::momentum::flat_after_gap!(macdext_waits_for_the_selected_signal, 4, 0., |x| {
        macdext(&x, 2, MaType::Sma, 4, MaType::Ema, 2, MaType::Sma).0
    });
}

#[derive(Clone)]
struct Leg {
    offset: usize,
    first: usize,
    average: super::momentum::MovingMean,
}
impl Leg {
    fn new(period: usize, kind: MaType, other: usize, other_kind: MaType, signal: MaType) -> Self {
        let (offset, first) = if valid(period, other, 1) {
            let lookback = kind.lookback(period);
            let first = lookback.max(other_kind.lookback(other));
            (first - lookback, first)
        } else {
            (0, 0)
        };
        Self {
            offset,
            first,
            ..Self::signal(period, kind, other_kind, signal)
        }
    }
    fn signal(period: usize, kind: MaType, a: MaType, b: MaType) -> Self {
        Self {
            offset: 0,
            first: 0,
            average: super::momentum::MovingMean::new(period, kind, simple([kind, a, b])),
        }
    }
    fn update(&mut self, i: usize, value: f64) -> Option<f64> {
        if i < self.offset {
            return None;
        }
        self.average.update(value).filter(|_| i >= self.first)
    }
}

composite_stream!(
    Macdext, batch macdext;
    use crate::MaType;
    (close),
    (fast_period: usize = 12 => DEFAULT_FAST_PERIOD,
     fast_ma_type: MaType = MaType::Sma => DEFAULT_FAST_MA_TYPE,
     slow_period: usize = 26 => DEFAULT_SLOW_PERIOD,
     slow_ma_type: MaType = MaType::Sma => DEFAULT_SLOW_MA_TYPE,
     signal_period: usize = 9 => DEFAULT_SIGNAL_PERIOD,
     signal_ma_type: MaType = MaType::Sma => DEFAULT_SIGNAL_MA_TYPE), 3,
    {
        count: usize = 0,
        fast: super::Leg = super::Leg::new(fast_period, fast_ma_type, slow_period, slow_ma_type, signal_ma_type),
        slow: super::Leg = super::Leg::new(slow_period, slow_ma_type, fast_period, fast_ma_type, signal_ma_type),
        signal: super::Leg = super::Leg::signal(signal_period, signal_ma_type, fast_ma_type, slow_ma_type),
    },
    |s| {
        let Some(close) = close.filter(|x| x.is_finite()) else {
            s.reset();
            return (None, None, None);
        };
        if !super::valid(s.fast_period, s.slow_period, s.signal_period) {
            return (None, None, None);
        }

        let a = s.fast.update(s.count, close);
        let b = s.slow.update(s.count, close);
        s.count += 1;
        let Some((x, y)) = a.zip(b) else {
            return (None, None, None);
        };
        let line = if s.fast_period > s.slow_period {
            y - x
        } else {
            x - y
        };
        let Some(signal) = s.signal.update(s.count, line) else {
            return (None, None, None);
        };
        (Some(line), Some(signal), Some(line - signal))
    }
);
