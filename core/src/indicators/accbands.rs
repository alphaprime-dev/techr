use super::Series;
use crate::utils::{finite_window, for_each_rolling_block, WindowValue};

/// Acceleration bands around the moving average of closing prices.
pub fn accbands(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
) -> (Series, Series, Series) {
    accbands_impl(h, l, c, period)
}

/// Compute [`accbands`] on finite columns, returning aligned values and their common warm-up length.
pub fn accbands_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
) -> Option<([Vec<f64>; 3], usize)> {
    if !(2..=100_000).contains(&period) || !finite_window(&[h, l, c], period) {
        return None;
    }
    let values = accbands_impl(h, l, c, period);
    Some(([values.0, values.1, values.2], period - 1))
}

fn accbands_impl<T: WindowValue>(
    h: &[T],
    l: &[T],
    c: &[T],
    period: usize,
) -> (Vec<T>, Vec<T>, Vec<T>) {
    let n = h.len();
    let (mut upper, mut mid, mut lower) = (
        vec![T::default(); n],
        vec![T::default(); n],
        vec![T::default(); n],
    );
    if (2..=100_000).contains(&period) && l.len() == n && c.len() == n {
        for_each_rolling_block(
            n,
            period,
            |i| terms(h[i], l[i], c[i]),
            combine,
            |i, (a, b, c)| {
                upper[i] = T::from(a / period as f64);
                mid[i] = T::from(b / period as f64);
                lower[i] = T::from(c / period as f64);
            },
        );
    }
    (upper, mid, lower)
}

fn terms<T: WindowValue>(h: T, l: T, c: T) -> Option<(f64, f64, f64)> {
    let (x, y, z) = (h.finite()?, l.finite()?, c.finite()?);
    let factor = if x + y == 0. {
        0.
    } else {
        4. * (x - y) / (x + y)
    };
    Some((x * (1. + factor), z, y * (1. - factor)))
}
fn combine((a, b, c): (f64, f64, f64), (x, y, z): (f64, f64, f64)) -> (f64, f64, f64) {
    (a + x, b + y, c + z)
}

composite_stream!(
    Accbands,
    use super::super::statistics::Block;
    (high, low, close), (period: usize = 20 => DEFAULT_PERIOD), 3,
    {
        window: Block<(f64, f64, f64)> = Block::default(),
    },
    |s| {
        if !(2..=100_000).contains(&s.period) {
            return Default::default();
        }
        let values = super::terms(high, low, close);
        let n = s.period as f64;
        s.window.update(s.period, values, super::combine)
            .map(|(a, b, c)| (Some(a / n), Some(b / n), Some(c / n)))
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
            let (upperband, middleband, lowerband) = accbands(&h, &l, &c, 20);
            assert_indicator("accbands_upperband", symbol, &upperband);
            assert_indicator("accbands_middleband", symbol, &middleband);
            assert_indicator("accbands_lowerband", symbol, &lowerband);
        }
    }

    #[test]
    fn accbands_preserves_zero_width_windows_and_restarts_after_gaps() {
        let x = [Some(0.), Some(0.), None, Some(2.), Some(2.)];
        let (upper, mid, lower) = accbands(&x, &x, &x, 2);
        let expected = [None, Some(0.), None, None, Some(2.)];
        assert_eq!(upper, expected);
        assert_eq!(mid, expected);
        assert_eq!(lower, expected);
    }
}
