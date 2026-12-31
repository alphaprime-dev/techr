use crate::utils::{finite_window, for_each_rolling_block, WindowValue};

/// Chandelier Exit long and short stops based on Wilder's true range average.
pub fn ce(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    multiplier: f64,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    ce_impl(h, l, c, period, multiplier)
}

/// Compute [`ce`] on finite columns, returning aligned values and their common warm-up length.
pub fn ce_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
    multiplier: f64,
) -> Option<([Vec<f64>; 2], usize)> {
    if !(2..=100_000).contains(&period)
        || period >= h.len()
        || !(0.0..=3e37).contains(&multiplier)
        || !finite_window(&[h, l, c], period + 1)
    {
        return None;
    }
    let values = ce_impl(h, l, c, period, multiplier);
    Some(([values.0, values.1], period))
}

pub(super) fn ce_impl<T: WindowValue>(
    h: &[T],
    l: &[T],
    c: &[T],
    period: usize,
    multiplier: f64,
) -> (Vec<T>, Vec<T>) {
    let n = h.len();
    let (mut long, mut short) = (vec![T::default(); n], vec![T::default(); n]);
    if !(2..=100_000).contains(&period)
        || period >= n
        || l.len() != n
        || c.len() != n
        || !(0.0..=3e37).contains(&multiplier)
    {
        return (long, short);
    }
    let mut run = 0;
    let mut previous = 0.;
    let mut atr = 0.;

    for i in 0..n {
        let Some(((hi, lo), close)) = h[i].finite().zip(l[i].finite()).zip(c[i].finite()) else {
            run = 0;
            continue;
        };
        if run == 0 {
            atr = 0.;
        } else {
            let tr = hi.max(previous) - lo.min(previous);
            if run <= period {
                atr += tr;
                if run == period {
                    atr /= period as f64;
                }
            } else {
                atr += (tr - atr) / period as f64;
            }

            if run >= period {
                long[i] = T::from(multiplier * atr);
            }
        }
        previous = close;
        run += 1;
    }
    for_each_rolling_block(
        n,
        period,
        |i| h[i].finite().zip(l[i].finite()),
        |(x, y), (a, b)| (x.max(a), y.min(b)),
        |i, (hi, lo)| {
            let Some(band) = long[i].into() else {
                return;
            };
            long[i] = T::from(hi - band);
            short[i] = T::from(lo + band);
        },
    );
    (long, short)
}

composite_stream!(
    Ce,
    use super::super::momentum::RangeWindow;
    (high, low, close),
    (period: usize = 22 => DEFAULT_PERIOD,
     multiplier: f64 = 3.0 => DEFAULT_MULTIPLIER), 2,
    { prev: Option<f64> = None, run: usize = 0, atr: f64 = 0., stops: RangeWindow = RangeWindow::default() },
    |s| {
        if !(2..=100_000).contains(&s.period) || !(0.0..=3e37).contains(&s.multiplier) {
            return (None, None);
        }
        let Some(((h, l), c)) = high
            .zip(low)
            .zip(close)
            .filter(|((h, l), c)| h.is_finite() && l.is_finite() && c.is_finite())
        else {
            s.reset();
            return (None, None);
        };
        let Some(previous) = s.prev.replace(c) else {
            return (None, None);
        };
        let tr = h.max(previous) - l.min(previous);
        s.run += 1;
        if s.run <= s.period {
            s.atr += tr;
            if s.run == s.period {
                s.atr /= s.period as f64;
            }
        } else {
            s.atr += (tr - s.atr) / s.period as f64;
        }
        let Some((hi, lo)) = s.stops.update(h, l, s.period) else {
            return (None, None);
        };
        let band = s.multiplier * s.atr;
        (Some(hi - band), Some(lo + band))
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
            let (long, short) = ce(&h, &l, &c, 22, 3.0);
            assert_indicator("ce_long", symbol, &long);
            assert_indicator("ce_short", symbol, &short);
        }
    }

    #[test]
    fn ce_seeds_two_true_ranges_after_each_gap() {
        let x = [
            Some(1.),
            Some(2.),
            Some(3.),
            None,
            Some(4.),
            Some(5.),
            Some(6.),
        ];
        let (long, short) = ce(&x, &x, &x, 2, 1.);
        assert_eq!(long, [None, None, Some(2.), None, None, None, Some(5.)]);
        assert_eq!(short[6], Some(6.));
    }
}
