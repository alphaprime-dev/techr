#[cfg(feature = "parallel")]
use rayon::prelude::*;
use std::collections::VecDeque;

pub(crate) fn map_bars(len: usize, calc: impl Fn(usize) -> Option<f64> + Sync) -> Vec<Option<f64>> {
    #[cfg(feature = "parallel")]
    if len >= 32_768 && rayon::current_thread_index().is_none() && rayon::current_num_threads() > 1
    {
        const BLOCK: usize = 2048;
        let mut out = vec![None; len];
        out.par_chunks_mut(BLOCK)
            .enumerate()
            .for_each(|(block, rows)| {
                let start = block * BLOCK;
                for (i, row) in rows.iter_mut().enumerate() {
                    *row = calc(start + i);
                }
            });
        return out;
    }
    (0..len).map(calc).collect()
}

#[cfg(feature = "parallel")]
pub(crate) fn parallel_chunk_size(len: usize, alignment: usize) -> Option<usize> {
    // Keep small jobs and nested calls local, and bound duplicated warm-up work.
    if len < 32_768
        || alignment > len / 8
        || rayon::current_thread_index().is_some()
        || rayon::current_num_threads() == 1
    {
        return None;
    }
    Some(len.div_ceil(32).max(2048).next_multiple_of(alignment))
}

#[cfg(not(feature = "parallel"))]
pub(crate) fn parallel_chunk_size(_: usize, _: usize) -> Option<usize> {
    None
}

// Accept independently seeded chunks only when each running sum matches the
// next seed bit for bit. Callers replay in input order on a mismatch.
pub(crate) fn verified_chunks(
    len: usize,
    period: usize,
    warmup: usize,
    seed: impl Fn(usize) -> f64 + Sync,
    compute: impl Fn(usize, &mut [f64]) -> Option<f64> + Sync,
) -> Option<Vec<f64>> {
    let rows = len.checked_sub(warmup)?;
    let chunk = parallel_chunk_size(rows, period)?;
    let checked = |start, out: &mut [f64]| {
        let carry = compute(start, out)?;
        let end = start + out.len();
        (end == rows || carry.to_bits() == seed(end).to_bits()).then_some(())
    };
    // Sample across the input before scheduling work. A flat prefix can
    // hide rounding drift, so every actual chunk boundary is still checked.
    let mut probe = [0.; 32];
    let last = rows.checked_sub(probe.len() + 1)?;
    for start in [0, last / 3, last * 2 / 3, last] {
        checked(start, &mut probe)?;
    }
    let mut out = vec![0.; len];
    #[cfg(feature = "parallel")]
    let chunks = out[warmup..].par_chunks_mut(chunk);
    #[cfg(not(feature = "parallel"))]
    let chunks = out[warmup..].chunks_mut(chunk);
    chunks
        .enumerate()
        .try_for_each(|(i, dst)| checked(i * chunk, dst))?;
    Some(out)
}

// Repeated drops can amplify even small errors. When the outgoing term
// outweighs the remainder, recover from the window before the next drop.
#[inline]
pub(crate) fn needs_rebuild(rest: f64, old: f64) -> bool {
    (rest.abs() < old.abs()) | !rest.is_finite()
}

#[inline]
pub(crate) fn remaining_sum<I: Iterator<Item = f64>>(
    sum: f64,
    old: f64,
    empty: bool,
    remaining: impl FnOnce() -> I,
) -> f64 {
    if empty {
        return 0.;
    }
    drop_term(sum, old, remaining)
}

#[inline]
pub(crate) fn drop_term<I: Iterator<Item = f64>>(
    sum: f64,
    old: f64,
    remaining: impl FnOnce() -> I,
) -> f64 {
    let rest = sum - old;
    if needs_rebuild(rest, old) {
        recover(rest, old, remaining)
    } else {
        rest
    }
}

#[inline]
fn recover<I: Iterator<Item = f64>>(rest: f64, old: f64, remaining: impl FnOnce() -> I) -> f64 {
    if !rest.is_finite() {
        return remaining().sum();
    }
    let threshold = old.abs();

    let mut rebuilt = 0.;
    let mut magnitude = 0.;
    for value in remaining() {
        // Opposing signed values can cancel on every bar (e.g. Qstick).
        // Stop as soon as the outgoing value no longer dominates.
        magnitude += value.abs();
        if magnitude >= threshold {
            return rest;
        }
        rebuilt += value;
    }
    rebuilt
}

pub(crate) fn remaining_movement<T: Copy + Into<Option<f64>>>(
    total: f64,
    first: f64,
    prices: &[T],
    flat: bool,
) -> f64 {
    remaining_sum(
        total,
        (prices[0].into().unwrap() - first).abs(),
        flat,
        || {
            prices
                .windows(2)
                .map(|p| (p[1].into().unwrap() - p[0].into().unwrap()).abs())
        },
    )
}

