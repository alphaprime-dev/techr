use super::Series;
use crate::utils::{finite_window, WindowValue};

/// Heikin-Ashi open, high, low and close, restarted after missing bars.
pub fn ha(
    o: &[Option<f64>],
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
) -> (Series, Series, Series, Series) {
    ha_impl(o, h, l, c)
}

/// Compute [`ha`] on finite columns, returning aligned values and their common warm-up length.
pub fn ha_dense(o: &[f64], h: &[f64], l: &[f64], c: &[f64]) -> Option<([Vec<f64>; 4], usize)> {
    if !finite_window(&[o, h, l, c], 1) {
        return None;
    }
    let values = ha_impl(o, h, l, c);
    Some(([values.0, values.1, values.2, values.3], 0))
}

fn ha_impl<T: WindowValue>(o: &[T], h: &[T], l: &[T], c: &[T]) -> (Vec<T>, Vec<T>, Vec<T>, Vec<T>) {
    let n = o.len();
    let (mut open, mut high, mut low, mut close) = (
        vec![T::default(); n],
        vec![T::default(); n],
        vec![T::default(); n],
        vec![T::default(); n],
    );
    if [h.len(), l.len(), c.len()] == [n; 3] {
        let mut next = None;
        for i in 0..n {
            let Some(((a, x), (y, b))) = o[i]
                .finite()
                .zip(h[i].finite())
                .zip(l[i].finite().zip(c[i].finite()))
            else {
                next = None;
                continue;
            };
            let start = next.unwrap_or((a + b) / 2.);
            let end = (a + x + y + b) / 4.;
            open[i] = T::from(start);
            close[i] = T::from(end);
            high[i] = T::from(x.max(start).max(end));
            low[i] = T::from(y.min(start).min(end));
            next = Some((start + end) / 2.);
        }
    }
    (open, high, low, close)
}

composite_stream!(
    Ha,
    (open, high, low, close),
    (), 4,
    { next: Option<f64> = None },
    |s| {
        let (Some(a), Some(x), Some(y), Some(b)) = (open, high, low, close) else {
            s.next = None;
            return Default::default();
        };
        if ![a, x, y, b].into_iter().all(f64::is_finite) {
            s.next = None;
            return Default::default();
        }
        let start = s.next.unwrap_or((a + b) / 2.);
        let end = (a + x + y + b) / 4.;
        s.next = Some((start + end) / 2.);
        (
            Some(start),
            Some(x.max(start).max(end)),
            Some(y.min(start).min(end)),
            Some(end),
        )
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
            let [o, h, l, c] = ["o", "h", "l", "c"].map(|field| load_data_nullable(&path, field));
            let (haopen, hahigh, halow, haclose) = ha(&o, &h, &l, &c);
            assert_indicator("ha_haopen", symbol, &haopen);
            assert_indicator("ha_hahigh", symbol, &hahigh);
            assert_indicator("ha_halow", symbol, &halow);
            assert_indicator("ha_haclose", symbol, &haclose);
        }
    }

    #[test]
    fn heikin_ashi_starts_a_new_open_after_a_gap() {
        let o = [Some(1.), None, Some(6.)];
        let c = [Some(3.), Some(2.), Some(8.)];
        assert_eq!(ha(&o, &c, &o, &c).0, [Some(2.), None, Some(7.)]);
    }
}
