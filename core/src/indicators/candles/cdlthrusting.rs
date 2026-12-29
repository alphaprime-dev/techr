use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    neck(out, bars, |x, p, e| {
        (x.c > p.c + e) & (x.c <= p.c + p.body() / 2.)
    })
}

#[cfg(test)]
first_signal_after_gap!(cdlthrusting, 11, -100, [14, 15, 5, 6], [4, 11, 3, 10]);
