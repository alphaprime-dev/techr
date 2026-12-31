use super::{
    study::{studies, Line},
    FinitePrices, MaType,
};

/// Know Sure Thing and its simple moving average signal.
pub fn kst(
    data: &[Option<f64>],
    roc: [usize; 4],
    periods: [usize; 4],
    signal: usize,
) -> (Line, Line) {
    let [line, sig] = studies([data], |_, [data]| data.kst(roc, periods, signal));
    (line, sig)
}

impl FinitePrices<'_> {
    /// Return [`kst`] values and the number of leading rows to mask.
    pub fn kst(
        &self,
        roc: [usize; 4],
        periods: [usize; 4],
        signal: usize,
    ) -> Option<([Vec<f64>; 2], usize)> {
        self.kst_impl(roc, periods, signal, MaType::Sma, MaType::Sma)
    }

    pub(super) fn kst_impl(
        &self,
        roc: [usize; 4],
        periods: [usize; 4],
        signal: usize,
        roc_ma: MaType,
        signal_ma: MaType,
    ) -> Option<([Vec<f64>; 2], usize)> {
        let data = self.0;
        if !roc
            .into_iter()
            .chain(periods)
            .chain([signal])
            .all(|p| (1..=100_000).contains(&p))
        {
            return None;
        }
        let back = periods.map(|n| roc_ma.lookback(n));
        let first = roc.iter().zip(back).map(|(r, b)| r + b).max().unwrap();
        let delay = signal_ma.lookback(signal);
        let len_rows = data.len();
        if len_rows < first + delay + 1 {
            return None;
        }
        let mut line = vec![0.; len_rows];
        let mut sig = vec![0.; len_rows];
        let x = data;
        let sums = &mut line[first..];
        let component = |j: usize, values: &mut [f64]| {
            let begin = first - back[j];
            let weight = (j + 1) as f64;
            let rates = x[begin..]
                .iter()
                .zip(&x[begin - roc[j]..])
                .map(|(&v, &old)| if old == 0. { 0. } else { (v / old - 1.) * 100. });
            if matches!(roc_ma, MaType::Sma | MaType::Default) {
                let rates: Vec<_> = rates.collect();
                let mut sum = rates[..back[j]].iter().sum::<f64>();
                for (i, (value, &new)) in values.iter_mut().zip(&rates[back[j]..]).enumerate() {
                    sum += new;
                    *value += weight * (sum / periods[j] as f64);
                    sum = crate::utils::drop_term(sum, rates[i], || {
                        rates[i + 1..i + 1 + back[j]].iter().copied()
                    });
                }
            } else {
                let raw: Line = rates.map(Some).collect();
                let smoothed = roc_ma.smooth(&raw, periods[j]);
                for (out, v) in values.iter_mut().zip(&smoothed[back[j]..]) {
                    *out += weight * v.unwrap_or(f64::NAN);
                }
            }
        };
        #[cfg(feature = "parallel")]
        if crate::utils::parallel_chunk_size(sums.len(), 1).is_some() {
            use rayon::prelude::*;
            // Reuse both output buffers, then combine the four ROC lines in fixed order.
            let second = &mut sig[first..];
            let mut third = vec![0.; sums.len()];
            let mut fourth = vec![0.; sums.len()];
            [&mut *sums, &mut *second, &mut third[..], &mut fourth[..]]
                .into_par_iter()
                .enumerate()
                .for_each(|(j, rows)| component(j, rows));
            for i in 0..sums.len() {
                sums[i] = sums[i] + second[i] + third[i] + fourth[i];
            }
        } else {
            for j in 0..4 {
                component(j, sums);
            }
        }
        #[cfg(not(feature = "parallel"))]
        for j in 0..4 {
            component(j, sums);
        }
        if matches!(signal_ma, MaType::Sma | MaType::Default) {
            let mut total = sums[..delay].iter().sum::<f64>();
            for i in delay..sums.len() {
                total += sums[i];
                sig[first + i] = total / signal as f64;
                total = crate::utils::drop_term(total, sums[i - delay], || {
                    sums[i + 1 - delay..=i].iter().copied()
                });
            }
            return Some(([line, sig], first + delay));
        }
        let src: Line = sums.iter().copied().map(Some).collect();
        let averaged = signal_ma.smooth(&src, signal);
        let rows = first + delay..len_rows;

        for (v, s) in sig[rows].iter_mut().zip(&averaged[delay..]) {
            *v = s.unwrap_or(f64::NAN);
        }
        Some(([line, sig], first + delay))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn recovers_after_dominant_value_expires() {
        let x = [1., 1e20, 1., 2., 4., 8., 16.].map(Some);
        let (line, signal) = kst(&x, [1; 4], [2; 4], 2);
        assert_eq!(line[4], Some(1000.));
        assert_eq!(signal[5], Some(1000.));
    }

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let c = load_data_nullable(&format!("../data/{symbol}.json"), "c");
            let scores = kst(&c, [10, 15, 20, 30], [10, 10, 10, 15], 9);
            assert_indicator("kst_kst", symbol, &scores.0);
            assert_indicator("kst_kstsignal", symbol, &scores.1);
        }
    }

    #[test]
    fn neutral_on_zero_range() {
        let x = [Some(0.); 68];
        let (a, b) = kst(&x, [10, 15, 20, 30], [10, 10, 10, 15], 9);
        assert_eq!((a[52], b[52]), (Some(0.), Some(0.)));
    }

    #[test]
    fn accepts_smoothing_period_above_ten_thousand() {
        let prices = vec![Some(1.); 10_002];
        let periods = [10_001, 1, 1, 1];
        let (line, signal) = kst(&prices, [1; 4], periods, 1);
        assert_eq!(&line[10_000..], &[None, Some(0.)]);
        assert_eq!(&signal[10_000..], &[None, Some(0.)]);
    }

    #[cfg(feature = "parallel")]
    #[test]
    fn preserves_order_across_parallel_windows() {
        let high: Vec<_> = (0..35027)
            .map(|i| Some(2.0 + ((i * 37) % 101) as f64 / 7.0))
            .collect();
        let run = || kst(&high, [10, 15, 20, 30], [10, 10, 10, 15], 9);
        // Nested work stays sequential, providing a reference for each boundary.
        let sequential = rayon::join(run, || ()).0;
        assert_eq!(run(), sequential);
    }
}

