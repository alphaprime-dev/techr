use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        12,
        || [Body(2), Body(1)],
        |x, p, a, [long, short]| {
            signal(
                a.white() & !p.white()
                    && p.bottom() > a.top()
                    && a.body() > long
                    && p.body() <= short
                    && !x.white()
                    && x.o > p.o
                    && x.c < p.c
                    && x.c > a.c,
                -100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlupsidegap2crows,
    12,
    -100,
    [13, 21, 11, 20],
    [23, 25, 20, 22],
    [27, 30, 18, 21]
);
