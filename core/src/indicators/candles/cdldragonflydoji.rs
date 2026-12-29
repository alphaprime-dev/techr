use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    doji(out, bars, |x, limit| {
        (x.upper() < limit) & (x.lower() > limit)
    })
}

#[cfg(test)]
first_signal_after_gap!(cdldragonflydoji, 10, 100, [9, 10, 7, 10]);
