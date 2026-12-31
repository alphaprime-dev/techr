use crate::utils::for_each_finite_run;

/// Return the Detrended Price Oscillator as the lagged price minus the current simple moving
/// average.
pub fn dpo(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 {
        return out;
    }
    for_each_finite_run(data, period.max(period / 2 + 2), |offset, x| {
        run(x, period, |i, v| out[offset + i] = Some(v))
    });
    out
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`dpo`].
    pub fn dpo(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        let window = period.max(period / 2 + 2);
        if period < 2 || window > self.0.len() {
            return None;
        }
        let mut out = vec![0.; self.0.len()];
        run(self.0, period, |i, v| out[i] = v);
        Some((out, window - 1))
    }
}

fn run(x: &[f64], period: usize, mut emit: impl FnMut(usize, f64)) {
    let lag = period / 2 + 1;
    let mut sum: f64 = x[..period - 1].iter().sum();
    for i in period - 1..x.len() {
        sum += x[i];
        if i >= lag {
            emit(i, x[i - lag] - sum / period as f64);
        }
        sum -= x[i + 1 - period];
    }
}

composite_stream!(
    Dpo,
    use crate::indicators::history::History;
    (data), (period: usize = 20 => DEFAULT_PERIOD), 1,
    { prices: History<f64> = History::new(), sum: f64 = 0. },
    |s| {
        let Some(price) = data.filter(|v| v.is_finite()) else {
            s.prices.clear();
            s.sum = 0.;
            return None;
        };
        if s.period < 2 {
            return None;
        }
        let lag = s.period / 2 + 1;
        s.prices.push_back(price);
        s.sum += price;
        let len = s.prices.len();
        if len < s.period {
            return None;
        }
        let point = (len > lag).then(|| s.prices[len - 1 - lag] - s.sum / s.period as f64);
        s.sum -= s.prices[len - s.period];
        if len > lag {
            s.prices.pop_front();
        }
        point
    }
);

#[test]
fn streaming_dpo_preserves_the_average_after_an_extreme_price_expires() {
    let prices = [1., 1e12, 1.2, 2.4, 3.5, 2.2, 1.1].map(Some);
    let mut state = stream::Dpo::new(2);
    state.initialize(&prices[..6]);
    assert_eq!(state.commit(prices[6]), dpo(&prices, 2)[6]);
}
