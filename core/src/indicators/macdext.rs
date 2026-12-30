use super::momentum::{runs, write_macd};
use super::MaType;

/// MACD with independently selectable moving averages for both legs and signal.
pub fn macdext(
    c: &[Option<f64>],
    fast: usize,
    fast_type: MaType,
    slow: usize,
    slow_type: MaType,
    signal: usize,
    signal_type: MaType,
) -> (Vec<Option<f64>>, Vec<Option<f64>>, Vec<Option<f64>>) {
    let mut out = blank(c.len());
    if fast.min(slow) < 2 || signal == 0 || fast.max(slow).max(signal) > 10000 {
        return out;
    }
    let (a, ma, b, mb) = if fast > slow {
        (slow, slow_type, fast, fast_type)
    } else {
        (fast, fast_type, slow, slow_type)
    };
    runs([c], |r| {
        let data = &c[r.clone()];
        if [ma, mb, signal_type]
            .iter()
            .all(|t| matches!(t, MaType::Sma | MaType::Default))
        {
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

fn simple_macd(
    data: &[Option<f64>],
    fast: usize,
    slow: usize,
    signal: usize,
    out: &mut (Vec<Option<f64>>, Vec<Option<f64>>, Vec<Option<f64>>),
    offset: usize,
) {
    let warmup = slow + signal - 2;
    if data.len() <= warmup {
        return;
    }
    let mut short = data[slow - fast..slow - 1].iter().flatten().sum::<f64>();
    let mut long = data[..slow - 1].iter().flatten().sum::<f64>();
    let mut total = 0.;
    for i in slow - 1..data.len() {
        let price = data[i].unwrap();
        short += price;
        long += price;
        let line = short / fast as f64 - long / slow as f64;
        short -= data[i + 1 - fast].unwrap();
        long -= data[i + 1 - slow].unwrap();
        total += line;
        let j = offset + i;
        out.0[j] = Some(line);
        if i >= warmup {
            let avg = total / signal as f64;
            out.1[j] = Some(avg);
            out.2[j] = Some(line - avg);
            total -= out.0[j + 1 - signal].unwrap();
        }
    }
    out.0[offset + slow - 1..offset + warmup].fill(None);
}

fn blank(n: usize) -> (Vec<Option<f64>>, Vec<Option<f64>>, Vec<Option<f64>>) {
    (vec![None; n], vec![None; n], vec![None; n])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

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
