use super::momentum::{runs, Average, Strength};
use crate::utils::WindowValue;

/// Derivative oscillator, the twice-smoothed RSI minus its simple moving average.
pub fn dosc(
    c: &[Option<f64>],
    period: usize,
    first: usize,
    second: usize,
    signal: usize,
) -> Vec<Option<f64>> {
    dosc_impl(c, period, first, second, signal)
}

impl super::FinitePrices<'_> {
    /// Derivative oscillator values and the combined RSI and smoothing warm-up.
    pub fn dosc(
        &self,
        period: usize,
        first: usize,
        second: usize,
        signal: usize,
    ) -> Option<(Vec<f64>, usize)> {
        if ![period, first, second, signal]
            .iter()
            .all(|v| (2..=100_000).contains(v))
        {
            return None;
        }
        let warmup = period
            .checked_add(first - 1)?
            .checked_add(second - 1)?
            .checked_add(signal - 1)?;
        (warmup < self.0.len()).then(|| (dosc_impl(self.0, period, first, second, signal), warmup))
    }
}

fn dosc_impl<T: WindowValue>(
    c: &[T],
    period: usize,
    first: usize,
    second: usize,
    signal: usize,
) -> Vec<T> {
    let mut result = vec![T::default(); c.len()];
    if ![period, first, second, signal]
        .iter()
        .all(|v| (2..=100_000).contains(v))
        || signal > c.len()
    {
        return result;
    }
    let mut ring = vec![0.; signal];
    runs([c], |r| {
        let mut price = Strength::new(period);
        let mut a = Average::new(first);
        let mut b = Average::new(second);
        let mut sum = 0.;

        let mut count = 0;
        let mut pos = 0;
        for i in r.skip(1) {
            let Some(value) = price
                .update(c[i].into().unwrap() - c[i - 1].into().unwrap())
                .and_then(|x| a.update(x))
                .and_then(|x| b.update(x))
            else {
                continue;
            };
            sum += value;
            ring[pos] = value;
            pos += 1;
            if pos == signal {
                pos = 0;
            }
            count += 1;
            if count >= signal {
                result[i] = T::from(value - sum / signal as f64);
                sum = crate::utils::drop_term(sum, ring[pos], || {
                    ring[pos + 1..].iter().chain(&ring[..pos]).copied()
                });
            }
        }
    });
    result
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
            assert_indicator("dosc", symbol, &dosc(&c, 14, 5, 3, 9));
        }
    }

    super::super::momentum::flat_after_gap!(dosc_restarts_both_averages_and_signal, 5, 0., |x| {
        dosc(&x, 2, 2, 2, 2)
    });
}

composite_stream!(
    Dosc,
    use super::super::momentum::Strength;
    use super::super::momentum::Average;
    use super::super::momentum::Mean;
    (close),
    (period: usize = 14 => DEFAULT_PERIOD,
     first_period: usize = 5 => DEFAULT_FIRST_PERIOD,
     second_period: usize = 3 => DEFAULT_SECOND_PERIOD,
     signal_period: usize = 9 => DEFAULT_SIGNAL_PERIOD), 1,
    {
        last: Option<f64> = None,
        price: Strength = Strength::new(period),
        first: Average = Average::new(first_period),
        second: Average = Average::new(second_period),
        signal: Mean = Mean::default(),
    },
    |s| {
        let Some(close) = close.filter(|x| x.is_finite()) else {
            s.reset();
            return None;
        };
        if !([s.period, s.first_period, s.second_period, s.signal_period]
            .iter()
            .all(|n| (2..=100_000).contains(n)))
        {
            return None;
        }

        let diff = close - s.last.replace(close)?;
        let value = s.price.update(diff)?;
        let value = s.first.update(value)?;
        let value = s.second.update(value)?;
        Some(value - s.signal.update(value, s.signal_period)?)
    }
);
