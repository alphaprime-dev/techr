/// Fast minus slow exponential moving average.
pub fn apo(data: &[Option<f64>], fast_period: usize, slow_period: usize) -> Vec<Option<f64>> {
    apo_from_iter(data.iter().copied(), fast_period, slow_period)
}

pub fn apo_from_iter(
    mut rows: impl ExactSizeIterator<Item = Option<f64>>,
    fast_period: usize,
    slow_period: usize,
) -> Vec<Option<f64>> {
    let len = rows.len();
    let mut consumed = 0;
    let (fast, slow) = (fast_period.min(slow_period), fast_period.max(slow_period));
    if fast < 2 || slow > len {
        return vec![None; len];
    }
    let fast_alpha = 2.0 / (fast as f64 + 1.0);
    let slow_alpha = 2.0 / (slow as f64 + 1.0);
    let mut short: f64 = 0.0;
    let mut long = 0.0;
    for count in 1..=slow {
        let Some(price) = rows.find_map(|v| {
            consumed += 1;
            v.filter(|x| x.is_finite())
        }) else {
            return vec![None; len];
        };
        long += price;
        if count <= fast {
            short += price;
            if count == fast {
                short /= fast as f64;
            }
        } else {
            short = short.mul_add(1.0 - fast_alpha, price * fast_alpha);
        }
    }
    long /= slow as f64;
    let mut out = vec![None; len];
    out[consumed - 1] = Some(short - long);
    for (v, result) in rows.zip(&mut out[consumed..]) {
        let Some(price) = v.filter(|x| x.is_finite()) else {
            continue;
        };
        short = short.mul_add(1.0 - fast_alpha, price * fast_alpha);
        long = long.mul_add(1.0 - slow_alpha, price * slow_alpha);
        *result = Some(short - long);
    }
    out
}
