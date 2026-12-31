use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        12,
        || [Body(2)],
        |x, p, a, [long]| {
            signal(
                a.white() & !p.white()
                    && p.bottom() > a.top()
                    && a.body() > long
                    && !x.white()
                    && x.o < p.o
                    && x.o > p.c
                    && x.c > a.o
                    && x.c < a.c,
                -100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdl2crows,
    12,
    -100,
    [13, 23, 12, 20],
    [27, 30, 22, 24],
    [25, 26, 18, 19]
);
