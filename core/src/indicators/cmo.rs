pub fn cmo(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 || period >= data.len() {
        return out;
    }
    let n = period as f64;
    let inv = n.recip();
    let (mut up, mut down, mut count) = (0.0, 0.0, 0);
    for (pair, value) in data.windows(2).zip(&mut out[1..]) {
        let (Some(a), Some(b)) = (
            pair[0].filter(|v| v.is_finite()),
            pair[1].filter(|v| v.is_finite()),
        ) else {
            (up, down, count) = (0.0, 0.0, 0);
            continue;
        };
        let delta = b - a;
        if count == period {
            up *= n - 1.0;
            down *= n - 1.0;
        } else {
            count += 1;
        }
        up += delta.max(0.0);
        down += (-delta).max(0.0);
        if count == period {
            up *= inv;
            down *= inv;
            *value = Some(if up + down == 0.0 {
                0.0
            } else {
                100.0 * ((up - down) / (up + down))
            });
        }
    }
    out
}
