use crate::utils::{for_each_rolling_block, map_window_chunks, WindowValue};

pub(super) fn paired<T: WindowValue>(
    first: &[T],
    second: &[T],
    period: usize,
    returns: bool,
) -> Vec<T> {
    if first.len() != second.len() {
        return vec![T::default(); first.len()];
    }
    map_window_chunks(first, period, |start, data, out| {
        let read = |s: &[T], i: usize| {
            let value = s[i].finite()?;
            if !returns {
                return Some(value);
            }
            let prev = s[i.checked_sub(1)?].finite()?;
            Some(if prev == 0.0 {
                0.0
            } else {
                (value - prev) / prev
            })
        };
        // Merge centered moments to keep small variations at large price levels.
        for_each_rolling_block(
            data.len(),
            period,
            |i| {
                Some((
                    1.0,
                    read(first, start + i)?,
                    read(second, start + i)?,
                    0.0,
                    0.0,
                    0.0,
                ))
            },
            |(n, x, y, xx, yy, xy), (m, u, v, uu, vv, uv)| {
                let (dx, dy) = (u - x, v - y);
                let w = m / (n + m);
                let scale = n * w;
                (
                    n + m,
                    x + dx * w,
                    y + dy * w,
                    xx + uu + dx * dx * scale,
                    yy + vv + dy * dy * scale,
                    xy + uv + dx * dy * scale,
                )
            },
            |i, (_, _, _, xx, yy, xy)| {
                let denom = if returns { xx } else { (xx * yy).sqrt() };
                out[i + 1 - period] = T::from(if denom == 0.0 { 0.0 } else { xy / denom });
            },
        );
    })
}
