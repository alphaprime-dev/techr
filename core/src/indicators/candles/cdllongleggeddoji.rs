use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    doji(out, bars, |x, _| {
        (x.lower() > x.body()) | (x.upper() > x.body())
    })
}

#[cfg(test)]
first_signal_after_gap!(cdllongleggeddoji, 10, 100, [9, 12, 9, 10]);
