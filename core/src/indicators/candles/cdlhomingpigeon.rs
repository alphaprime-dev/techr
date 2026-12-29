use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        11,
        || [Body(1), Body(0)],
        |x, p, _, [long, short]| {
            let valid = (p.body() > long) & (x.body() <= short);
            signal(valid & (p.c < x.c) & (x.c < x.o) & (x.o < p.o), 100)
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(cdlhomingpigeon, 11, 100, [14, 15, 5, 6], [12, 13, 7, 8]);
