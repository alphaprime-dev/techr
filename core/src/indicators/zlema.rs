use super::ema::{ema, smooth};

/// Return the zero-lag EMA of prices adjusted by their change over the lag interval.
pub fn zlema(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period <= 2 {
        return ema(data, period);
    }
    let lag = (period - 1) / 2;
    if period > data.len() {
        return vec![None; data.len()];
    }
    let adjusted = data[lag..]
        .iter()
        .zip(data)
        .map(|(&price, &old)| Some(2.0 * price? - old?).filter(|x| x.is_finite()));
    smooth(lag, adjusted, period, 2.0 / (period as f64 + 1.0))
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`zlema`].
    pub fn zlema(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        if period < 3 || period > self.0.len() {
            return None;
        }
        let lag = (period - 1) / 2;
        if lag > self.0.len() - period {
            return None;
        }
        // Overflow in the adjustment must skip an observation, just like a gap.
        let mut finite = true;
        let values = self.0[lag..].iter().zip(self.0).map(|(&price, &old)| {
            let adjusted = 2. * price - old;
            finite &= adjusted.is_finite();
            Some(adjusted)
        });
        let output = smooth(lag, values, period, 2. / (period as f64 + 1.));
        finite.then_some((output, lag + period - 1))
    }
}
composite_stream!(
    Zlema,
    use crate::stream::Ema;
    (data),
    (period: usize = 30 => DEFAULT_PERIOD),
    1,
    {
        ema: Ema = Ema::new(period), history: crate::indicators::history::History<Option<f64>>=Default::default(),
    },
    |s| {
        s.history.push_back(data);
        let lag = s.period.saturating_sub(1) / 2;
        if s.history.len() <= lag {
            return None;
        }
        let old = s.history.pop_front()?;
        s.ema.commit(if lag == 0 {
            data
        } else {
            Some(2. * data? - old?)
        })
    }
);
