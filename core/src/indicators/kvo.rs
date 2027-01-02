use crate::utils::{finite_window, WindowValue};

/// Klinger volume oscillator and its exponential signal line.
pub fn kvo(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    v: &[Option<f64>],
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    kvo_impl(h, l, c, v, fast, slow, signal)
}

/// Compute [`kvo`] on finite columns, returning aligned values and their common warm-up length.
pub fn kvo_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    v: &[f64],
    fast: usize,
    slow: usize,
    signal: usize,
) -> Option<([Vec<f64>; 2], usize)> {
    if fast.min(slow).min(signal) < 2
        || fast.max(slow).max(signal) > 100_000
        || fast.max(slow).max(signal) >= h.len()
        || !finite_window(&[h, l, c, v], fast.max(slow).max(signal) + 1)
    {
        return None;
    }
    let values = kvo_impl(h, l, c, v, fast, slow, signal);
    Some(([values.0, values.1], fast.max(slow).max(signal)))
}

fn kvo_impl<T: WindowValue>(
    h: &[T],
    l: &[T],
    c: &[T],
    v: &[T],
    fast: usize,
    slow: usize,
    signal: usize,
) -> (Vec<T>, Vec<T>) {
    let n = h.len();
    let (mut line, mut trigger) = (vec![T::default(); n], vec![T::default(); n]);
    let warmup = fast.max(slow).max(signal);
    if fast.min(slow).min(signal) < 2
        || fast.max(slow).max(signal) > 100_000
        || warmup >= n
        || [l.len(), c.len(), v.len()] != [n; 3]
    {
        return (line, trigger);
    }
    let mut state = Klinger::default();
    for i in 0..n {
        let Some(((x, y), (z, volume))) = h[i]
            .finite()
            .zip(l[i].finite())
            .zip(c[i].finite().zip(v[i].finite()))
        else {
            state.run = 0;
            continue;
        };
        if let (Some(line_value), Some(trigger_value)) =
            state.update(x, y, z, volume, [fast, slow, signal])
        {
            line[i] = T::from(line_value);
            trigger[i] = T::from(trigger_value);
        }
    }
    (line, trigger)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l, c, v] = ["h", "l", "c", "v"].map(|field| load_data_nullable(&path, field));
            let (kvo, kvosignal) = kvo(&h, &l, &c, &v, 34, 55, 13);
            assert_indicator("kvo_kvo", symbol, &kvo);
            assert_indicator("kvo_kvosignal", symbol, &kvosignal);
        }
    }

    #[test]
    fn klinger_waits_for_the_longest_period_even_with_zero_range() {
        let x = [Some(1.); 5];
        let (line, signal) = kvo(&x, &x, &x, &x, 2, 3, 4);
        assert_eq!(line, [None, None, None, None, Some(0.)]);
        assert_eq!(signal, line);
    }
}

#[derive(Clone, Default)]
struct Klinger {
    run: usize,
    prev: f64,
    range: f64,
    trend: f64,
    cm: f64,
    short: f64,
    long: f64,
    avg: f64,
}
impl Klinger {
    fn update(
        &mut self,
        x: f64,
        y: f64,
        z: f64,
        volume: f64,
        [fast, slow, signal]: [usize; 3],
    ) -> (Option<f64>, Option<f64>) {
        let [a, b, s] = [fast, slow, signal].map(|p| {
            let beta = (p - 1) as f64 / (p + 1) as f64;
            1. - (1. - beta)
        });
        let hlc = x + y + z;
        let dm = x - y;
        if self.run == 0 {
            self.trend = 1.;
            self.cm = dm;
        } else {
            let direction = if hlc > self.prev {
                1.
            } else if hlc < self.prev {
                -1.
            } else {
                self.trend
            };
            self.cm = if self.trend != direction {
                self.range + dm
            } else {
                self.cm + dm
            };
            self.trend = direction;
            let force = if self.cm == 0. {
                0.
            } else {
                volume * (2. * (dm / self.cm) - 1.).abs() * 100. * self.trend
            };
            if self.run == 1 {
                self.short = force;
                self.long = force;
                self.avg = 0.;
            } else {
                self.short = a.mul_add(self.short, (1. - a) * force);
                self.long = b.mul_add(self.long, (1. - b) * force);
                self.avg = s.mul_add(self.avg, (1. - s) * (self.short - self.long));
            }
        }
        self.prev = hlc;
        self.range = dm;
        self.run += 1;

        if self.run > fast.max(slow).max(signal) {
            (Some(self.short - self.long), Some(self.avg))
        } else {
            (None, None)
        }
    }
}

composite_stream!(
    Kvo,
    (high, low, close, volume),
    (fast_period: usize = 34 => DEFAULT_FAST_PERIOD,
     slow_period: usize = 55 => DEFAULT_SLOW_PERIOD,
     signal_period: usize = 13 => DEFAULT_SIGNAL_PERIOD), 2,
    {
        state: super::Klinger = super::Klinger::default(),
    },
    |s| {
        let (Some(high), Some(low), Some(close), Some(volume)) = (
            high.filter(|x| x.is_finite()),
            low.filter(|x| x.is_finite()),
            close.filter(|x| x.is_finite()),
            volume.filter(|x| x.is_finite()),
        ) else {
            s.reset();
            return (None, None);
        };
        if !([s.fast_period, s.slow_period, s.signal_period]
            .iter()
            .all(|n| (2..=100_000).contains(n)))
        {
            return (None, None);
        }
        s.state.update(
            high,
            low,
            close,
            volume,
            [s.fast_period, s.slow_period, s.signal_period],
        )
    }
);
