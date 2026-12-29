use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        12,
        || [Body(2), Range(1), Body(0), Range(0)],
        |x, p, a, [long, r, short, s]| {
            signal(
                !a.white() & !p.white() & !x.white()
                    && a.body() > long
                    && a.lower() > a.body()
                    && p.body() < a.body()
                    && p.o > a.c
                    && p.o <= a.h
                    && p.l < a.c
                    && p.l >= a.l
                    && p.lower() > 0.1 * r
                    && x.body() < short
                    && x.lower() < 0.1 * s
                    && x.upper() < 0.1 * s
                    && x.l > p.l
                    && x.h < p.h,
                100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdl3starsinsouth,
    12,
    100,
    [30, 30, 10, 22],
    [24, 25, 15, 20],
    [19, 19, 18, 18]
);