pub(crate) fn parallel_rolling_sum(
    len: usize,
    period: usize,
    warmup: usize,
    value: impl Fn(usize) -> f64 + Sync,
    project: impl Fn(usize, f64) -> Option<f64> + Sync,
) -> Option<Vec<f64>> {
    let seed = |start: usize| (start..start + period - 1).fold(0., |sum, i| sum + value(i));
    verified_chunks(len, period, warmup, seed, |start, out| {
        let mut sum = seed(start);
        let mut zeros = (start..start + period - 1)
            .rev()
            .take_while(|&i| value(i) == 0.)
            .count();
        for (j, slot) in out.iter_mut().enumerate() {
            let i = start + j;
            let next = value(i + period - 1);
            sum += next;
            zeros = if next == 0. { zeros + 1 } else { 0 };
            if !sum.is_finite() {
                return None;
            }
            *slot = project(i + warmup, sum)?;
            sum = remaining_sum(sum, value(i), zeros >= period - 1, || {
                (i + 1..i + period).map(&value)
            });
        }
        Some(sum)
    })
}

pub fn round_scalar(value: f64, decimal_places: u32) -> f64 {
    let factor = 10.0f64.powi(decimal_places as i32);
    (value * factor).round() / factor
}

pub fn round_vec(vec: Vec<Option<f64>>, decimal_places: u32) -> Vec<Option<f64>> {
    vec.iter()
        .map(|&x| {
            x.map(|y| {
                let factor = 10.0f64.powi(decimal_places as i32);
                (y * factor).round() / factor
            })
        })
        .collect()
}

/// Computes rolling max/min values over paired aligned nullable slices.
///
/// A window only emits values when both input slices contain a full valid window.
pub fn rolling_max_min(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let len = highs.len();
    let mut rolling_max = vec![None; len];
    let mut rolling_min = vec![None; len];

    if len != lows.len() || len < period || period == 0 {
        return (rolling_max, rolling_min);
    }

    let mut max_deque = VecDeque::with_capacity(period);
    let mut min_deque = VecDeque::with_capacity(period);
    let mut valid_highs = 0usize;
    let mut valid_lows = 0usize;

    for i in 0..len {
        if highs[i].is_some() {
            push_max_index(&mut max_deque, highs, i);
            valid_highs += 1;
        }
        if lows[i].is_some() {
            push_min_index(&mut min_deque, lows, i);
            valid_lows += 1;
        }

        if i + 1 < period {
            continue;
        }

        if i >= period {
            if highs[i - period].is_some() {
                valid_highs -= 1;
            }
            if lows[i - period].is_some() {
                valid_lows -= 1;
            }
        }

        let earliest_idx = i + 1 - period;
        evict_expired(&mut max_deque, earliest_idx);
        evict_expired(&mut min_deque, earliest_idx);

        if valid_highs == period && valid_lows == period {
            rolling_max[i] = max_deque.front().and_then(|&idx| highs[idx]);
            rolling_min[i] = min_deque.front().and_then(|&idx| lows[idx]);
        }
    }

    (rolling_max, rolling_min)
}

/// Computes rolling argmax/argmin source indices over paired aligned nullable slices.
///
/// Returned indices refer to the original input slices. A window only emits indices
/// when both inputs are fully valid across the full window.
pub fn rolling_argmax_argmin(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    period: usize,
) -> (Vec<Option<usize>>, Vec<Option<usize>>) {
    let len = highs.len();
    let mut max_indices = vec![None; len];
    let mut min_indices = vec![None; len];

    if len != lows.len() || len < period || period == 0 {
        return (max_indices, min_indices);
    }

    let mut max_deque = VecDeque::with_capacity(period);
    let mut min_deque = VecDeque::with_capacity(period);
    let mut valid_highs = 0usize;
    let mut valid_lows = 0usize;

    for i in 0..len {
        if highs[i].is_some() {
            push_max_index(&mut max_deque, highs, i);
            valid_highs += 1;
        }
        if lows[i].is_some() {
            push_min_index(&mut min_deque, lows, i);
            valid_lows += 1;
        }

        if i + 1 < period {
            continue;
        }

        if i >= period {
            if highs[i - period].is_some() {
                valid_highs -= 1;
            }
            if lows[i - period].is_some() {
                valid_lows -= 1;
            }
        }

        let earliest_idx = i + 1 - period;
        evict_expired(&mut max_deque, earliest_idx);
        evict_expired(&mut min_deque, earliest_idx);

        if valid_highs == period && valid_lows == period {
            max_indices[i] = max_deque.front().copied();
            min_indices[i] = min_deque.front().copied();
        }
    }

    (max_indices, min_indices)
}

/// Computes the midpoint of the rolling high/low channel for each full window.
pub fn rolling_midpoint(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let (rolling_max, rolling_min) = rolling_max_min(highs, lows, period);
    rolling_max
        .into_iter()
        .zip(rolling_min)
        .map(|(max_high, min_low)| match (max_high, min_low) {
            (Some(max_high), Some(min_low)) => Some((max_high + min_low) / 2.0),
            _ => None,
        })
        .collect()
}

pub(crate) fn can_sum_integer_prices_exactly(data: &[Option<f64>], max_terms: f64) -> bool {
    let max_price = (1_u64 << 52) as f64 / max_terms;
    data.iter()
        .flatten()
        .all(|&price| !price.is_sign_negative() && price <= max_price && price.fract() == 0.0)
}

