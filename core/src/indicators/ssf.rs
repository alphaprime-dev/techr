/// Return Ehlers' two-pole Super Smoother, restarting after gaps.
pub fn ssf(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    ssf_from_iter(data.iter().copied(), period)
}

/// Compute [`ssf`] from a stream of nullable prices.
pub fn ssf_from_iter(
    data: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
) -> Vec<Option<f64>> {
    compute(data.map(|v| v.filter(|x| x.is_finite())), period)
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`ssf`].
    pub fn ssf(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        if !(period >= 2 && period.max(4) <= self.0.len()) {
            return None;
        }
        Some((
            compute(self.0.iter().copied().map(Some), period),
            period.max(4) - 1,
        ))
    }
}

fn compute<O: From<f64> + Default + Clone>(
    data: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
) -> Vec<O> {
    if period == 1 {
        return data.map(|v| v.map(O::from).unwrap_or_default()).collect();
    }
    let mut out = vec![O::default(); data.len()];
    if period == 0 || period > data.len() {
        return out;
    }
    let (a, b, c) = coefficients(period);
    let warmup = period.max(4);
    let mut rows = data.zip(&mut out);
    'run: loop {
        let (mut older, mut prev, mut last) = (0.0, 0.0, 0.0);
        for count in 1..=warmup {
            let Some((v, row)) = rows.next() else {
                return out;
            };
            let Some(price) = v else {
                continue 'run;
            };
            let value = if count <= 3 {
                price
            } else {
                b.mul_add(prev, c.mul_add(older, a * (price + last)))
            };
            older = prev;
            prev = value;
            last = price;
            if count == warmup {
                *row = O::from(value);
            }
        }
        // Unroll two sequential updates without reordering the recurrence.
        loop {
            for _ in 0..2 {
                let Some((v, row)) = rows.next() else {
                    return out;
                };
                let Some(price) = v else {
                    continue 'run;
                };
                let value = b.mul_add(prev, c.mul_add(older, a * (price + last)));
                older = prev;
                prev = value;
                last = price;
                *row = O::from(value);
            }
        }
    }
}

fn coefficients(period: usize) -> (f64, f64, f64) {
    // TA-Lib uses a truncated pi for decay and degrees for the phase.
    #[allow(clippy::approx_constant)]
    let decay = (-1.414 * 3.14159 / period as f64).exp();
    let phase = (1.414 * 180.0 / period as f64).to_radians();
    let b = 2.0 * decay * phase.cos();
    let c = -decay * decay;
    let a = (1.0 - b - c) * 0.5;
    (a, b, c)
}

composite_stream!(
    Ssf,
    (value),
    (period: usize = 10 => DEFAULT_PERIOD), 1,
    {
        coefficients: (f64, f64, f64) = super::coefficients(period.max(1)),
        count: usize = 0,
        older: f64 = 0.,
        prev: f64 = 0.,
        last: f64 = 0.,
    },
    |s| {
        let Some(price) = value.filter(|v| v.is_finite()) else {
            s.count = 0;
            return None;
        };
        if s.period <= 1 {
            return (s.period == 1).then_some(price);
        }
        s.count += 1;
        let current = if s.count <= 3 {
            price
        } else {
            let (a, b, c) = s.coefficients;
            b.mul_add(s.prev, c.mul_add(s.older, a * (price + s.last)))
        };
        s.older = s.prev;
        s.prev = current;
        s.last = price;
        (s.count >= s.period.max(4)).then_some(current)
    }
);

#[cfg(test)]
mod tests {

    #[test]
    fn stream_tracks_changes_across_gaps_and_reinitialization() {
        let mut data: Vec<_> = (0..100)
            .map(|i| Some(((i * 13) % 29) as f64 / 5.))
            .collect();
        data[48] = None;
        let expected = super::ssf(&data, 10);
        let mut state = super::stream::Ssf::default();
        for (i, &v) in data.iter().enumerate() {
            state.preview(999.);
            let point = expected[i];
            assert_eq!(state.preview(v), point);
            assert_eq!(state.commit(v), point);
        }
        assert_eq!(state.initialize(&data), expected);
    }
}
