use super::Series;
use crate::utils::{finite_window, WindowValue};

/// Upper, central and lower pivot levels from the preceding bar.
pub fn cpr(h: &[Option<f64>], l: &[Option<f64>], c: &[Option<f64>]) -> (Series, Series, Series) {
    cpr_impl(h, l, c)
}

/// Compute [`cpr`] on finite columns, returning aligned values and their common warm-up length.
pub fn cpr_dense(h: &[f64], l: &[f64], c: &[f64]) -> Option<([Vec<f64>; 3], usize)> {
    if !finite_window(&[h, l, c], 2) {
        return None;
    }
    let values = cpr_impl(h, l, c);
    Some(([values.0, values.1, values.2], 1))
}

fn cpr_impl<T: WindowValue>(h: &[T], l: &[T], c: &[T]) -> (Vec<T>, Vec<T>, Vec<T>) {
    let n = h.len();
    let (mut upper, mut mid, mut lower) = (
        vec![T::default(); n],
        vec![T::default(); n],
        vec![T::default(); n],
    );
    if l.len() == n && c.len() == n {
        for i in 1..n {
            if let Some(((x, y), z)) = h[i - 1]
                .finite()
                .zip(l[i - 1].finite())
                .zip(c[i - 1].finite())
            {
                let pivot = (x + y + z) / 3.;
                let base = (x + y) / 2.;
                let top = pivot - base + pivot;
                upper[i] = T::from(top.max(base));
                mid[i] = T::from(pivot);
                lower[i] = T::from(top.min(base));
            }
        }
    }
    (upper, mid, lower)
}

window_stream!(Cpr, cpr, (high, low, close), (), 1, 3);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l, c] = ["h", "l", "c"].map(|field| load_data_nullable(&path, field));
            let (upperband, middleband, lowerband) = cpr(&h, &l, &c);
            assert_indicator("cpr_upperband", symbol, &upperband);
            assert_indicator("cpr_middleband", symbol, &middleband);
            assert_indicator("cpr_lowerband", symbol, &lowerband);
        }
    }

    #[test]
    fn cpr_orders_levels_even_when_the_close_is_below_the_midpoint() {
        let (u, m, l) = cpr(&[Some(6.); 2], &[Some(0.); 2], &[Some(0.); 2]);
        assert_eq!(u, [None, Some(3.)]);
        assert_eq!(m[1], Some(2.));
        assert_eq!(l[1], Some(1.));
    }
}
