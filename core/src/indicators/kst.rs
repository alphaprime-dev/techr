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
        let back = periods.map(|n| warmup(n, roc_ma));
        let first = roc.iter().zip(back).map(|(r, b)| r + b).max().unwrap();
        let delay = warmup(signal, signal_ma);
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
                for (value, (&new, &old)) in
                    values.iter_mut().zip(rates[back[j]..].iter().zip(&rates))
                {
                    sum += new;
                    *value += weight * (sum / periods[j] as f64);
                    sum -= old;
                }
            } else {
                let raw: Line = rates.map(Some).collect();
                let smoothed = smooth(&raw, periods[j], roc_ma);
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
                total -= sums[i - delay];
            }
            return Some(([line, sig], first + delay));
        }
        let src: Line = sums.iter().copied().map(Some).collect();
        let averaged = smooth(&src, signal, signal_ma);
        let rows = first + delay..len_rows;

        for (v, s) in sig[rows].iter_mut().zip(&averaged[delay..]) {
            *v = s.unwrap_or(f64::NAN);
        }
        Some(([line, sig], first + delay))
    }
}

fn smooth(x: &[Option<f64>], period: usize, ma: MaType) -> Line {
    if period == 1 {
        x.to_vec()
    } else {
        ma.apply(x, period)
    }
}

fn warmup(n: usize, ma: MaType) -> usize {
    if n == 1 {
        return 0;
    }
    match ma {
        MaType::Dema => 2 * (n - 1),
        MaType::Tema => 3 * (n - 1),
        MaType::T3 => 6 * (n - 1),
        MaType::Kama => n,
        MaType::Mama => 32,
        MaType::Hma => n + n.isqrt() - 2,
        MaType::Identity => 0,
        MaType::Zlema => n - 1 + (n - 1) / 2,
        MaType::Vidya => (3 * n + 2) / 4,
        MaType::Ssf => (n - 1).max(3),
        _ => n - 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_market_prices() {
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
