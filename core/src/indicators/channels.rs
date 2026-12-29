use super::MaType;
use crate::utils::{finite_window, for_each_rolling_block, WindowValue};
type Line = Vec<Option<f64>>;

/// Acceleration bands around the moving average of closing prices.
pub fn accbands(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
) -> (Line, Line, Line) {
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
            |i| {
                let (x, y, z) = (h[i].finite()?, l[i].finite()?, c[i].finite()?);
                let factor = if x + y == 0. {
                    0.
                } else {
                    4. * (x - y) / (x + y)
                };
                Some((x * (1. + factor), z, y * (1. - factor)))
            },
            |(a, b, c), (x, y, z)| (a + x, b + y, c + z),
            |i, (a, b, c)| {
                upper[i] = T::from(a / period as f64);
                mid[i] = T::from(b / period as f64);
                lower[i] = T::from(c / period as f64);
            },
        );
    }
    (upper, mid, lower)
}

/// Chandelier Exit long and short stops based on Wilder's true range average.
pub fn ce(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    multiplier: f64,
) -> (Line, Line) {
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

fn ce_impl<T: WindowValue>(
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

/// Chande Kroll high and low stops over successive Chandelier windows.
pub fn cksp(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    multiplier: f64,
    stop_period: usize,
) -> (Line, Line) {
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

/// Upper, central and lower pivot levels from the preceding bar.
pub fn cpr(h: &[Option<f64>], l: &[Option<f64>], c: &[Option<f64>]) -> (Line, Line, Line) {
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

/// Heikin-Ashi open, high, low and close, restarted after missing bars.
pub fn ha(
    o: &[Option<f64>],
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
) -> (Line, Line, Line, Line) {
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

/// Moving average selected by TA-Lib type, with period one returning the price.
pub fn ma(data: &[Option<f64>], period: usize, kind: MaType) -> Line {
    if !(1..=10000).contains(&period) {
        return vec![None; data.len()];
    }
    if period > 1 && data.iter().all(|v| v.is_none_or(f64::is_finite)) {
        return kind.apply(data, period);
    }
    let x: Line = data.iter().map(|v| v.filter(|p| p.is_finite())).collect();
    if period == 1 || kind == MaType::Identity {
        return x;
    }
    kind.apply(&x, period)
}

/// Variable-period moving average, with periods truncated and clamped to the supplied bounds.
pub fn mavp(
    data: &[Option<f64>],
    periods: &[Option<f64>],
    min: usize,
    max: usize,
    kind: MaType,
) -> Line {
    let mut out = vec![None; data.len()];
    if periods.len() != data.len() || min == 0 || max < min || max > 10000 {
        return out;
    }
    if kind == MaType::Identity || max == 1 {
        for (i, p) in periods.iter().enumerate() {
            if p.is_some_and(f64::is_finite) {
                out[i] = data[i].filter(|x| x.is_finite());
            }
        }
        return out;
    }
    // Short SMA windows are cheaper to sum directly than to materialize every period.
    if matches!(kind, MaType::Sma | MaType::Default) && max <= 128 {
        crate::utils::for_each_finite_run(data, max, |offset, prices| {
            for end in max..=prices.len() {
                let i = offset + end - 1;
                if let Some(p) = periods[i].filter(|x| x.is_finite()) {
                    let len = (p as usize).clamp(min, max);
                    out[i] = Some(prices[end - len..end].iter().sum::<f64>() / len as f64);
                }
            }
        });
        return out;
    }
    let mut start = 0;
    for run in data.split(|x| !x.is_some_and(f64::is_finite)) {
        let end = start + run.len();
        if !run.is_empty() {
            mavp_run(
                run,
                &periods[start..end],
                min,
                max,
                kind,
                &mut out[start..end],
            );
        }
        start = end + 1;
    }
    out
}

fn mavp_run(
    data: &[Option<f64>],
    periods: &[Option<f64>],
    min: usize,
    max: usize,
    kind: MaType,
    out: &mut [Option<f64>],
) {
    let longest = kind.apply(data, max);
    let Some(start) = longest.iter().position(Option::is_some) else {
        return;
    };
    let mut groups = vec![Vec::new(); max - min + 1];
    for (i, p) in periods.iter().enumerate() {
        if let Some(p) = p.filter(|x| x.is_finite()) {
            if longest[i].is_some() {
                groups[(p as usize).clamp(min, max) - min].push(i);
            }
        }
    }
    for (j, indices) in groups.iter().enumerate() {
        if indices.is_empty() {
            continue;
        }
        let period = min + j;
        if period == max || period == 1 {
            let source = if period == max { &longest[..] } else { data };
            for &i in indices {
                out[i] = source[i];
            }
            continue;
        }
        let mut values = kind.apply(data, period);
        let Some(warmup) = values.iter().position(Option::is_some) else {
            continue;
        };
        // Seed recursive averages relative to the common first output row.
        let offset = if matches!(kind, MaType::Sma | MaType::Default) {
            0
        } else {
            start.saturating_sub(warmup)
        };
        if offset > 0 {
            values = kind.apply(&data[offset..], period);
        }
        for &i in indices {
            out[i] = values[i - offset];
        }
    }
}

/// McGinley Dynamic seeded with the first finite price in each run.
pub fn mcgd(data: &[Option<f64>], period: usize) -> Line {
    mcgd_impl(data, period)
}

/// Compute [`mcgd`] on finite columns, returning aligned values and their common warm-up length.
pub fn mcgd_dense(data: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    if !(2..=100_000).contains(&period) || !finite_window(&[data], period) {
        return None;
    }
    let values = mcgd_impl(data, period);
    Some((values, period - 1))
}

fn mcgd_impl<T: WindowValue>(data: &[T], period: usize) -> Vec<T> {
    let mut out = vec![T::default(); data.len()];
    if !(2..=100_000).contains(&period) {
        return out;
    }
    let mut run = 0;
    let mut avg = 0.;
    for (i, v) in data.iter().enumerate() {
        let Some(x) = v.finite() else {
            run = 0;
            continue;
        };
        if run == 0 {
            avg = x;
        } else {
            let r = (x / avg).powi(2);
            let next = avg + (x - avg) / (period as f64 * (r * r));
            if next.is_finite() {
                avg = next;
            }
        }
        run += 1;
        if run >= period {
            out[i] = T::from(avg);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accbands_preserves_zero_width_windows_and_restarts_after_gaps() {
        let x = [Some(0.), Some(0.), None, Some(2.), Some(2.)];
        let (upper, mid, lower) = accbands(&x, &x, &x, 2);
        let expected = [None, Some(0.), None, None, Some(2.)];
        assert_eq!(upper, expected);
        assert_eq!(mid, expected);
        assert_eq!(lower, expected);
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
    #[test]
    fn cksp_requires_a_complete_second_window() {
        let x = [Some(3.); 4];
        let (high, low) = cksp(&x, &x, &x, 2, 1., 2);
        assert_eq!(high, [None, None, None, Some(3.)]);
        assert_eq!(low, high);
    }
    #[test]
    fn cpr_orders_levels_even_when_the_close_is_below_the_midpoint() {
        let (u, m, l) = cpr(&[Some(6.); 2], &[Some(0.); 2], &[Some(0.); 2]);
        assert_eq!(u, [None, Some(3.)]);
        assert_eq!(m[1], Some(2.));
        assert_eq!(l[1], Some(1.));
    }
    #[test]
    fn heikin_ashi_starts_a_new_open_after_a_gap() {
        let o = [Some(1.), None, Some(6.)];
        let c = [Some(3.), Some(2.), Some(8.)];
        assert_eq!(ha(&o, &c, &o, &c).0, [Some(2.), None, Some(7.)]);
    }
    #[test]
    fn ma_period_one_preserves_gaps_and_zeros() {
        let x = [Some(0.), None, Some(1.)];
        assert_eq!(ma(&x, 1, MaType::Tema), x);
    }
    #[test]
    fn mavp_clamps_periods_and_waits_for_the_maximum_period() {
        let prices = [1., 2., 3., 4., 5.].map(Some);
        let periods = [2., 2., 1., 9., 2.9].map(Some);
        assert_eq!(
            mavp(&prices, &periods, 2, 3, MaType::Sma),
            [None, None, Some(2.5), Some(3.), Some(4.5)]
        );
    }
    #[test]
    fn mavp_reseeds_ema_after_short_and_complete_runs() {
        let prices = [Some(1.), Some(2.), Some(5.), Some(9.)];
        assert_eq!(
            mavp(&prices, &[Some(1.); 4], 1, 4, MaType::Ema),
            [None, None, None, Some(9.)]
        );
        let data = [&prices[..2], &[None], &prices, &[None], &prices].concat();
        let values = mavp(&data, &[Some(2.); 12], 2, 4, MaType::Ema);
        assert_eq!(&values[3..7], &[None, None, None, Some(7.)]);
        assert_eq!(&values[7..], &[None, None, None, None, Some(7.)]);
    }
    #[test]
    fn mcginley_holds_the_previous_level_on_a_zero_price() {
        assert_eq!(
            mcgd(&[Some(2.), Some(0.), None, Some(3.), Some(3.)], 2),
            [None, Some(2.), None, None, Some(3.)]
        );
    }
}
