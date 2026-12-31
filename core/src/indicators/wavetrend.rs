use super::{
    study::{decay, studies, Line},
    FinitePrices,
};

/// WaveTrend oscillator and its simple moving average.
pub fn wavetrend(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    channel: usize,
    average: usize,
    signal: usize,
) -> (Line, Line) {
    let [a, b] = studies([high, low, close], |_, [high, low, close]| {
        high.wavetrend(&low, &close, channel, average, signal)
    });
    (a, b)
}

impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`wavetrend`].
    pub fn wavetrend(
        &self,
        low: &Self,
        close: &Self,
        channel: usize,
        average: usize,
        signal: usize,
    ) -> Option<([Vec<f64>; 2], usize)> {
        let high = self.0;
        let low = low.0;
        if low.len() != high.len() {
            return None;
        }
        let close = close.0;
        if close.len() != high.len() {
            return None;
        }
        if channel < 2
            || ![channel, average, signal]
                .iter()
                .all(|p| (1..=100000).contains(p))
        {
            return None;
        }
        let f = decay(channel);
        let s = decay(average);
        let first = 2 * (channel - 1) + average - 1;
        let len_rows = high.len();
        if len_rows < first + signal {
            return None;
        }
        // Scale before summing the three prices and seeding the channel.
        // The common factor cancels in the channel index.
        let scale = 0.25 / channel.next_power_of_two() as f64;
        let mut a = vec![0.; len_rows];
        let mut b = vec![0.; len_rows];
        let (mut esa, mut dev, mut wave, mut sum, mut prev) = (0., 0., 0., 0., 0.);
        for i in 0..len_rows {
            let (h, l, c) = (high[i], low[i], close[i]);
            let price = (h * scale + l * scale + c * scale) / 3.;
            let last = esa;
            if i < channel - 1 {
                esa += price;
                prev = price;
                continue;
            }
            esa = if i == channel - 1 {
                (esa + price) / channel as f64
            } else {
                f.mul_add(esa, (1. - f) * price)
            };
            let z = if i >= channel && price == prev && last == esa {
                0.
            } else {
                price - esa
            };
            prev = price;
            if i < 2 * (channel - 1) {
                dev += z.abs();
                continue;
            }
            dev = if i == 2 * (channel - 1) {
                (dev + z.abs()) / channel as f64
            } else {
                f.mul_add(dev, (1. - f) * z.abs())
            };
            let ci = if dev * 0.015 > 0. {
                z / (0.015 * dev)
            } else {
                0.
            };
            if i < first {
                wave += ci;
                continue;
            }
            wave = if i == first {
                (wave + ci) / average as f64
            } else {
                s.mul_add(wave, (1. - s) * ci)
            };
            sum += wave;
            a[i] = wave;
            if i + 1 >= first + signal {
                b[i] = sum / signal as f64;
                sum = crate::utils::drop_term(sum, a[i + 1 - signal], || {
                    a[i + 2 - signal..=i].iter().copied()
                });
            }
        }
        a[first..first + signal - 1].fill(0.);
        Some(([a, b], first + signal - 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn changing_price_units_preserves_the_oscillator() {
        let x: [_; 80] = std::array::from_fn(|i| Some(0.7 + (i as f64 * 0.6).sin() * 0.2));
        let large = x.map(|v| v.map(|price| price * 2_f64.powi(1023)));
        assert_eq!(
            wavetrend(&large, &large, &large, 10, 21, 4),
            wavetrend(&x, &x, &x, 10, 21, 4)
        );
    }

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let load = |field: &str| load_data_nullable(&format!("../data/{symbol}.json"), field);
            let h = load("h");
            let l = load("l");
            let c = load("c");
            let scores = wavetrend(&h, &l, &c, 10, 21, 4);
            assert_indicator("wavetrend_wt1", symbol, &scores.0);
            assert_indicator("wavetrend_wt2", symbol, &scores.1);
        }
    }

    #[test]
    fn neutral_on_zero_range() {
        let x = [Some(0.); 68];
        let (a, b) = wavetrend(&x, &x, &x, 10, 21, 4);
        assert_eq!((a[41], b[41]), (Some(0.), Some(0.)));
    }
}

composite_stream!(
    Wavetrend,
    use super::super::momentum::Average;
    use super::super::momentum::Mean;
    (high, low, close),
    (channel_period: usize = 10 => DEFAULT_CHANNEL_PERIOD,
     average_period: usize = 21 => DEFAULT_AVERAGE_PERIOD,
     signal_period: usize = 4 => DEFAULT_SIGNAL_PERIOD), 2,
    {
        esa: Average = Average::with_decay(channel_period),
        dev: Average = Average::with_decay(channel_period),
        wave: Average = Average::with_decay(average_period),
        signal: Mean = Mean::default(),
        prev: Option<(f64, f64)> = None,
    },
    |s| {
        let (Some(high), Some(low), Some(close)) = (
            high.filter(|x| x.is_finite()),
            low.filter(|x| x.is_finite()),
            close.filter(|x| x.is_finite()),
        ) else {
            s.reset();
            return (None, None);
        };
        if !(s.channel_period >= 2
            && [s.channel_period, s.average_period, s.signal_period]
                .iter()
                .all(|n| (1..=100_000).contains(n)))
        {
            return (None, None);
        }

        let scale = 0.25 / s.channel_period.next_power_of_two() as f64;
        let price = (high * scale + low * scale + close * scale) / 3.;
        let Some(esa) = s.esa.update(price) else {
            return (None, None);
        };
        let z = if s.prev.replace((price, esa)) == Some((price, esa)) {
            0.
        } else {
            price - esa
        };
        let Some(dev) = s.dev.update(z.abs()) else {
            return (None, None);
        };
        let ci = if dev * 0.015 > 0. {
            z / (0.015 * dev)
        } else {
            0.
        };
        let Some(wave) = s.wave.update(ci) else {
            return (None, None);
        };
        let Some(signal) = s.signal.update(wave, s.signal_period) else {
            return (None, None);
        };
        (Some(wave), Some(signal))
    }
);
