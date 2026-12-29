use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        12,
        || [Body(2), Body(0)],
        |x, p, a, [long, short]| {
            signal(
                !a.white() & !p.white() & x.white()
                    && p.c > a.c
                    && p.o <= a.o
                    && p.l < a.l
                    && x.o > p.l
                    && a.body() > long
                    && x.body() < short,
                100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlunique3river,
    12,
    100,
    [16, 16, 9, 9],
    [15, 19, 7, 11],
    [10, 13, 6, 10]
);
