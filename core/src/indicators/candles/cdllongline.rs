use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    line::<true, _>(out, bars)
}

#[cfg(test)]
first_signal_after_gap!(cdllongline, 10, -100, [13, 15, 6, 8]);
