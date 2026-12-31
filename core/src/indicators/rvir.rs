use super::rvi::{rvi_impl, rvi_warmup};
use crate::utils::WindowValue;

/// Refined relative volatility index averaging high and low volatility signals.
pub fn rvir(
    high: &[Option<f64>],
    low: &[Option<f64>],
    period: usize,
    stddev_period: usize,
) -> Vec<Option<f64>> {
    if high.len() != low.len() {
        return vec![None; high.len()];
    }
    rvir_impl(high, low, period, stddev_period)
}

/// Compute [`rvir`] on two finite price series and return its warm-up length.
pub fn rvir_dense(
    high: &[f64],
    low: &[f64],
    period: usize,
    stddev_period: usize,
) -> Option<(Vec<f64>, usize)> {
    let warmup = rvi_warmup(&[high, low], period, stddev_period)?;
    Some((rvir_impl(high, low, period, stddev_period), warmup))
}

fn rvir_impl<T: WindowValue>(high: &[T], low: &[T], period: usize, stddev_period: usize) -> Vec<T> {
    let compute = |data: &[T]| rvi_impl(data, period, stddev_period);
    #[cfg(feature = "parallel")]
    let (mut a, b) = if crate::utils::parallel_chunk_size(high.len(), 1).is_some() {
        rayon::join(|| compute(high), || compute(low))
    } else {
        (compute(high), compute(low))
    };
    #[cfg(not(feature = "parallel"))]
    let (mut a, b) = (compute(high), compute(low));
    for (x, y) in a.iter_mut().zip(b) {
        *x = match ((*x).into(), y.into()) {
            (Some(u), Some(v)) => T::from((u + v) / 2.),
            _ => T::default(),
        };
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l] = ["h", "l"].map(|field| load_data_nullable(&path, field));
            assert_indicator("rvir", symbol, &rvir(&h, &l, 14, 10));
        }
    }

    #[test]
    fn refined_rvi_waits_for_both_sides_after_a_gap() {
        let low = [Some(1.), None, Some(1.), Some(1.), Some(1.)];
        assert_eq!(
            rvir(&[Some(2.); 5], &low, 2, 2),
            [None, None, None, None, Some(50.)]
        );
    }
}

composite_stream!(
    Rvir,
    use super::super::rvi::stream::Rvi;
    (high, low),
    (period: usize = 14 => DEFAULT_PERIOD,
     stddev_period: usize = 10 => DEFAULT_STDDEV_PERIOD), 1,
    {
        a: Rvi = Rvi::new(period, stddev_period),
        b: Rvi = Rvi::new(period, stddev_period),
    },
    |s| {
        let a = s.a.commit(high);
        let b = s.b.commit(low);
        Some((a? + b?) / 2.)
    }
);