// Split on block boundaries so centered sums use the same operation order
// regardless of input length or thread count.
// Each callback gets the starting input offset, overlapping prices and
// one output slot per complete window (excluding the warm-up).
pub(crate) fn map_window_chunks<T: Sync, O: Default + Clone + Send>(
    data: &[T],
    period: usize,
    compute: impl Fn(usize, &[T], &mut [O]) + Sync,
) -> Vec<O> {
    let mut out = vec![O::default(); data.len()];
    fill_window_chunks(data, period, &mut out, compute);
    out
}

pub(crate) fn fill_window_chunks<T: Sync, O: Send>(
    data: &[T],
    period: usize,
    out: &mut [O],
    compute: impl Fn(usize, &[T], &mut [O]) + Sync,
) {
    debug_assert_eq!(data.len(), out.len());
    if period == 0 || period > data.len() {
        return;
    }
    let results = &mut out[period - 1..];
    #[cfg(feature = "parallel")]
    if let Some(chunk) = parallel_chunk_size(results.len(), period) {
        results
            .par_chunks_mut(chunk)
            .enumerate()
            .for_each(|(i, rows)| {
                let start = i * chunk;
                compute(start, &data[start..start + rows.len() + period - 1], rows);
            });
        return;
    }
    compute(0, data, results);
}

// A dense window has only leading nulls, which the caller masks separately.
pub(crate) trait WindowValue:
    Copy + Sync + Send + Default + From<f64> + Into<Option<f64>>
{
    fn finite(self) -> Option<f64>;
}
impl WindowValue for f64 {
    // Dense callers validate each input slice before computing its windows.
    #[inline]
    fn finite(self) -> Option<f64> {
        Some(self)
    }
}
impl WindowValue for Option<f64> {
    #[inline]
    fn finite(self) -> Option<f64> {
        self.filter(|x| x.is_finite())
    }
}

pub(crate) fn finite_window(columns: &[&[f64]], period: usize) -> bool {
    period > 0
        && period <= columns[0].len()
        && columns
            .iter()
            .all(|x| x.len() == columns[0].len() && x.iter().fold(true, |ok, v| ok & v.is_finite()))
}

// A window spans a suffix of one block and a prefix of the next.
// Combining these avoids subtracting expired values from floating-point sums.
pub(crate) fn for_each_rolling_block<T: Copy>(
    len: usize,
    period: usize,
    value: impl Fn(usize) -> Option<T>,
    combine: impl Fn(T, T) -> T,
    mut write: impl FnMut(usize, T),
) {
    if period == 0 || period > len {
        return;
    }
    let mut suffixes = vec![None; period];
    for start in (0..=len - period).step_by(period) {
        let end = start + period - 1;
        let mut suffix = value(end);
        suffixes[period - 1] = suffix;
        for j in (0..period - 1).rev() {
            suffix = value(start + j).zip(suffix).map(|(a, b)| combine(a, b));
            suffixes[j] = suffix;
        }
        if let Some(value) = suffix {
            write(end, value);
        }
        let count = period.min(len - end);
        let mut prefix = None;
        for (j, &suffix) in suffixes[..count].iter().enumerate().skip(1) {
            // Every remaining window includes this row.
            let Some(next) = value(end + j) else {
                break;
            };
            let current = prefix.map_or(next, |prev| combine(prev, next));
            if let Some(left) = suffix {
                write(end + j, combine(left, current));
            }
            prefix = Some(current);
        }
    }
}

pub(crate) fn for_each_valid_window(
    data: &[Option<f64>],
    period: usize,
    mut visit: impl FnMut(usize, &[f64]),
) {
    for_each_valid_run(data, period, |offset, values| {
        for (i, window) in values.windows(period).enumerate() {
            visit(offset + i + period - 1, window);
        }
    });
}

pub(crate) fn for_each_valid_window_sum(
    data: &[Option<f64>],
    period: usize,
    term: impl Fn(usize, f64) -> f64,
    mut visit: impl FnMut(usize, f64, f64),
) {
    const LANES: usize = WINDOW_BATCH_SIZE;
    for_each_valid_run(data, period, |offset, values| {
        let window_count = values.len() - period + 1;
        let batched = window_count / LANES * LANES;
        // Accumulate independent windows together without reordering any window's additions.
        for start in (0..batched).step_by(LANES) {
            let end = start + period - 1;
            let mut sums = [0.0; LANES];
            for (i, row) in values[start..end + LANES].windows(LANES).enumerate() {
                for (sum, &value) in sums.iter_mut().zip(row.first_chunk::<LANES>().unwrap()) {
                    *sum += term(i, value);
                }
            }
            for (lane, sum) in sums.into_iter().enumerate() {
                let i = end + lane;
                visit(offset + i, values[i], sum);
            }
        }
        for (start, window) in values[batched..].windows(period).enumerate() {
            let sum = window
                .iter()
                .enumerate()
                .fold(0.0, |sum, (i, &value)| sum + term(i, value));
            visit(
                offset + batched + start + period - 1,
                window[period - 1],
                sum,
            );
        }
    });
}

pub(crate) const WINDOW_BATCH_SIZE: usize = 16;

