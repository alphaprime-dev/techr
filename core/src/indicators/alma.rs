#[cfg(feature = "parallel")]
use rayon::prelude::*;

const LANES: usize = 36;

/// Return the Arnaud Legoux moving average using Gaussian weights with a discrete center.
pub fn alma(data: &[Option<f64>], period: usize, sigma: f64, offset: f64) -> Vec<Option<f64>> {
    let values: Vec<_> = data.iter().map(|x| x.unwrap_or(f64::NAN)).collect();
    alma_dense(&values, period, sigma, offset)
}

/// ALMA over contiguous prices. Non-finite prices break the window.
pub fn alma_dense(data: &[f64], period: usize, sigma: f64, offset: f64) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period == 0
        || period > data.len()
        || !sigma.is_finite()
        || sigma < 0.01
        || !(0.0..=1.0).contains(&offset)
    {
        return out;
    }
    let (weights, total) = weights(period, sigma, offset);
    let compute = |x: &[f64], results: &mut [Option<f64>]| {
        let full = results.len() / LANES * LANES;
        // Each lane accumulates a consecutive window in the original price order.
        for (batch, rows) in results[..full].chunks_exact_mut(LANES).enumerate() {
            let mut sums = [0.0; LANES];
            for (&weight, prices) in weights.iter().zip(x[batch * LANES..].windows(LANES)) {
                for (sum, &price) in sums.iter_mut().zip(prices.first_chunk::<LANES>().unwrap()) {
                    *sum = price.mul_add(weight, *sum);
                }
            }
            for (row, sum) in rows.iter_mut().zip(sums) {
                *row = Some(sum / total);
            }
        }
        for (window, result) in x[full..].windows(period).zip(&mut results[full..]) {
            let sum = window
                .iter()
                .zip(&weights)
                .fold(0.0, |s, (&v, &w)| v.mul_add(w, s));
            *result = Some(sum / total);
        }
    };
    let mut apply = |start: usize, x: &[f64]| {
        if x.len() < period {
            return;
        }

        let results = &mut out[start + period - 1..start + x.len()];
        // Only split runs large enough to amortize scheduling across the shared pool.
        #[cfg(feature = "parallel")]
        if results.len().saturating_mul(period) >= 2_500_000 && results.len() >= 2 * LANES {
            let chunk = results.len().div_ceil(64).next_multiple_of(LANES);
            results
                .par_chunks_mut(chunk)
                .enumerate()
                .for_each(|(i, rows)| compute(&x[i * chunk..], rows));
            return;
        }
        compute(x, results);
    };
    // A full scan allows vectorized finite checks on dense input.
    if data.iter().fold(true, |ok, x| ok & x.is_finite()) {
        apply(0, data);
        return out;
    }
    let mut next_start = 0;
    for x in data.split(|v| !v.is_finite()) {
        let start = next_start;
        next_start += x.len() + 1;
        apply(start, x);
    }
    out
}

composite_stream!(
    Alma,
    use crate::indicators::history::History;
    use std::sync::Arc;
    (data),
    (period: usize = 9 => DEFAULT_PERIOD, sigma: f64 = 6.0 => DEFAULT_SIGMA, offset: f64 = 0.85 => DEFAULT_OFFSET), 1,
    {
        prices: History<f64> = History::new(),
        kernel: Option<Arc<(Vec<f64>, f64)>> = None
    },
    |s| {
        if s.period == 0 || !s.sigma.is_finite() || s.sigma < 0.01 || !(0.0..=1.0).contains(&s.offset) {
            return None;
        }
        let Some(x) = data.filter(|x| x.is_finite()) else {
            s.prices.clear();
            return None;
        };
        s.prices.push_back(x);
        if s.prices.len() < s.period { return None; }
        let kernel = s.kernel.get_or_insert_with(|| Arc::new(super::weights(s.period, s.sigma, s.offset)));
        let (weights, total) = &**kernel;
        let sum = s.prices.iter().zip(weights).fold(0., |acc, (&v, &w)| v.mul_add(w, acc));
        s.prices.pop_front();
        Some(sum / total)
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centered_average_tracks_a_long_linear_trend_and_restarts_after_a_gap() {
        // Given
        let mut prices: Vec<_> = (0..22_001).map(|i| Some(i as f64)).collect();
        prices[11_000] = None;

        // When
        let values = alma(&prices, 251, 6.0, 0.5);

        // Then
        assert_eq!(values.len(), prices.len());
        assert!(values[..250].iter().all(Option::is_none));
        assert!(values[11_000..11_251].iter().all(Option::is_none));
        for i in (250..11_000).chain(11_251..prices.len()) {
            assert!((values[i].unwrap() - (i - 125) as f64).abs() < 1e-9);
        }
    }
}

fn weights(period: usize, sigma: f64, offset: f64) -> (Vec<f64>, f64) {
    let center = (offset * (period - 1) as f64).floor();
    let scale = sigma / period as f64;
    let weights: Vec<_> = (0..period)
        .map(|i| (-0.5 * ((i as f64 - center) * scale).powi(2)).exp())
        .collect();
    let total: f64 = weights.iter().sum();
    (weights, total)
}
