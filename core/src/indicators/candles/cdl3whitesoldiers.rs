use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        12,
        || [Range(2), Range(1), Range(0), Recent(2), Recent(1), Body(0)],
        |x, p, a, [u, v, w, r, s, short]| {
            signal(
                advancing(x, p, a, r, s)
                    && a.upper() < 0.1 * u
                    && p.upper() < 0.1 * v
                    && x.upper() < 0.1 * w
                    && p.body() > a.body() - 0.6 * r
                    && x.body() > p.body() - 0.6 * s
                    && x.body() > short,
                100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdl3whitesoldiers,
    12,
    100,
    [15, 18, 11, 18],
    [17, 19, 13, 19],
    [19, 23, 17, 23]
);
