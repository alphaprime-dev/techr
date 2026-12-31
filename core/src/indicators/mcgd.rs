use crate::utils::{finite_window, WindowValue};

/// McGinley Dynamic seeded with the first finite price in each run.
pub fn mcgd(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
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
            avg = advance(avg, x, period);
        }
        run += 1;
        if run >= period {
            out[i] = T::from(avg);
        }
    }
    out
}

composite_stream!(
    Mcgd,
    (close),
    (period: usize = 14 => DEFAULT_PERIOD), 1,
    { avg: f64 = 0., run: usize = 0 },
    |s| {
        let Some(x) = close.filter(|v| v.is_finite()) else {
            s.run = 0;
            return None;
        };
        if !(2..=100_000).contains(&s.period) {
            return None;
        }
        if s.run == 0 {
            s.avg = x;
        } else {
            s.avg = super::advance(s.avg, x, s.period);
        }
        s.run += 1;
        (s.run >= s.period).then_some(s.avg)
    }
);

fn advance(avg: f64, x: f64, period: usize) -> f64 {
    let r = (x / avg).powi(2);
    let next = avg + (x - avg) / (period as f64 * (r * r));
    if next.is_finite() {
        next
    } else {
        avg
    }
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
            assert_indicator("mcgd", symbol, &mcgd(&c, 14));
        }
    }

    #[test]
    fn mcginley_holds_the_previous_level_on_a_zero_price() {
        assert_eq!(
            mcgd(&[Some(2.), Some(0.), None, Some(3.), Some(3.)], 2),
            [None, Some(2.), None, None, Some(3.)]
        );
    }
}
