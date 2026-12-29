pub(super) fn vidya_values<T: Copy + Into<Option<f64>>>(
    data: &[T],
    period: usize,
    cmo_period: usize,
) -> Vec<Option<f64>> {
    if period == 1 && cmo_period >= 2 {
        return data
            .iter()
            .map(|&x| x.into().filter(|v| v.is_finite()))
            .collect();
    }
    let mut out = vec![None; data.len()];
    if period == 0 || cmo_period < 2 || cmo_period >= data.len() {
        return out;
    }
    let alpha = 2. / (period as f64 + 1.);
    vidya_run(
        data,
        cmo_period,
        alpha,
        |v| v.into().filter(|x| x.is_finite()),
        |i, v| out[i] = Some(v),
    );
    out
}

pub(super) fn vidya_run<T: Copy + Into<Option<f64>>>(
    data: &[T],
    cmo_period: usize,
    alpha: f64,
    price: impl Fn(T) -> Option<f64>,
    mut emit: impl FnMut(usize, f64),
) {
    let (mut avg, mut total, mut prev) = (0., 0., 0.);
    let (mut start, mut last_change) = (0, 0);
    for (i, &value) in data.iter().enumerate() {
        let Some(x) = price(value) else {
            start = i + 1;
            continue;
        };
        if i == start {
            avg = x;
            total = 0.;
            prev = x;
            continue;
        }
        let change = (x - prev).abs();
        prev = x;
        if change != 0. {
            last_change = i;
        }
        let base = i.saturating_sub(cmo_period).max(start);
        total += change;
        let old = data[base].into().unwrap();
        if total > 0. {
            let weight = alpha * ((x - old).abs() / total).min(1.);
            avg += weight * (x - avg);
        }
        if i - start >= cmo_period {
            emit(i, avg);
            total = if last_change <= base + 1 {
                0.
            } else {
                total - (data[base + 1].into().unwrap() - old).abs()
            };
        }
    }
}

#[test]
fn a_single_new_move_has_full_efficiency_after_fractional_moves_expire() {
    let prices = [1.1, 0.2, 0., 0., 1e-30].map(Some);
    assert_eq!(super::er(&prices, 2)[4], Some(1.));
    assert!((vidya_values(&prices, 3, 2)[4].unwrap() - 0.08125).abs() < 1e-15);
}
