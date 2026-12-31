use super::*;

pub(super) fn hikkake<const MODIFIED: bool, T: Copy + Into<Option<f64>>>(
    open: &[T],
    high: &[T],
    low: &[T],
    close: &[T],
) -> Vec<Option<i16>> {
    let mut out = vec![None; open.len()];
    let columns = [open, high, low, close];
    let warmup = if MODIFIED { 10 } else { 5 };
    if open.len() > warmup && columns.iter().all(|col| col.len() == open.len()) {
        hikkake_chunk::<MODIFIED, _, _>(columns, 0, &mut out[warmup..], false);
    }
    out
}

/// Return Hikkake scores and validity for a columnar output.
pub fn hikkake_scores_dense<const MODIFIED: bool>(columns: [&[f64]; 4]) -> CandleScores {
    CandleScores::new(columns[0].len(), |out| {
        write_hikkake::<MODIFIED>(columns, out)
    })
}

/// Replace every Hikkake score. Use [`candle_score`] to decode unavailable rows.
/// Returns the warm-up length for gapless input and None for gaps or length mismatches.
/// Inputs entirely within warm-up return their length without checking for gaps.
pub fn write_hikkake_dense<const MODIFIED: bool>(
    columns: [&[f64]; 4],
    out: &mut [i16],
) -> Option<usize> {
    out.fill(MISSING);
    write_hikkake::<MODIFIED>(columns, out)
}

fn write_hikkake<const MODIFIED: bool>(columns: [&[f64]; 4], out: &mut [i16]) -> Option<usize> {
    if columns.iter().any(|col| col.len() != out.len()) {
        return None;
    }
    let warmup = if MODIFIED { 10 } else { 5 };
    if out.len() <= warmup {
        return Some(out.len());
    }
    let rows = &mut out[warmup..];
    #[cfg(feature = "parallel")]
    if let Some(size) = crate::utils::parallel_chunk_size(rows.len(), warmup) {
        let len = rows.len();
        if let Some(valid) = parallel_chunks(rows, size, |start, chunk| {
            let verify = MODIFIED && start + chunk.len() < len;
            hikkake_chunk::<MODIFIED, _, _>(columns, start, chunk, verify)
        }) {
            return valid.then_some(warmup);
        }
    }
    hikkake_chunk::<MODIFIED, _, _>(columns, 0, rows, false)?.then_some(warmup)
}

fn hikkake_chunk<const MODIFIED: bool, T: Copy + Into<Option<f64>>, O: From<i16>>(
    columns: [&[T]; 4],
    offset: usize,
    rows: &mut [O],
    verify: bool,
) -> Option<bool> {
    let warmup = if MODIFIED { 10 } else { 5 };
    let len = rows.len() + warmup;
    let mut state = HikkakeState::<MODIFIED>::new();
    for i in 0..len {
        let [o, h, l, c] = columns.map(|v| v[offset + i].into());
        let value = state.commit(o, h, l, c);
        // A parallel chunk searches three bars before its first output. Its
        // initial range sum must have the same rounding as the serial one.
        if MODIFIED && verify && i == len - 4 && state.count >= 7 {
            let seed = state.range_seed();
            if seed.to_bits() != state.ranges.to_bits() {
                return None;
            }
        }
        if let Some(score) = value {
            rows[i - warmup] = O::from(score);
        }
    }
    Some(state.count == len)
}

#[derive(Clone, Default)]
pub struct HikkakeState<const MODIFIED: bool> {
    count: usize,
    direction: i16,
    expires: usize,
    level: f64,
    history: [Bar; 2],
    inside_prev: bool,
    spans: [f64; 8],
    ranges: f64,
}

impl<const MODIFIED: bool> HikkakeState<MODIFIED> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn initialize(
        &mut self,
        open: &[Option<f64>],
        high: &[Option<f64>],
        low: &[Option<f64>],
        close: &[Option<f64>],
    ) -> Vec<Option<i16>> {
        self.reset();
        if [high, low, close].iter().any(|s| s.len() != open.len()) {
            return vec![None; open.len()];
        }
        (0..open.len())
            .map(|i| self.commit(open[i], high[i], low[i], close[i]))
            .collect()
    }

    pub fn preview(
        &self,
        open: impl Into<Option<f64>>,
        high: impl Into<Option<f64>>,
        low: impl Into<Option<f64>>,
        close: impl Into<Option<f64>>,
    ) -> Option<i16> {
        self.clone().commit(open, high, low, close)
    }

    #[inline]
    pub fn commit(
        &mut self,
        open: impl Into<Option<f64>>,
        high: impl Into<Option<f64>>,
        low: impl Into<Option<f64>>,
        close: impl Into<Option<f64>>,
    ) -> Option<i16> {
        let [o, h, l, c] =
            [open.into(), high.into(), low.into(), close.into()].map(|v| v.unwrap_or(f64::NAN));
        let x = Bar { o, h, l, c };
        if !x.is_finite() {
            self.reset();
            return None;
        }
        let warmup = if MODIFIED { 10 } else { 5 };
        let i = self.count;
        self.count += 1;
        let [p, a] = self.history;
        self.history = [x, p];
        let mut inside = (p.h < a.h) & (p.l > a.l);
        if MODIFIED {
            self.spans[i % 8] = h - l;
            inside &= std::mem::replace(&mut self.inside_prev, inside);
        }
        // Search three bars before the first score so an earlier setup can be confirmed.
        if i < warmup - 3 {
            if MODIFIED && i < 5 {
                self.ranges += h - l;
            }
            return None;
        }
        let mut down = (h < p.h) & (l < p.l);
        let mut up = (h > p.h) & (l > p.l);
        if MODIFIED {
            let near = 0.2 * (self.ranges / 5.);
            down &= a.c <= a.l + near;
            up &= a.c >= a.h - near;
            let expired = self.spans[(i - 7) % 8];
            self.ranges += (a.h - a.l) - expired;
            if crate::utils::needs_rebuild(self.ranges, expired) {
                self.ranges = recover_threshold(self.ranges, self.range_seed());
            }
        }
        let value = if inside & (down | up) {
            self.direction = if down { 100 } else { -100 };
            self.level = if down { p.h } else { p.l };
            self.expires = i + 3;
            self.direction
        } else if i <= self.expires
            && ((self.direction > 0 && c > self.level) || (self.direction < 0 && c < self.level))
        {
            std::mem::take(&mut self.direction) * 2
        } else {
            0
        };
        (i >= warmup).then_some(value)
    }

    fn range_seed(&self) -> f64 {
        (self.count - 7..self.count - 2)
            .map(|k| self.spans[k % 8])
            .sum()
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}
