use super::{
    study::{decay, studies, Line},
    FinitePrices,
};
use crate::utils::for_each_rolling_block;

/// Schaff Trend Cycle with two smoothed stochastic stages.
pub fn stc(data: &[Option<f64>], fast_period: usize, slow_period: usize, cycle: usize) -> Line {
    let [out] = studies([data], |_, [data]| {
        data.stc(fast_period, slow_period, cycle)
    });
    out
}

impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`stc`].
    pub fn stc(
        &self,
        fast_period: usize,
        slow_period: usize,
        cycle: usize,
    ) -> Option<([Vec<f64>; 1], usize)> {
        let data = self.0;
        if ![fast_period, slow_period, cycle]
            .iter()
            .all(|n| (2..=100000).contains(n))
        {
            return None;
        }
        let (fast, slow) = (fast_period.min(slow_period), fast_period.max(slow_period));
        let lookback = slow - 1 + 2 * (cycle - 1);
        let len_rows = data.len();
        if len_rows < lookback + 1 {
            return None;
        }
        let mut out = vec![0.; len_rows];
        // The stochastic ratios are invariant under a common power-of-two scale.
        let scale = 0.25 / slow.next_power_of_two() as f64;
        let scaled = |v: &f64| v * scale;
        let mut a = data[slow - fast..slow].iter().map(scaled).sum::<f64>() / fast as f64;
        let mut b = data[..slow].iter().map(scaled).sum::<f64>() / slow as f64;
        let mut line = Vec::with_capacity(len_rows - slow + 1);
        line.push(a - b);
        let f = decay(fast);
        let s = decay(slow);
        for v in data[slow..].iter().map(scaled) {
            a = f.mul_add(a, (1. - f) * v);
            b = s.mul_add(b, (1. - s) * v);
            line.push(a - b);
        }
        let first = stochastic(&line, cycle);
        let second = stochastic(&first, cycle);
        for (i, v) in second.into_iter().enumerate() {
            out[lookback + i] = v;
        }
        Some(([out], lookback))
    }
}

fn stochastic(data: &[f64], cycle: usize) -> Vec<f64> {
    let mut out = Vec::with_capacity(data.len() + 1 - cycle);
    let (mut fraction, mut smooth) = (0., 0.);
    for_each_rolling_block(
        data.len(),
        cycle,
        |i| Some((data[i], data[i])),
        |(a, b), (c, d)| (a.min(c), b.max(d)),
        |i, (low, high)| {
            if high > low {
                fraction = (data[i] - low) / (high - low) * 100.;
            }
            smooth = if out.is_empty() {
                fraction
            } else {
                0.5_f64.mul_add(fraction - smooth, smooth)
            };
            out.push(smooth);
        },
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn changing_price_units_preserves_the_oscillator() {
        let x: [_; 80] = std::array::from_fn(|i| Some(0.7 + (i as f64 * 0.6).sin() * 0.2));
        let large = x.map(|v| v.map(|price| price * 2_f64.powi(1023)));
        assert_eq!(stc(&large, 23, 50, 10), stc(&x, 23, 50, 10));
    }

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let c = load_data_nullable(&format!("../data/{symbol}.json"), "c");
            let scores = stc(&c, 23, 50, 10);
            assert_indicator("stc", symbol, &scores);
        }
    }

    #[test]
    fn neutral_on_zero_range() {
        let x = [Some(0.); 68];
        assert_eq!(stc(&x, 23, 50, 10)[67], Some(0.));
    }
}

#[derive(Clone, Default)]
struct Stage {
    window: super::momentum::RangeWindow,
    fraction: f64,
    smooth: Option<f64>,
}
impl Stage {
    fn update(&mut self, x: f64, cycle: usize) -> Option<f64> {
        let (high, low) = self.window.update(x, x, cycle)?;
        if high > low {
            self.fraction = (x - low) / (high - low) * 100.;
        }
        self.smooth = Some(
            self.smooth
                .map_or(self.fraction, |v| 0.5_f64.mul_add(self.fraction - v, v)),
        );
        self.smooth
    }
}

composite_stream!(
    Stc,
    use super::super::momentum::Average;
    (close),
    (fast_period: usize = 23 => DEFAULT_FAST_PERIOD,
     slow_period: usize = 50 => DEFAULT_SLOW_PERIOD,
     cycle_period: usize = 10 => DEFAULT_CYCLE_PERIOD), 1,
    {
        short: Average = Average::with_decay(fast_period.min(slow_period)),
        long: Average = Average::with_decay(fast_period.max(slow_period)),
        count: usize = 0,
        first: super::Stage = super::Stage::default(),
        second: super::Stage = super::Stage::default(),
    },
    |s| {
        let Some(close) = close.filter(|x| x.is_finite()) else {
            s.reset();
            return None;
        };
        if !([s.fast_period, s.slow_period, s.cycle_period]
            .iter()
            .all(|n| (2..=100_000).contains(n)))
        {
            return None;
        }

        let (fast, slow) = (
            s.fast_period.min(s.slow_period),
            s.fast_period.max(s.slow_period),
        );
        let scaled = close * (0.25 / slow.next_power_of_two() as f64);
        let long = s.long.update(scaled);
        s.count += 1;
        if s.count <= slow - fast {
            return None;
        }
        let line = s.short.update(scaled)? - long?;
        let first = s.first.update(line, s.cycle_period)?;
        s.second.update(first, s.cycle_period)
    }
);
