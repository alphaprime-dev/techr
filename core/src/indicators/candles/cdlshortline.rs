use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    line::<false, _>(out, bars)
}

#[cfg(test)]
first_signal_after_gap!(cdlshortline, 10, 100, [9, 14, 7, 12]);
