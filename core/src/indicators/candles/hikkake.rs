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

/// Write Hikkake scores into a prefilled buffer, preserving unavailable slots.
/// Returns the warm-up length for gapless input and None for gaps or length mismatches.
/// Inputs entirely within warm-up return their length without checking for gaps.
pub fn write_hikkake_dense<const MODIFIED: bool>(
    columns: [&[f64]; 4],
    out: &mut [i16],
) -> Option<usize> {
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
    let mut history = [Bar::default(); 8];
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
        history[i % 8] = x;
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
                let b = history[j % 8];
                seed += b.h - b.l;
            }
            if seed.to_bits() != ranges.to_bits() {
                return None;
            }
        }
        let p = history[(i - 1) % 8];
        let a = history[(i - 2) % 8];
        let mut inside = (p.h < a.h) & (p.l > a.l);
        let mut down = (h < p.h) & (l < p.l);
        let mut up = (h > p.h) & (l > p.l);
        if MODIFIED {
            let b = history[(i - 3) % 8];
            inside &= (a.h < b.h) & (a.l > b.l);
            let near = 0.2 * (ranges / 5.);
            down &= a.c <= a.l + near;
            up &= a.c >= a.h - near;
            let old = history[(i - 7) % 8];
            ranges += (a.h - a.l) - (old.h - old.l);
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
