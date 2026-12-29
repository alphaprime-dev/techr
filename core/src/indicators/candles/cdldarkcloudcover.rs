use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(
    out: &mut [O],
    bars: impl Fn(usize) -> Bar + Sync,
    pen: f64,
) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        11,
        || [Body(1)],
        |x, p, _, [long]| {
            signal(
                p.white() & !x.white() & (x.o > p.h)
                    && p.body() > long
                    && x.c > p.o
                    && x.c < p.c - p.body() * pen,
                -100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdldarkcloudcover(0.5),
    11,
    -100,
    [21, 28, 21, 28],
    [30, 31, 21, 23]
);
