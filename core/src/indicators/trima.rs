use crate::utils::for_each_finite_run;

/// Return the triangular moving average, giving the most weight to the center of each window.
pub fn trima(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period == 1 {
        return crate::ema(data, 1);
    }
    let mut out = vec![None; data.len()];
    if period == 0 || period > data.len() {
        return out;
    }
    for_each_finite_run(data, period, |offset, x| {
        compute(x, period, &mut out[offset + period - 1..offset + x.len()])
    });
    out
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`trima`].
    pub fn trima(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        if period < 2 || period > self.0.len() {
            return None;
        }
        let mut out = vec![0.; self.0.len()];
        compute(self.0, period, &mut out[period - 1..]);
        Some((out, period - 1))
    }
}

fn compute<O: From<f64> + Send>(x: &[f64], period: usize, out: &mut [O]) {
    #[cfg(feature = "parallel")]
    use rayon::prelude::*;
    // Keep every chunk aligned with the original triangular sum resets.
    let block = period.max(256);
    #[cfg(feature = "parallel")]
    if let Some(chunk) = crate::utils::parallel_chunk_size(out.len(), block) {
        out.par_chunks_mut(chunk).enumerate().for_each(|(i, rows)| {
            let start = i * chunk;
            run(
                &x[start..start + rows.len() + period - 1],
                period,
                block,
                rows,
            )
        });
        return;
    }
    run(x, period, block, out)
}

fn run<O: From<f64>>(x: &[f64], period: usize, block_size: usize, out: &mut [O]) {
    let left = period.div_ceil(2);
    let right = period + 1 - left;
    let scale = 1.0 / (left as f64 * right as f64);

    // The triangular weights are the convolution of two box windows.
    for start in (0..=x.len() - period).step_by(block_size) {
        let seed = |start: usize| {
            let base = x[start];
            let mut weighted = 0.0;
            let mut first = 0.0;
            let mut last = 0.0;
            for (j, &v) in x[start..start + period].iter().enumerate() {
                weighted += (v - base) * (j + 1).min(period - j) as f64;
                if j < left {
                    first += v - base;
                }
                if j >= right {
                    last += v - base;
                }
            }
            (base, weighted, first, last)
        };
        let (mut base, mut weighted, mut first, mut last) = seed(start);
        let end = start + period - 1;
        out[start] = O::from(base + weighted * scale);
        for i in end + 1..x.len().min(end + block_size) {
            last += x[i] - base;
            weighted += last - first;
            first += x[i - right + 1] - x[i - period];
            last -= x[i - left + 1] - base;
            if crate::utils::needs_rebuild(base + weighted * scale, x[i - period])
                && (x[i].abs() < x[i - period].abs() || !weighted.is_finite())
            {
                (base, weighted, first, last) = seed(i + 1 - period);
            }
            out[i + 1 - period] = O::from(base + weighted * scale);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::trima;

    #[test]
    fn trima_preserves_rounding_and_gap_recovery_across_chunks() {
        let mut prices = (0..80_513)
            .map(|i| Some((i % 311) as f64 / 17.0))
            .collect::<Vec<_>>();
        prices[39_872] = None;
        let mut serial = vec![None; prices.len()];
        super::for_each_finite_run(&prices, 257, |offset, x| {
            super::run(x, 257, 257, &mut serial[offset + 256..offset + x.len()]);
        });

        assert_eq!(trima(&prices, 257), serial);
    }
}

#[test]
fn recovers_after_dominant_value_expires() {
    let x = [1e20, 1., 2., 3., 4., 5.].map(Some);
    let values = trima(&x, 3);
    let x = &x[1..];
    let fresh = trima(x, 3);
    assert_eq!(&values[3..], &fresh[2..]);
}
