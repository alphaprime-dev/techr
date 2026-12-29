use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        6,
        || [Recent(1)],
        |x, p, _, [r]| {
            signal(
                !x.white() & !p.white() & (x.c >= p.c - 0.05 * r) & (x.c <= p.c + 0.05 * r),
                100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(cdlmatchinglow, 6, 100, [14, 15, 5, 6], [12, 13, 5, 6]);
