use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        10,
        || [Range(0), Recent(0)],
        |x, _, _, [r, near]| {
            let mid = x.l + (x.h - x.l) / 2.;
            signal(
                (x.body() <= 0.1 * r)
                    & (x.lower() > x.body())
                    & (x.upper() > x.body())
                    & (x.bottom() <= mid + 0.2 * near)
                    & (x.top() >= mid - 0.2 * near),
                100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(cdlrickshawman, 10, 100, [9, 12, 7, 10]);
