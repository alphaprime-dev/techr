/// Choppiness measured against the full true-range box, including price gaps.
pub fn choptr(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    choptr_impl(h, l, c, period)
}

/// Compute [`choptr`] without allocating nullable input columns.
pub fn choptr_dense(h: &[f64], l: &[f64], c: &[f64], period: usize) -> Vec<Option<f64>> {
    choptr_impl(h, l, c, period)
}

fn choptr_impl<T: Copy + Into<Option<f64>>>(
    h: &[T],
    l: &[T],
    c: &[T],
    period: usize,
) -> Vec<Option<f64>> {
    let mut result = vec![None; h.len()];
    if !(2..=100_000).contains(&period)
        || period >= h.len()
        || h.len() != l.len()
        || h.len() != c.len()
    {
        return result;
    }
    let divisor = (period as f64).log10();
    crate::utils::for_each_rolling_block(
        h.len() - 1,
        period,
        |i| {
            let prev = c[i].into()?;
            let high = h[i + 1].into()?;
            let low = l[i + 1].into()?;
            let top = high.max(prev);
            let bottom = low.min(prev);
            (prev.is_finite()
                && high.is_finite()
                && low.is_finite()
                && c[i + 1].into()?.is_finite())
            .then_some((top, bottom, top - bottom))
        },
        |(x, y, z), (a, b, d)| (x.max(a), y.min(b), z + d),
        |i, (hi, lo, tr)| {
            result[i + 1] = Some(if hi > lo && tr > 0. {
                100. * ((tr / (hi - lo)).log10() / divisor)
            } else {
                100.
            });
        },
    );
    result
}

composite_stream!(
    Choptr,
    use super::super::chop::Choppiness;
    (high, low, close), (period: usize = 14 => DEFAULT_PERIOD), 1,
    { state: Choppiness = Default::default() },
    |s| {
        if !(2..=100_000).contains(&s.period) {
            return None;
        }
        let (hi, lo, tr) = s.state.next(high, low, close, s.period, true)?;
        Some(if hi > lo && tr > 0. {
            100. * ((tr / (hi - lo)).log10() / (s.period as f64).log10())
        } else {
            100.
        })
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
            assert_indicator("choptr", symbol, &choptr(&h, &l, &c, 14));
        }
    }

    super::super::momentum::flat_after_gap!(
        choptr_reports_a_flat_box_as_maximum_chop,
        3,
        100.,
        |x| { choptr(&x, &x, &x, 3) }
    );
}
