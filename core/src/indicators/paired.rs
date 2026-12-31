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
        // Merge centered moments to keep small variations at large price levels.
        for_each_rolling_block(
            data.len(),
            period,
            |i| {
                let i = start + i;
                let values = first[i].finite().zip(second[i].finite());
                let previous = if returns {
                    let j = i.checked_sub(1)?;
                    first[j].finite().zip(second[j].finite())
                } else {
                    None
                };
                pair(values, previous, returns)
            },
            merge,
            |i, values| out[i + 1 - period] = T::from(finish(values, returns)),
        );
    })
}

type Summary = (f64, f64, f64, f64, f64, f64);

fn pair(
    values: Option<(f64, f64)>,
    previous: Option<(f64, f64)>,
    returns: bool,
) -> Option<Summary> {
    let (mut x, mut y) = values?;
    if returns {
        let (a, b) = previous?;
        x = super::statistics::relative(x, a);
        y = super::statistics::relative(y, b);
    }
    Some((1., x, y, 0., 0., 0.))
}

fn merge((n, x, y, xx, yy, xy): Summary, (m, u, v, uu, vv, uv): Summary) -> Summary {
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
}

fn finish((_, _, _, xx, yy, xy): Summary, returns: bool) -> f64 {
    let denom = if returns { xx } else { (xx * yy).sqrt() };
    if denom == 0.0 {
        0.0
    } else {
        xy / denom
    }
}

#[derive(Clone, Default)]
pub(super) struct PairWindow {
    previous: Option<(f64, f64)>,
    values: super::statistics::Block<Summary>,
}

impl PairWindow {
    pub(super) fn update(
        &mut self,
        first: Option<f64>,
        second: Option<f64>,
        period: usize,
        returns: bool,
    ) -> Option<f64> {
        let current = first.finite().zip(second.finite());
        let item = pair(current, self.previous, returns);
        self.previous = current;
        self.values
            .update(period, item, merge)
            .map(|v| finish(v, returns))
    }
}