use super::momentum::MovingMean;

#[derive(Clone)]
pub(super) struct Curve {
    rates: [usize; 4],
    starts: [usize; 4],
    averages: [MovingMean; 4],
    signal: MovingMean,
    prices: crate::indicators::history::History<f64>,
    index: usize,
    first: usize,
    ready: usize,
}
impl Curve {
    pub(super) fn new(
        roc: [usize; 4],
        periods: [usize; 4],
        signal: usize,
        kind: MaType,
        trigger: MaType,
    ) -> Option<Self> {
        if !roc
            .into_iter()
            .chain(periods)
            .chain([signal])
            .all(|p| (1..=100000).contains(&p))
        {
            return None;
        }
        let back = periods.map(|p| kind.lookback(p));
        let first = roc.iter().zip(back).map(|(r, b)| r + b).max()?;
        let average = |p, k| MovingMean::new(p, k, matches!(k, MaType::Sma | MaType::Default));
        Some(Self {
            rates: roc,
            starts: back.map(|b| first - b),
            averages: periods.map(|p| average(p, kind)),
            signal: average(signal, trigger),
            prices: Default::default(),
            index: 0,
            first,
            ready: first + trigger.lookback(signal),
        })
    }
    pub(super) fn update(&mut self, x: f64) -> (Option<f64>, Option<f64>) {
        let i = self.index;
        self.index += 1;
        let mut line = 0.;
        for j in 0..4 {
            if i >= self.starts[j] {
                let old = self.prices[self.prices.len() - self.rates[j]];
                let rate = if old == 0. { 0. } else { (x / old - 1.) * 100. };
                line += (j + 1) as f64 * self.averages[j].update(rate).unwrap_or(f64::NAN);
            }
        }
        if self.prices.len() == *self.rates.iter().max().unwrap() {
            self.prices.pop_front();
        }
        self.prices.push_back(x);
        if i < self.first {
            return (None, None);
        }
        let Some(sig) = self.signal.update(line) else {
            return (None, None);
        };
        if i < self.ready {
            return (None, None);
        }
        (
            (!line.is_nan()).then_some(line),
            (!sig.is_nan()).then_some(sig),
        )
    }
}

composite_stream!(
    Kst,
    use crate::MaType;
    (close),
    (roc: [usize; 4] = [10, 15, 20, 30] => DEFAULT_ROC,
     periods: [usize; 4] = [10, 10, 10, 15] => DEFAULT_PERIODS,
     signal_period: usize = 9 => DEFAULT_SIGNAL_PERIOD), 2,
    {
        state: Option<super::super::kst::Curve> = super::super::kst::Curve::new(roc, periods, signal_period, MaType::Sma, MaType::Sma),
    },
    |s| {
        let Some(close) = close.filter(|x| x.is_finite()) else {
            s.reset();
            return (None, None);
        };

        let Some(curve) = &mut s.state else {
            return (None, None);
        };
        curve.update(close)
    }
);
