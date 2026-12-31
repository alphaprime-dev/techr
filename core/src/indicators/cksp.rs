use super::ce::ce_impl;
use crate::utils::{finite_window, for_each_rolling_block, WindowValue};

/// Chande Kroll high and low stops over successive Chandelier windows.
pub fn cksp(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    multiplier: f64,
    stop_period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    cksp_impl(h, l, c, period, multiplier, stop_period)
}

/// Compute [`cksp`] on finite columns, returning aligned values and their common warm-up length.
pub fn cksp_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
    multiplier: f64,
    stop_period: usize,
) -> Option<([Vec<f64>; 2], usize)> {
    if !(2..=100_000).contains(&period)
        || period >= h.len()
        || !(0.0..=3e37).contains(&multiplier)
        || !(1..=100_000).contains(&stop_period)
        || stop_period > h.len() - period
        || !finite_window(&[h, l, c], period + stop_period)
    {
        return None;
    }
    let values = cksp_impl(h, l, c, period, multiplier, stop_period);
    Some(([values.0, values.1], period + stop_period - 1))
}

fn cksp_impl<T: WindowValue>(
    h: &[T],
    l: &[T],
    c: &[T],
    period: usize,
    multiplier: f64,
    stop_period: usize,
) -> (Vec<T>, Vec<T>) {
    if !(1..=100_000).contains(&stop_period) {
        return (vec![T::default(); h.len()], vec![T::default(); h.len()]);
    }
    let (a, b) = ce_impl(h, l, c, period, multiplier);
    let (mut high, mut low) = (vec![T::default(); h.len()], vec![T::default(); h.len()]);
    for_each_rolling_block(
        h.len(),
        stop_period,
        |i| {
            if i < period {
                None
            } else {
                a[i].into().zip(b[i].into())
            }
        },
        |(x, y), (a, b)| (x.max(a), y.min(b)),
        |i, (x, y)| {
            high[i] = T::from(x);
            low[i] = T::from(y)
        },
    );
    (high, low)
}

composite_stream!(
    Cksp,
    use super::super::momentum::RangeWindow;
    use crate::stream::Ce;
    (high, low, close),
    (period: usize = 10 => DEFAULT_PERIOD,
     multiplier: f64 = 1.0 => DEFAULT_MULTIPLIER,
     stop_period: usize = 9 => DEFAULT_STOP_PERIOD), 2,
    { ce: Ce = Ce::new(period, multiplier), stops: RangeWindow = RangeWindow::default() },
    |s| {
        let (hi, lo) = s.ce.commit(high, low, close);
        if !(1..=100_000).contains(&s.stop_period) {
            return (None, None);
        }
        let Some((h, l)) = hi.zip(lo) else {
            s.stops = RangeWindow::default();
            return (None, None);
        };
        s.stops
            .update(h, l, s.stop_period)
            .map(|(x, y)| (Some(x), Some(y)))
            .unwrap_or_default()
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l, c] = ["h", "l", "c"].map(|field| load_data_nullable(&path, field));
            let (highstop, lowstop) = cksp(&h, &l, &c, 10, 1.0, 9);
            assert_indicator("cksp_highstop", symbol, &highstop);
            assert_indicator("cksp_lowstop", symbol, &lowstop);
        }
    }

    #[test]
    fn cksp_requires_a_complete_second_window() {
        let x = [Some(3.); 4];
        let (high, low) = cksp(&x, &x, &x, 2, 1., 2);
        assert_eq!(high, [None, None, None, Some(3.)]);
        assert_eq!(low, high);
    }
}
