use super::momentum::{extrema, runs, Average};
use crate::utils::{finite_window, WindowValue};

/// Premier stochastic oscillator with double EMA smoothing.
pub fn pso(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    ema_period: usize,
) -> Vec<Option<f64>> {
    pso_impl(h, l, c, period, ema_period)
}

/// Return [`pso`] values and their warm-up length, or `None` to use the nullable path.
pub fn pso_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
    ema_period: usize,
) -> Option<(Vec<f64>, usize)> {
    if !(1..=100_000).contains(&period) || !(1..=100_000).contains(&ema_period) {
        return None;
    }
    let warmup = (period - 1).checked_add((ema_period - 1).checked_mul(2)?)?;
    if !finite_window(&[h, l, c], warmup.checked_add(1)?) {
        return None;
    }
    Some((pso_impl(h, l, c, period, ema_period), warmup))
}

fn pso_impl<T: WindowValue>(h: &[T], l: &[T], c: &[T], period: usize, ema_period: usize) -> Vec<T> {
    let mut out = vec![T::default(); h.len()];
    if !(1..=100_000).contains(&period) || !(1..=100_000).contains(&ema_period) {
        return out;
    }
    runs([h, l, c], |r| {
        let mut a = Average::new(ema_period);
        let mut b = Average::new(ema_period);
        extrema(h, l, r, period, |i, hi, lo| {
            let k = if hi == lo {
                50.
            } else {
                (c[i].into().unwrap() - lo) / (hi - lo) * 100.
            };
            if let Some(value) = a.update(0.1 * (k - 50.)).and_then(|x| b.update(x)) {
                out[i] = T::from((0.5 * value).tanh());
            }
        });
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l, c] = ["h", "l", "c"].map(|field| load_data_nullable(&path, field));
            assert_indicator("pso", symbol, &pso(&h, &l, &c, 8, 5));
        }
    }

    super::super::momentum::flat_after_gap!(pso_is_neutral_for_flat_ranges, 4, 0., |x| pso(
        &x, &x, &x, 3, 2
    ));
}

composite_stream!(
    Pso,
    use super::super::momentum::RangeWindow;
    use super::super::momentum::Average;
    (high, low, close),
    (fastk_period: usize = 8 => DEFAULT_FASTK_PERIOD,
     ema_period: usize = 5 => DEFAULT_EMA_PERIOD), 1,
    {
        window: RangeWindow = RangeWindow::default(),
        first: Average = Average::new(ema_period),
        second: Average = Average::new(ema_period),
    },
    |s| {
        let (Some(high), Some(low), Some(close)) = (
            high.filter(|x| x.is_finite()),
            low.filter(|x| x.is_finite()),
            close.filter(|x| x.is_finite()),
        ) else {
            s.reset();
            return None;
        };
        if !((1..=100_000).contains(&s.fastk_period) && (1..=100_000).contains(&s.ema_period)) {
            return None;
        }

        let (hi, lo) = s.window.update(high, low, s.fastk_period)?;
        let k = if hi == lo {
            50.
        } else {
            (close - lo) / (hi - lo) * 100.
        };
        let x = s.first.update(0.1 * (k - 50.))?;
        Some((0.5 * s.second.update(x)?).tanh())
    }
);
