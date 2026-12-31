use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        11,
        || [Body(1), Body(0), Recent(1)],
        |x, p, _, [u, v, r]| {
            signal(
                x.white() != p.white() && p.body() > u && x.body() > v && near(x.c, p.c, 0.05 * r),
                100 * x.sign(),
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlcounterattack,
    11,
    100,
    [13, 16, 13, 13],
    [16, 18, 11, 12],
    [30, 33, 26, 26],
    [18, 27, 17, 26]
);
