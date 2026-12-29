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
                x.white() != p.white()
                    && near(x.o, p.o, 0.05 * r)
                    && x.body() > long
                    && (if x.white() { x.lower() } else { x.upper() }) < 0.1 * s,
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
