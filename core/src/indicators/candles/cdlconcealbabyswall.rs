use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan_five(
        out,
        bars,
        13,
        || [Range(3), Range(2), Range(1)],
        |[x, p, a, b, _], [u, v, w]| {
            signal(
                !b.white() & !a.white() & !p.white() & !x.white()
                    && b.lower() < 0.1 * u
                    && b.upper() < 0.1 * u
                    && a.lower() < 0.1 * v
                    && a.upper() < 0.1 * v
                    && p.top() < a.bottom()
                    && p.upper() > 0.1 * w
                    && p.h > a.c
                    && x.h > p.h
                    && x.l < p.l,
                100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlconcealbabyswall,
    13,
    100,
    [30, 30, 25, 25],
    [25, 25, 20, 20],
    [19, 22, 15, 15],
    [23, 24, 12, 13]
);
