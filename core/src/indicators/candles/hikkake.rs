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
    let mut start = 0;
    let mut direction = 0i16;
    let mut expires = 0;
    let mut level = 0.;
    let mut history = [Bar::default(); 2];
    let mut ring = [Bar::default(); 8];
    let mut inside_prev = false;
    let mut spans = [0.; 8];
    let mut ranges = 0.0_f64;
    for i in 0..len {
        let [o, h, l, c] = columns.map(|v| v[offset + i].into().unwrap_or(f64::NAN));
        let x = Bar { o, h, l, c };
        if !x.is_finite() {
            start = i + 1;
            direction = 0;
            ranges = 0.;
            continue;
        }
        let (p, a) = if MODIFIED {
            spans[i % 8] = h - l;
            let [p, a] = history;
            history = [x, p];
            (p, a)
        } else {
            ring[i % 8] = x;
            (ring[(i + 7) % 8], ring[(i + 6) % 8])
        };
        let mut inside = (p.h < a.h) & (p.l > a.l);
        if MODIFIED {
            let previous = inside_prev;
            inside_prev = inside;
            inside &= previous;
        }
        let age = i - start;
        // Search three bars before the first score so an earlier setup can be confirmed.
        if age < warmup - 3 {
            if MODIFIED && age < 5 {
                ranges += h - l;
            }
            continue;
        }
        // The next chunk searches for setups three bars before its first output.
        // Confirm its five-bar range seed matches the serial sum at that point.
        if MODIFIED && verify && i == len - 3 {
            let mut seed = 0.0_f64;
            for j in i - 7..i - 2 {
                seed += spans[j % 8];
            }
            if seed.to_bits() != ranges.to_bits() {
                return None;
            }
        }
        let mut down = (h < p.h) & (l < p.l);
        let mut up = (h > p.h) & (l > p.l);
        if MODIFIED {
            let near = 0.2 * (ranges / 5.);
            down &= a.c <= a.l + near;
            up &= a.c >= a.h - near;
            let expired = spans[(i - 7) % 8];
            ranges += (a.h - a.l) - expired;
            if crate::utils::needs_rebuild(ranges, expired) {
                ranges = recover_threshold(ranges, (i - 6..=i - 2).map(|k| spans[k % 8]).sum());
            }
        }
        let value = if inside & (down | up) {
            direction = if down { 100 } else { -100 };
            level = if down { p.h } else { p.l };
            expires = i + 3;
            direction
        } else if i <= expires && ((direction > 0 && c > level) || (direction < 0 && c < level)) {
            std::mem::take(&mut direction) * 2
        } else {
            0
        };
        if age >= warmup {
            rows[i - warmup] = O::from(value);
        }
    }
    Some(start == 0)
}
