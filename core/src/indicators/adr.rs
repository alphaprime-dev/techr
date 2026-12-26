pub fn adr(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    average_difference(highs, lows, period)
}

pub fn qstick(opens: &[Option<f64>], closes: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    average_difference(closes, opens, period)
}

fn average_difference(a: &[Option<f64>], b: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; a.len()];
    if a.len() != b.len() || period == 0 || period > a.len() {
        return out;
    }
    let (mut sum, mut count) = (0.0, 0);
    for (i, result) in out.iter_mut().enumerate() {
        let Some(diff) = a[i].zip(b[i]).map(|(x, y)| x - y).filter(|x| x.is_finite()) else {
            (sum, count) = (0.0, 0);
            continue;
        };
        sum += diff;
        count += 1;
        if count >= period {
            *result = Some(sum / period as f64);
            let start = i + 1 - period;
            sum -= a[start].unwrap() - b[start].unwrap();
        }
    }
    out
}
