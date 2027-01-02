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
    for start in (0..=x.len() - period).step_by(block_size) {
        let mut sums = Triangle::seed(x[start..start + period].iter().copied());
        let end = start + period - 1;
        out[start] = O::from(sums.value());
        for i in end + 1..x.len().min(end + block_size) {
            sums.slide(x[i - period], &x[i + 1 - period..=i], period);
            out[i + 1 - period] = O::from(sums.value());
        }
    }
}

// The triangular weights are the convolution of two box windows.
#[derive(Clone, Default)]
struct Triangle {
    base: f64,
    first: f64,
    last: f64,
    weighted: f64,
    scale: f64,
}

impl Triangle {
    fn seed(window: impl ExactSizeIterator<Item = f64> + Clone) -> Self {
        let period = window.len();
        let left = period.div_ceil(2);
        let right = period + 1 - left;
        let scale = 1.0 / (left as f64 * right as f64);
        let base = window.clone().next().unwrap();
        let mut sums = Self {
            base,
            scale,
            ..Self::default()
        };
        for (j, v) in window.enumerate() {
            sums.weighted += (v - base) * (j + 1).min(period - j) as f64;
            if j < left {
                sums.first += v - base;
            }
            if j >= right {
                sums.last += v - base;
            }
        }
        sums
    }

    fn slide<W: std::ops::Index<usize, Output = f64> + ?Sized>(
        &mut self,
        expired: f64,
        window: &W,
        period: usize,
    ) {
        let left = period.div_ceil(2);
        let right = period + 1 - left;
        self.last += window[period - 1] - self.base;
        self.weighted += self.last - self.first;
        self.first += window[left - 1] - expired;
        self.last -= window[right - 1] - self.base;
    }

    fn value(&self) -> f64 {
        self.base + self.weighted * self.scale
    }
}

composite_stream!(
    Trima,
    use super::Triangle;
    (data), (period: usize = 30 => DEFAULT_PERIOD), 1,
    {
        prices: crate::indicators::history::History<f64> = Default::default(),
        offset: usize = 0,
        sums: Triangle = Triangle::default(),
    },
    |s| {
        let Some(price) = data.filter(|p| p.is_finite()) else {
            s.reset();
            return None;
        };
        if s.period == 0 { return None; }
        if s.period == 1 { return Some(price); }
        let old = if s.prices.len() == s.period { s.prices.pop_front() } else { None };
        s.prices.push_back(price);
        if s.prices.len() < s.period { return None; }
        if s.offset == 0 {
            s.sums = Triangle::seed(s.prices.iter().copied());
        } else {
            s.sums.slide(old?, &s.prices, s.period);
        }
        s.offset = (s.offset + 1) % s.period.max(256);
        Some(s.sums.value())
    }
);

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
        let mut stream = super::stream::Trima::new(257);
        assert_eq!(stream.initialize(&prices), serial);
    }

    #[test]
    fn trima_keeps_the_same_origin_after_an_outlier_expires() {
        let mut state = super::stream::Trima::new(2);
        let values = [1., 1e12, 1.2, 2.4].map(Some);
        assert_eq!(super::stream::Trima::new(1).initialize(&values), values);
        state.initialize(&values[..3]);
        assert_eq!(state.preview(2.4), trima(&values, 2)[3]);
    }
}
