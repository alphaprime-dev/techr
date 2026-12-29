use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    doji(out, bars, |x, limit| {
        (x.lower() < limit) & (x.upper() > limit)
    })
}

#[cfg(test)]
first_signal_after_gap!(cdlgravestonedoji, 10, 100, [9, 12, 9, 10]);