pub(crate) fn for_each_valid_window_batch(
    data: &[Option<f64>],
    period: usize,
    mut visit: impl FnMut(usize, &[f64]),
) {
    for_each_valid_run(data, period, |offset, values| {
        let window_count = values.len() - period + 1;
        let batched = window_count / WINDOW_BATCH_SIZE * WINDOW_BATCH_SIZE;
        for start in (0..batched).step_by(WINDOW_BATCH_SIZE) {
            let end = start + period - 1;
            visit(offset + end, &values[start..end + WINDOW_BATCH_SIZE]);
        }
        for (start, window) in values[batched..].windows(period).enumerate() {
            visit(offset + batched + start + period - 1, window);
        }
    });
}

pub(crate) fn sum_window_batch(
    values: &[f64],
    initial: f64,
    term: impl Fn(usize, f64) -> f64,
) -> [f64; WINDOW_BATCH_SIZE] {
    let mut totals = [initial; WINDOW_BATCH_SIZE];
    for row in values.windows(WINDOW_BATCH_SIZE) {
        for (lane, (total, &value)) in totals
            .iter_mut()
            .zip(row.first_chunk::<WINDOW_BATCH_SIZE>().unwrap())
            .enumerate()
        {
            *total += term(lane, value);
        }
    }
    totals
}

pub(crate) fn for_each_finite_run(
    data: &[Option<f64>],
    period: usize,
    visit: impl FnMut(usize, &[f64]),
) {
    for_each_run(data, period, |v| !v.is_some_and(f64::is_finite), visit);
}

fn for_each_valid_run(data: &[Option<f64>], period: usize, visit: impl FnMut(usize, &[f64])) {
    for_each_run(data, period, Option::is_none, visit);
}

fn for_each_run(
    data: &[Option<f64>],
    period: usize,
    gap: impl Fn(&Option<f64>) -> bool,
    mut visit: impl FnMut(usize, &[f64]),
) {
    if period == 0 || period > data.len() {
        return;
    }

    let mut offset = 0;
    let mut values = Vec::new();
    for run in data.split(gap) {
        if run.len() >= period {
            values.clear();
            values.extend(run.iter().map(|value| value.unwrap()));
            visit(offset, &values);
        }
        offset += run.len() + 1;
    }
}

/// Computes a rolling mean that only emits a value when the full window contains valid values.
pub fn rolling_mean_strict(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut means = vec![None; data.len()];
    for_each_rolling_mean_strict(data, period, |i, mean| means[i] = Some(mean));
    means
}

pub(crate) fn for_each_rolling_mean_strict(
    data: &[Option<f64>],
    period: usize,
    mut visit: impl FnMut(usize, f64),
) {
    for_each_strict_sum(data, period, |i, _, mean| visit(i, mean));
}

pub fn rolling_sum_strict(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut sums = vec![None; data.len()];
    for_each_strict_sum(data, period, |i, sum, _| sums[i] = Some(sum));
    sums
}

fn for_each_strict_sum(
    data: &[Option<f64>],
    period: usize,
    mut visit: impl FnMut(usize, f64, f64),
) {
    let len = data.len();
    if len < period || period == 0 {
        return;
    }

    let mut sum = RollingSum::new(period);
    let mut valid_count = 0usize;

    for i in 0..len {
        if let Some(value) = data[i] {
            sum.add(value);
            valid_count += 1;
        }

        if i >= period {
            if let Some(value) = data[i - period] {
                sum.remove(value, || data[i + 1 - period..=i].iter().flatten().copied());
                valid_count -= 1;
            }
        }

        if valid_count == period {
            let mean = sum.mean(period);
            visit(i, sum.total(), mean);
        }
    }
}

// Leave room for sums and products in filters without another pass over normal inputs.
pub(crate) const LARGE_PRICE: f64 = 1e150;

#[derive(Clone, Copy)]
pub(crate) struct RollingSum {
    last: f64,
    same_count: usize,
    factor: f64,
    total: f64,
    magnitude: WindowMagnitude,
}

impl RollingSum {
    pub(crate) fn new(period: usize) -> Self {
        Self {
            total: 0.,
            factor: 1.,
            last: 0.,
            same_count: 0,
            magnitude: WindowMagnitude::new(period),
        }
    }

    pub(crate) fn total(&self) -> f64 {
        self.total / self.factor
    }

    pub(crate) fn mean(&mut self, period: usize) -> f64 {
        if self.same_count >= period {
            self.total = self.last * self.factor * period as f64;
            self.last
        } else {
            (self.total / period as f64) / self.factor
        }
    }

    pub(crate) fn add(&mut self, value: f64) {
        self.same_count = if self.last == value {
            self.same_count + 1
        } else {
            1
        };
        self.last = value;
        if self.factor == 1. && value.abs() > LARGE_PRICE {
            self.factor = self.magnitude.scale;
            self.total *= self.factor;
        }
        self.total += value * self.factor;
        self.magnitude.add(value);
    }

    pub(crate) fn remove<I: Iterator<Item = f64>>(
        &mut self,
        value: f64,
        remaining: impl FnOnce() -> I,
    ) {
        self.total -= value * self.factor;
        if self.magnitude.slide_and_check(value, 0.) {
            self.same_count = 0;
            self.factor = 1.;
            self.total = 0.;
            self.magnitude.clear();
            for v in remaining() {
                self.add(v);
            }
        }
    }
}

