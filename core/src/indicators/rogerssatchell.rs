use crate::utils::{finite_window, for_each_rolling_block, map_window_chunks, WindowValue};

/// Annualized Rogers-Satchell volatility from intrabar logarithmic returns.
pub fn rogerssatchell(
    o: &[Option<f64>],
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    annualization: f64,
) -> Vec<Option<f64>> {
    rogers_impl(o, h, l, c, period, annualization)
}

/// Compute [`rogerssatchell`] on finite columns with an explicit warm-up length.
pub fn rogerssatchell_dense(
    o: &[f64],
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
    annualization: f64,
) -> Option<(Vec<f64>, usize)> {
    if !(1..=100_000).contains(&period)
        || !(0.0..=3e37).contains(&annualization)
        || !finite_window(&[o, h, l, c], period)
    {
        return None;
    }
    Some((rogers_impl(o, h, l, c, period, annualization), period - 1))
}

fn rogers_impl<T: WindowValue>(
    o: &[T],
    h: &[T],
    l: &[T],
    c: &[T],
    period: usize,
    annualization: f64,
) -> Vec<T> {
    let n = o.len();
    if [h.len(), l.len(), c.len()] != [n; 3]
        || !(1..=100_000).contains(&period)
        || !(0.0..=3e37).contains(&annualization)
    {
        return vec![T::default(); n];
    }
    let scale = annualization.sqrt();
    map_window_chunks(o, period, |offset, opens, out| {
        let terms: Vec<_> = opens
            .iter()
            .enumerate()
            .map(|(j, open)| {
                let i = offset + j;
                term(*open, h[i], l[i], c[i])
            })
            .collect();
        for_each_rolling_block(
            terms.len(),
            period,
            |i| terms[i],
            |a, b| a + b,
            |i, total| {
                out[i + 1 - period] = T::from(scale * (total / period as f64).max(0.).sqrt())
            },
        );
    })
}

fn term<T: WindowValue>(open: T, h: T, l: T, c: T) -> Option<f64> {
    let (a, x, y, b) = (open.finite()?, h.finite()?, l.finite()?, c.finite()?);
    Some(if a > 0. && x > 0. && y > 0. && b > 0. {
        (x / b).ln() * (x / a).ln() + (y / b).ln() * (y / a).ln()
    } else {
        0.
    })
}

composite_stream!(
    Rogerssatchell,
    use super::super::statistics::Block;
    (open, high, low, close), (period: usize = 10 => DEFAULT_PERIOD, annualization: f64 = 252.0 => DEFAULT_ANNUALIZATION), 1,
    {
        window: Block<f64> = Block::default(),
    },
    |s| {
        if !(1..=100_000).contains(&s.period) || !(0.0..=3e37).contains(&s.annualization) {
            return None;
        }
        let term = super::term(open, high, low, close);
        let sum = s.window.update(s.period, term, |a, b| a + b)?;
        Some(s.annualization.sqrt() * (sum / s.period as f64).max(0.).sqrt())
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
            assert_indicator(
                "rogerssatchell",
                symbol,
                &rogerssatchell(&o, &h, &l, &c, 10, 252.0),
            );
        }
    }

    #[test]
    fn rogers_satchell_assigns_zero_variance_to_nonpositive_prices() {
        let x = [Some(0.), Some(1.)];
        assert_eq!(rogerssatchell(&x, &x, &x, &x, 2, 1.), [None, Some(0.)]);
    }
}
