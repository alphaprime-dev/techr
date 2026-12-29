use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan_five(
        out,
        bars,
        14,
        || [Range(1)],
        |[x, p, a, b, c], [r]| {
            signal(
                !c.white() & !b.white() & !a.white() & !p.white() & x.white()
                    && c.o > b.o
                    && b.o > a.o
                    && c.c > b.c
                    && b.c > a.c
                    && p.upper() > 0.1 * r
                    && x.o > p.o
                    && x.c > p.h,
                100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlladderbottom,
    14,
    100,
    [30, 33, 29, 29],
    [28, 28, 26, 26],
    [13, 15, 9, 11],
    [10, 14, 1, 2],
    [20, 27, 20, 27]
);
