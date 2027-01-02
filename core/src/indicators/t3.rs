/// Return Tillson's T3 moving average using six EMA stages and the supplied volume factor.
pub fn t3(data: &[Option<f64>], period: usize, vfactor: f64) -> Vec<Option<f64>> {
    t3_from_iter(data.iter().copied(), period, vfactor)
}

/// Compute [`t3`] from a stream of nullable prices.
pub fn t3_from_iter(
    rows: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
    vfactor: f64,
) -> Vec<Option<f64>> {
    compute(rows.map(|v| v.filter(|x| x.is_finite())), period, vfactor)
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`t3`].
    pub fn t3(&self, period: usize, vfactor: f64) -> Option<(Vec<f64>, usize)> {
        if !(period >= 2
            && (0.0..=1.0).contains(&vfactor)
            && period - 1 <= self.0.len().saturating_sub(1) / 6)
        {
            return None;
        }
        Some((
            compute(self.0.iter().copied().map(Some), period, vfactor),
            6 * (period - 1),
        ))
    }
}

fn compute<O: From<f64> + Default + Clone>(
    mut rows: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
    vfactor: f64,
) -> Vec<O> {
    let len = rows.len();
    let mut consumed = 0;
    if period == 0 || period > len || !(0.0..=1.0).contains(&vfactor) {
        return vec![O::default(); len];
    }
    if period == 1 {
        return rows.map(|v| v.map(O::from).unwrap_or_default()).collect();
    }

    let k = 2.0 / (period as f64 + 1.0);
    let [c1, c2, c3, c4] = coefficients(vfactor);
    let mut stages = [0.0; 6];
    // Seed each stage from the first full period of its predecessor.
    for stage in 0..6 {
        let mut sum = stages[stage];
        for _ in usize::from(stage > 0)..period {
            let Some(mut value) = rows.find_map(|v| {
                consumed += 1;
                v
            }) else {
                return vec![O::default(); len];
            };
            for ema in &mut stages[..stage] {
                *ema = k.mul_add(value, (1.0 - k) * *ema);
                value = *ema;
            }
            sum += value;
        }
        stages[stage] = sum / period as f64;
        if stage < 5 {
            stages[stage + 1] = stages[stage];
        }
    }
    let combine = move |s: &[f64; 6]| c1 * s[5] + c2 * s[4] + c3 * s[3] + c4 * s[2];
    let first = O::from(combine(&stages));
    std::iter::repeat_n(O::default(), consumed - 1)
        .chain([first])
        .chain(rows.map(move |v| {
            let Some(mut value) = v else {
                return O::default();
            };
            for ema in &mut stages {
                *ema = k.mul_add(value, (1.0 - k) * *ema);
                value = *ema;
            }
            O::from(combine(&stages))
        }))
        .collect()
}

fn coefficients(vfactor: f64) -> [f64; 4] {
    let v = vfactor;
    let v2 = v * v;
    let c1 = -v2 * v;
    let c2 = 3.0 * (v2 - c1);
    let c3 = -6.0 * v2 - 3.0 * (v - c1);
    let c4 = 1.0 + 3.0 * v - c1 + 3.0 * v2;
    [c1, c2, c3, c4]
}

composite_stream!(
    T3,
    (value),
    (
        period: usize = 5 => DEFAULT_PERIOD,
        vfactor: f64 = 0.7 => DEFAULT_VFACTOR
    ), 1,
    {
        stages: [f64; 6] = [0.; 6],
        stage: usize = 0,
        count: usize = 0,
        k: f64 = 2. / (period as f64 + 1.),
        coefficients: [f64; 4] = super::coefficients(vfactor),
    },
    |s| {
        let mut price = value.filter(|v| v.is_finite())?;
        if s.period == 0 || !(0.0..=1.0).contains(&s.vfactor) {
            return None;
        }
        if s.period == 1 {
            return Some(price);
        }
        for avg in &mut s.stages[..s.stage] {
            *avg = s.k.mul_add(price, (1. - s.k) * *avg);
            price = *avg;
        }
        if s.stage < 6 {
            let sum = &mut s.stages[s.stage];
            *sum += price;
            s.count += 1;
            if s.count < s.period {
                return None;
            }
            *sum /= s.period as f64;
            let seed = *sum;
            s.stage += 1;
            if s.stage < 6 {
                s.stages[s.stage] = seed;
                s.count = 1;
                return None;
            }
        }
        let [c1, c2, c3, c4] = s.coefficients;
        let s = &s.stages;
        Some(c1 * s[5] + c2 * s[4] + c3 * s[3] + c4 * s[2])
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
        let expected = super::t3(&data, 5, 0.7);
        let mut state = super::stream::T3::default();
        for (i, &v) in data.iter().enumerate() {
            state.preview(999.);
            let point = expected[i];
            assert_eq!(state.preview(v), point);
            assert_eq!(state.commit(v), point);
        }
        assert_eq!(state.initialize(&data), expected);
    }
}
