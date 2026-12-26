pub fn t3(data: &[Option<f64>], period: usize, vfactor: f64) -> Vec<Option<f64>> {
    t3_from_iter(data.iter().copied(), period, vfactor)
}

pub fn t3_from_iter(
    mut rows: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
    vfactor: f64,
) -> Vec<Option<f64>> {
    let len = rows.len();
    let mut consumed = 0;
    if period == 0 || period > len || !(0.0..=1.0).contains(&vfactor) {
        return vec![None; len];
    }
    if period == 1 {
        return rows.map(|v| v.filter(|x| x.is_finite())).collect();
    }

    let k = 2.0 / (period as f64 + 1.0);
    let v = vfactor;
    let v2 = v * v;
    let c1 = -v2 * v;
    let c2 = 3.0 * (v2 - c1);
    let c3 = -6.0 * v2 - 3.0 * (v - c1);
    let c4 = 1.0 + 3.0 * v - c1 + 3.0 * v2;
    let mut stages = [0.0; 6];
    // Seed each stage from the first full period of its predecessor.
    for stage in 0..6 {
        let mut sum = stages[stage];
        for _ in usize::from(stage > 0)..period {
            let Some(mut value) = rows.find_map(|v| {
                consumed += 1;
                v.filter(|x| x.is_finite())
            }) else {
                return vec![None; len];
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
    let combine = |s: &[f64; 6]| c1 * s[5] + c2 * s[4] + c3 * s[3] + c4 * s[2];
    let mut out = vec![None; len];
    out[consumed - 1] = Some(combine(&stages));
    for (v, result) in rows.zip(&mut out[consumed..]) {
        let Some(mut value) = v.filter(|x| x.is_finite()) else {
            continue;
        };
        for ema in &mut stages {
            *ema = k.mul_add(value, (1.0 - k) * *ema);
            value = *ema;
        }
        *result = Some(combine(&stages));
    }
    out
}