// Signed sums can cancel on every slide. Track the absolute mass instead,
// including gradual declines where no single outgoing term dominates.
#[derive(Clone, Copy)]
pub(crate) struct WindowMagnitude {
    scale: f64,
    total: f64,
    peak: f64,
    nonfinite: usize,
}

impl WindowMagnitude {
    pub(crate) fn new(period: usize) -> Self {
        Self {
            scale: 0.5 / period.next_power_of_two() as f64,
            total: 0.,
            peak: 0.,
            nonfinite: 0,
        }
    }

    pub(crate) fn add(&mut self, value: f64) {
        if !value.is_finite() {
            self.nonfinite += 1;
            return;
        }
        self.total += value.abs() * self.scale;
        self.peak = self.peak.max(self.total);
    }

    pub(crate) fn weighted_factor(&self, mut values: impl Iterator<Item = f64>) -> f64 {
        if values.any(|v| v.abs() > LARGE_PRICE) {
            self.scale.powi(2)
        } else {
            1.
        }
    }

    fn clear(&mut self) {
        self.total = 0.;
        self.peak = 0.;
        self.nonfinite = 0;
    }

    pub(crate) fn slide_and_check(&mut self, leaving: f64, entering: f64) -> bool {
        // Replaying the same nonfinite term cannot recover the window.
        if self.nonfinite != 0 || !entering.is_finite() {
            self.nonfinite += usize::from(!entering.is_finite());
            self.nonfinite -= usize::from(!leaving.is_finite());
            return self.nonfinite == 0;
        }
        self.total += (entering.abs() - leaving.abs()) * self.scale;
        self.peak = self.peak.max(self.total);
        self.total < self.peak * 0.5
    }
}

/// Computes a rolling weighted mean that only emits a value when the full window is valid.
pub fn rolling_weighted_mean_strict(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let len = data.len();
    let mut result = vec![None; len];

    if len < period || period == 0 {
        return result;
    }

    let weight_sum = (period * (period + 1)) as f64 / 2.0;
    let mut sum = 0.0;
    let mut weighted_sum = 0.0;
    let mut magnitude = WindowMagnitude::new(period);
    let mut factor = magnitude.weighted_factor(data[..period].iter().flatten().copied());
    let mut valid_count = 0usize;
    let mut same_count = 0usize;

    for i in 0..period {
        if let Some(value) = data[i] {
            magnitude.add(value);
            let value = value * factor;
            sum += value;
            weighted_sum += value * (i + 1) as f64;
            valid_count += 1;
            same_count = if i > 0 && data[i - 1] == data[i] {
                same_count + 1
            } else {
                1
            };
        } else {
            same_count = 0;
        }
    }

    if valid_count == period {
        result[period - 1] = if same_count >= period {
            data[period - 1]
        } else {
            Some((weighted_sum / weight_sum) / factor)
        };
    }

    for end in period..len {
        let entering = data[end].unwrap_or(0.0);
        let leaving = data[end - period].unwrap_or(0.0);

        if magnitude.slide_and_check(leaving, entering)
            || (factor == 1. && entering.abs() > LARGE_PRICE && entering.is_finite())
        {
            let window = &data[end + 1 - period..=end];
            factor = magnitude.weighted_factor(window.iter().flatten().copied());
            magnitude.clear();
            sum = 0.;
            weighted_sum = 0.;
            for (j, v) in window.iter().enumerate() {
                let value = v.unwrap_or(0.);
                magnitude.add(value);
                let value = value * factor;
                sum += value;
                weighted_sum += value * (j + 1) as f64;
            }
        } else {
            weighted_sum = weighted_sum - sum + entering * factor * period as f64;
            sum += entering * factor - leaving * factor;
        }

        if data[end].is_some() {
            valid_count += 1;
            same_count = if data[end] == data[end - 1] {
                same_count + 1
            } else {
                1
            };
        } else {
            same_count = 0;
        }
        if data[end - period].is_some() {
            valid_count -= 1;
        }

        if valid_count == period {
            if same_count >= period {
                sum = entering * factor * period as f64;
                weighted_sum = entering * factor * weight_sum;
                result[end] = Some(entering);
            } else {
                result[end] = Some((weighted_sum / weight_sum) / factor);
            }
        }
    }

    result
}

// Aroon and price channels both require a complete pair, even for one side.
pub(crate) fn for_each_extreme<const MAX: bool>(
    data: &[Option<f64>],
    paired: &[Option<f64>],
    period: usize,
    mut write: impl FnMut(usize, usize),
) {
    if period == 0 || period > data.len() {
        return;
    }
    let mut deque = VecDeque::with_capacity(period);
    let mut run = 0;
    for (i, (value, other)) in data.iter().zip(paired).enumerate() {
        if value.is_none() || other.is_none() {
            deque.clear();
            run = 0;
            continue;
        }
        run += 1;
        if run > period {
            evict_expired(&mut deque, i + 1 - period);
        }
        if MAX {
            push_max_index(&mut deque, data, i);
        } else {
            push_min_index(&mut deque, data, i);
        }
        if run >= period {
            write(i, deque[0]);
        }
    }
}

