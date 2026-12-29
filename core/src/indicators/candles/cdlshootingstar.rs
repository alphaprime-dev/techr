use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    star::<true, _>(out, bars)
}

#[cfg(test)]
first_signal_after_gap!(cdlshootingstar, 11, -100, [14, 16, 13, 13]);
