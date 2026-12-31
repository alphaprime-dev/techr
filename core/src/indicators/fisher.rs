use super::momentum::runs;
use crate::utils::{finite_window, WindowValue};

/// Fisher transform of the median price and its one-bar trigger.
pub fn fisher(
    h: &[Option<f64>],
    l: &[Option<f64>],
    period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    fisher_impl(h, l, period)
}

/// Return [`fisher`] values and their warm-up length, or `None` to use the nullable path.
pub fn fisher_dense(h: &[f64], l: &[f64], period: usize) -> Option<([Vec<f64>; 2], usize)> {
    if !(2..=100_000).contains(&period) {
        return None;
    }
    let warmup = period - 1;
    if !finite_window(&[h, l], warmup.checked_add(1)?) {
        return None;
    }
    let values = fisher_impl(h, l, period);
    Some(([values.0, values.1], warmup))
}

fn fisher_impl<T: WindowValue>(h: &[T], l: &[T], period: usize) -> (Vec<T>, Vec<T>) {
    let mut values = vec![T::default(); h.len()];
    let mut trigger = values.clone();
    if !(2..=100_000).contains(&period) || period > h.len() {
        return (values, trigger);
    }
    runs([h, l], |r| {
        let mut smoothed = 0.;
        let mut prev = 0.;
        crate::utils::for_each_rolling_block(
            r.len(),
            period,
            |i| {
                let j = r.start + i;
                let price = (h[j].into()? + l[j].into()?) * 0.5;
                Some((price, price))
            },
            |(a, b), (x, y)| (a.max(x), b.min(y)),
            |i, (hi, lo)| {
                let j = r.start + i;
                let x = (h[j].into().unwrap() + l[j].into().unwrap()) * 0.5;
                let ratio = if hi == lo { 0.5 } else { (x - lo) / (hi - lo) };
                smoothed = 0.67_f64.mul_add(smoothed, 0.66 * (ratio - 0.5));
                if smoothed.abs() > 0.99 {
                    smoothed = 0.999_f64.copysign(smoothed);
                }
                trigger[j] = T::from(prev);
                prev = 0.5 * ((1. + smoothed) / (1. - smoothed)).ln() + 0.5 * prev;
                values[j] = T::from(prev);
            },
        );
    });
    (values, trigger)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l] = ["h", "l"].map(|field| load_data_nullable(&path, field));
            let (fisher, trigger) = fisher(&h, &l, 10);
            assert_indicator("fisher_fisher", symbol, &fisher);
            assert_indicator("fisher_trigger", symbol, &trigger);
        }
    }

    super::super::momentum::flat_after_gap!(fisher_restarts_with_zero_trigger, 2, 0., |x| fisher(
        &x, &x, 3
    )
    .1);
}

composite_stream!(
    Fisher,
    use super::super::momentum::RangeWindow;
    (high, low),
    (period: usize = 10 => DEFAULT_PERIOD), 2,
    {
        window: RangeWindow = RangeWindow::default(),
        smoothed: f64 = 0.,
        prev: f64 = 0.,
    },
    |s| {
        let (Some(high), Some(low)) = (
            high.filter(|x| x.is_finite()),
            low.filter(|x| x.is_finite()),
        ) else {
            s.reset();
            return (None, None);
        };
        if !(2..=100_000).contains(&s.period) {
            return (None, None);
        }

        let x = (high + low) * 0.5;
        let Some((hi, lo)) = s.window.update(x, x, s.period) else {
            return (None, None);
        };
        let ratio = if hi == lo { 0.5 } else { (x - lo) / (hi - lo) };
        s.smoothed = 0.67_f64.mul_add(s.smoothed, 0.66 * (ratio - 0.5));
        if s.smoothed.abs() > 0.99 {
            s.smoothed = 0.999_f64.copysign(s.smoothed);
        }
        let trigger = s.prev;
        s.prev = 0.5 * ((1. + s.smoothed) / (1. - s.smoothed)).ln() + 0.5 * trigger;
        (Some(s.prev), Some(trigger))
    }
);