fn push_max_index(deque: &mut VecDeque<usize>, data: &[Option<f64>], idx: usize) {
    let current = data[idx].expect("push_max_index requires a present value");
    while let Some(&back) = deque.back() {
        if data[back].expect("deque indices always refer to present values") <= current {
            deque.pop_back();
        } else {
            break;
        }
    }
    deque.push_back(idx);
}

fn push_min_index(deque: &mut VecDeque<usize>, data: &[Option<f64>], idx: usize) {
    let current = data[idx].expect("push_min_index requires a present value");
    while let Some(&back) = deque.back() {
        if data[back].expect("deque indices always refer to present values") >= current {
            deque.pop_back();
        } else {
            break;
        }
    }
    deque.push_back(idx);
}

fn evict_expired(deque: &mut VecDeque<usize>, earliest_idx: usize) {
    while let Some(&front) = deque.front() {
        if front < earliest_idx {
            deque.pop_front();
        } else {
            break;
        }
    }
}

pub fn forward_shift<T>(values: Vec<Option<T>>, period: usize) -> Vec<Option<T>> {
    let Some(offset) = period.checked_sub(1) else {
        return values.into_iter().map(|_| None).collect();
    };

    std::iter::repeat_with(|| None)
        .take(offset)
        .chain(values)
        .collect()
}

pub fn calc_clv(high: f64, low: f64, close: f64) -> f64 {
    if high == low {
        0.0
    } else {
        (2.0 * close - low - high) / (high - low)
    }
}

pub fn calc_true_ranges_aligned(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    let len = highs.len();
    if len == 0 || len != lows.len() || len != closes.len() {
        return Vec::new();
    }

    let mut result = vec![None; len];

    for i in 1..len {
        let (Some(_prev_high), Some(_prev_low), Some(high), Some(low), Some(prev_close)) =
            (highs[i - 1], lows[i - 1], highs[i], lows[i], closes[i - 1])
        else {
            continue;
        };

        result[i] = Some(calc_tr(high, low, prev_close));
    }

    result
}

fn calc_tr(high: f64, low: f64, prev_close: f64) -> f64 {
    let th = high.max(prev_close);
    let tl = low.min(prev_close);
    th - tl
}

