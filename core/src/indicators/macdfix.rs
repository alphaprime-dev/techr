use super::momentum::{runs, seed, write_macd, Average};
use crate::utils::WindowValue;

/// MACD with fixed 12/26 smoothing constants of 0.15 and 0.075.
pub fn macdfix(
    c: &[Option<f64>],
    signal: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>, Vec<Option<f64>>) {
    macdfix_impl(c, signal)
}

impl super::FinitePrices<'_> {
    /// Fixed-period MACD values, signal, histogram and their common warm-up.
    pub fn macdfix(&self, signal: usize) -> Option<([Vec<f64>; 3], usize)> {
        let warmup = 24usize.checked_add(signal)?;
        if !(1..=100_000).contains(&signal) || warmup >= self.0.len() {
            return None;
        }
        let (a, b, c) = macdfix_impl(self.0, signal);
        Some(([a, b, c], warmup))
    }
}

fn macdfix_impl<T: WindowValue>(c: &[T], signal: usize) -> (Vec<T>, Vec<T>, Vec<T>) {
    let mut out = (
        vec![T::default(); c.len()],
        vec![T::default(); c.len()],
        vec![T::default(); c.len()],
    );
    if !(1..=100_000).contains(&signal) {
        return out;
    }
    runs([c], |r| {
        if r.len() < 26 {
            return;
        }
        let mut fast = seed(&c[r.start + 14..r.start + 26]);
        let mut slow = seed(&c[r.start..r.start + 26]);
        let mut avg = Average::new(signal);
        for (i, price) in c.iter().enumerate().take(r.end).skip(r.start + 25) {
            if i > r.start + 25 {
                let close = (*price).into().unwrap();
                fast = 0.85_f64.mul_add(fast, (1. - 0.85) * close);
                slow = 0.925_f64.mul_add(slow, (1. - 0.925) * close);
            }
            let value = fast - slow;
            if let Some(s) = avg.update(value) {
                write_macd(&mut out, i, value, s);
            }
        }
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
            let c = load_data_nullable(&path, "c");
            let (macd, macdsignal, macdhist) = macdfix(&c, 9);
            assert_indicator("macdfix_macd", symbol, &macd);
            assert_indicator("macdfix_macdsignal", symbol, &macdsignal);
            assert_indicator("macdfix_macdhist", symbol, &macdhist);
        }
    }

    super::super::momentum::flat_after_gap!(
        macdfix_seeds_both_legs_before_the_signal,
        27,
        0.,
        |x| { macdfix(&x, 3).1 }
    );
}
