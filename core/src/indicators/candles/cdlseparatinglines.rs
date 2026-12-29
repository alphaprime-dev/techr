use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        11,
        || [Recent(1), Body(0), Range(0)],
        |x, p, _, [r, long, s]| {
            signal(
                (x.white() != p.white()) & (x.body() > long)
                    && near(x.o, p.o, 0.05 * r)
                    && if x.white() {
                        x.o - x.l < 0.1 * s
                    } else {
                        x.h - x.o < 0.1 * s
                    },
                100 * x.sign(),
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlseparatinglines,
    11,
    -100,
    [22, 24, 21, 24],
    [22, 22, 16, 16]
);