pub fn wilders_smoothing_aligned(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let len = data.len();
    let mut result = vec![None; len];

    if period == 0 || len < period {
        return result;
    }

    let mut seed_count = 0usize;
    let mut seed_sum = 0.0;
    let mut smoothed = None;

    for (idx, item) in data.iter().enumerate() {
        let Some(value) = *item else {
            if smoothed.is_none() {
                seed_count = 0;
                seed_sum = 0.0;
            }
            continue;
        };

        if let Some(current) = smoothed {
            let next = current - (current / period as f64) + value;
            smoothed = Some(next);
            result[idx] = Some(next);
            continue;
        }

        if seed_count < period - 1 {
            seed_sum += value;
            seed_count += 1;
            continue;
        }

        if seed_count == period - 1 {
            let initial = seed_sum - (seed_sum / period as f64) + value;
            smoothed = Some(initial);
            result[idx] = Some(initial);
            seed_count += 1;
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_windows_recover_when_the_last_nan_expires() {
        let x = [f64::NAN, f64::NAN, 1., 2., 3.].map(Some);
        assert_eq!(rolling_sum_strict(&x, 3)[4], Some(6.));
        assert_eq!(rolling_weighted_mean_strict(&x, 3)[4], Some(14. / 6.));
    }

    #[test]
    fn large_finite_prices_keep_representable_averages() {
        let x = [1e308, 1e308, 0., 1e308].map(Some);
        assert_eq!(rolling_mean_strict(&x, 2)[2], Some(5e307));
        assert_eq!(
            rolling_weighted_mean_strict(&x, 2)[3],
            Some(1e308 / 3. * 2.)
        );
    }

    #[test]
    fn strict_windows_recover_after_gradually_declining_prices() {
        let mut x: Vec<_> = (0..100).map(|i| Some(1e20 * 0.6_f64.powi(i))).collect();
        x.extend((1..=30).map(|i| Some(i as f64)));
        for (values, expected) in [
            (rolling_sum_strict(&x, 30), 465.),
            (rolling_mean_strict(&x, 30), 15.5),
            (rolling_weighted_mean_strict(&x, 30), 9455. / 465.),
        ] {
            assert!((values[129].unwrap() - expected).abs() < 1e-10);
        }
    }

    #[test]
    fn recovers_after_dominant_value_expires() {
        let x = [
            Some(1e20),
            Some(1.),
            Some(2.),
            Some(3.),
            None,
            Some(1.),
            Some(2.),
            Some(3.),
        ];
        for (values, expected) in [
            (rolling_mean_strict(&x, 3), 2.),
            (rolling_sum_strict(&x, 3), 6.),
            (rolling_weighted_mean_strict(&x, 3), 14. / 6.),
        ] {
            assert_eq!(values[3], Some(expected));
            assert_eq!(values[7], Some(expected));
        }
    }

    #[test]
    fn test_round() {
        let test_cases = vec![
            (1.23456, 2, 1.23),
            (7.891011, 2, 7.89),
            (12.345678, 2, 12.35),
            (3.45159, 3, 3.452),
            (100.0, 1, 100.0),
            (0.001, 1, 0.0),
        ];

        for (input, decimal_places, expected) in test_cases {
            let result = round_scalar(input, decimal_places);
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn test_round_vec() {
        let test_cases = vec![
            (
                vec![Some(1.23456), Some(7.891011), None, Some(12.345678)], // input
                2,                                                          // decimal_places
                vec![Some(1.23), Some(7.89), None, Some(12.35)],            // expected
            ),
            (
                vec![Some(3.45159), Some(2.63828), Some(1.43421)],
                3,
                vec![Some(3.452), Some(2.638), Some(1.434)],
            ),
            (
                vec![Some(100.0), Some(0.001), Some(10.0)],
                1,
                vec![Some(100.0), Some(0.0), Some(10.0)],
            ),
        ];

        for (input, decimal_places, expected) in test_cases {
            let result = round_vec(input, decimal_places);
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn test_calc_mean() {
        let data = [1.0, 2.0, 3.0, 4.0, 5.0];
        let result = data.iter().sum::<f64>() / data.len() as f64;
        assert_eq!(result, 3.0);
    }

    #[test]
    fn test_find_max() {
        let result = [1.0, 2.0, 3.0, 4.0, 5.0]
            .into_iter()
            .fold(f64::NEG_INFINITY, f64::max);
        assert_eq!(result, 5.0);
    }

    #[test]
    fn test_find_min() {
        let result = [1.0, 2.0, 3.0, 4.0, 5.0]
            .into_iter()
            .fold(f64::INFINITY, f64::min);
        assert_eq!(result, 1.0);
    }

    #[test]
    fn test_rolling_midpoint() {
        let highs = vec![Some(10.0), Some(12.0), Some(14.0), Some(16.0), Some(18.0)];
        let lows = vec![Some(4.0), Some(6.0), Some(8.0), Some(10.0), Some(12.0)];

        let result = rolling_midpoint(&highs, &lows, 3);

        assert_eq!(result, vec![None, None, Some(9.0), Some(11.0), Some(13.0)]);
    }

    #[test]
    fn test_rolling_max_min() {
        let highs = vec![Some(1.0), Some(3.0), Some(2.0), Some(5.0), Some(4.0)];
        let lows = vec![Some(5.0), Some(2.0), Some(3.0), Some(1.0), Some(4.0)];

        let (rolling_max, rolling_min) = rolling_max_min(&highs, &lows, 3);

        assert_eq!(
            rolling_max,
            vec![None, None, Some(3.0), Some(5.0), Some(5.0)]
        );
        assert_eq!(
            rolling_min,
            vec![None, None, Some(2.0), Some(1.0), Some(1.0)]
        );
    }

    #[test]
    fn test_rolling_argmax_argmin_prefers_latest_duplicate() {
        let highs = vec![Some(1.0), Some(5.0), Some(5.0), Some(2.0)];
        let lows = vec![Some(4.0), Some(1.0), Some(1.0), Some(3.0)];

        let (max_indices, min_indices) = rolling_argmax_argmin(&highs, &lows, 3);

        assert_eq!(max_indices, vec![None, None, Some(2), Some(2)]);
        assert_eq!(min_indices, vec![None, None, Some(2), Some(2)]);
    }

    #[test]
    fn test_rolling_max_min_invalidates_windows_with_gaps() {
        let highs = vec![Some(1.0), None, Some(3.0), Some(4.0)];
        let lows = vec![Some(5.0), None, Some(2.0), Some(1.0)];

        let (rolling_max, rolling_min) = rolling_max_min(&highs, &lows, 2);

        assert_eq!(rolling_max, vec![None, None, None, Some(4.0)]);
        assert_eq!(rolling_min, vec![None, None, None, Some(1.0)]);
    }

    #[test]
    fn test_rolling_argmax_argmin_invalidates_windows_with_gaps() {
        let highs = vec![Some(1.0), None, Some(5.0), Some(4.0)];
        let lows = vec![Some(4.0), None, Some(1.0), Some(2.0)];

        let (max_indices, min_indices) = rolling_argmax_argmin(&highs, &lows, 2);

        assert_eq!(max_indices, vec![None, None, None, Some(2)]);
        assert_eq!(min_indices, vec![None, None, None, Some(2)]);
    }

    #[test]
    fn test_rolling_max_min_all_none_window_returns_none() {
        let highs = vec![None, None, None];
        let lows = vec![None, None, None];

        let (rolling_max, rolling_min) = rolling_max_min(&highs, &lows, 2);
        let (max_indices, min_indices) = rolling_argmax_argmin(&highs, &lows, 2);

        assert_eq!(rolling_max, vec![None, None, None]);
        assert_eq!(rolling_min, vec![None, None, None]);
        assert_eq!(max_indices, vec![None, None, None]);
        assert_eq!(min_indices, vec![None, None, None]);
    }

    #[test]
    fn test_rolling_mean_strict() {
        let data = vec![Some(1.0), Some(3.0), None, Some(5.0), Some(7.0)];

        let means = rolling_mean_strict(&data, 2);

        assert_eq!(means, vec![None, Some(2.0), None, None, Some(6.0)]);
    }

    #[test]
    fn test_rolling_sum_strict() {
        let data = vec![Some(1.0), Some(3.0), None, Some(5.0), Some(7.0)];

        let sums = rolling_sum_strict(&data, 2);

        assert_eq!(sums, vec![None, Some(4.0), None, None, Some(12.0)]);
    }

    #[test]
    fn test_rolling_weighted_mean_strict() {
        let data = vec![None, Some(1.0), Some(2.0), None, Some(4.0)];

        let means = rolling_weighted_mean_strict(&data, 2);

        assert_eq!(means, vec![None, None, Some(5.0 / 3.0), None, None]);
    }

    #[test]
    fn test_forward_shift_zero_period_returns_aligned_missing_values() {
        assert_eq!(forward_shift(vec![Some(1.0), None], 0), vec![None, None]);
        assert_eq!(forward_shift::<f64>(vec![], 0), vec![]);
    }

    #[test]
    fn test_forward_shift() {
        let values = vec![Some(1.0), None, Some(3.0)];

        let result = forward_shift(values, 2);

        assert_eq!(result, vec![None, Some(1.0), None, Some(3.0)]);
    }

    #[test]
    fn test_calc_clv() {
        let test_cases = vec![
            (1.0, 2.0, 3.0, -3.0),
            (1.0, 2.0, 1.0, 1.0),
            (1.0, 1.0, 1.0, 0.0),
        ];
        for (high, low, close, expected) in test_cases {
            let result = calc_clv(high, low, close);
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn test_calc_true_ranges() {
        let highs = vec![
            10.0, 12.0, 11.5, 13.0, 14.5, 13.5, 15.0, 16.0, 15.5, 17.0, 18.0, 17.5, 19.0, 20.0,
            19.5, 21.0, 22.0, 21.5, 23.0, 24.0, 23.5,
        ];
        let lows = vec![
            9.0, 10.5, 10.0, 11.5, 13.0, 12.0, 13.5, 14.5, 14.0, 15.5, 16.5, 16.0, 17.5, 18.5,
            18.0, 19.5, 20.5, 20.0, 21.5, 22.5, 22.0,
        ];
        let closes = vec![
            9.5, 11.5, 10.5, 12.5, 14.0, 13.0, 14.5, 15.5, 15.0, 16.5, 17.5, 17.0, 18.5, 19.5,
            19.0, 20.5, 21.5, 21.0, 22.5, 23.5, 23.0,
        ];

        let expected = vec![
            2.5, 1.5, 2.5, 2.0, 2.0, 2.0, 1.5, 1.5, 2.0, 1.5, 1.5, 2.0, 1.5, 1.5, 2.0, 1.5, 1.5,
            2.0, 1.5, 1.5,
        ];

        let result = (1..highs.len())
            .map(|i| calc_tr(highs[i], lows[i], closes[i - 1]))
            .collect::<Vec<_>>();
        assert_eq!(result, expected, "Failed for dynamic input");
    }

    #[test]
    fn test_calc_true_ranges_aligned_requires_valid_predecessor() {
        let highs = vec![Some(10.0), Some(12.0), None, Some(15.0)];
        let lows = vec![Some(8.0), Some(10.0), None, Some(13.0)];
        let closes = vec![Some(9.0), Some(11.0), None, Some(14.0)];

        let result = calc_true_ranges_aligned(&highs, &lows, &closes);

        assert_eq!(result, vec![None, Some(3.0), None, None]);
    }

    #[test]
    fn test_calc_true_ranges_aligned_requires_predecessor_high_low() {
        let highs = vec![Some(10.0), None, Some(13.0), Some(15.0)];
        let lows = vec![Some(8.0), None, Some(11.0), Some(13.0)];
        let closes = vec![Some(9.0), Some(12.0), Some(12.5), Some(14.0)];

        let result = calc_true_ranges_aligned(&highs, &lows, &closes);

        assert_eq!(result, vec![None, None, None, Some(2.5)]);
    }

    #[test]
    fn test_calc_wilders_smoothing() {
        // Using extended data for a more robust test case.
        let data = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        let period = 3;
        let mut result = Vec::with_capacity(data.len() - period + 1);
        let mut partial_sum: f64 = data.iter().take(period - 1).sum();
        for &value in &data[period - 1..] {
            partial_sum = partial_sum - (partial_sum / period as f64) + value;
            result.push(partial_sum);
        }

        let expected = vec![
            Some(5.0),
            Some(22.0 / 3.0),
            Some(89.0 / 9.0),
            Some(340.0 / 27.0),
            Some(1247.0 / 81.0),
        ];
        assert_eq!(
            round_vec(result.into_iter().map(Some).collect(), 8),
            round_vec(expected, 8)
        );
    }

    #[test]
    fn test_calc_wilders_smoothing_aligned_resumes_after_gap() {
        let data = vec![Some(1.0), Some(2.0), None, Some(3.0), Some(4.0)];

        let result = wilders_smoothing_aligned(&data, 2);

        assert_eq!(result, vec![None, Some(2.5), None, Some(4.25), Some(6.125)]);
    }

    #[test]
    fn test_calc_wilders_smoothing_aligned_requires_contiguous_seed_window() {
        let data = vec![Some(1.0), None, Some(2.0), Some(3.0), Some(4.0)];

        let result = wilders_smoothing_aligned(&data, 2);

        assert_eq!(result, vec![None, None, None, Some(4.0), Some(6.0)]);
    }
}
