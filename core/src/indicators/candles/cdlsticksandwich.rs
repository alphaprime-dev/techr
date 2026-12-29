use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        7,
        || [Recent(2)],
        |x, p, b, [r]| {
            signal(
                !b.white()
                    & p.white()
                    & !x.white()
                    & (p.l > b.c)
                    & (x.c >= b.c - 0.05 * r)
                    & (x.c <= b.c + 0.05 * r),
                100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlsticksandwich,
    7,
    100,
    [14, 15, 5, 6],
    [7, 12, 7, 11],
    [12, 13, 5, 6]
);

#[test]
fn stick_sandwich_uses_only_the_five_ranges_before_the_pattern_after_a_gap() {
    let open = [5., 5., 5., 5., 5., 5., 5., 5., 4., 5.].map(Some);
    let close = [5., 5., 5., 5., 5., 5., 5., 3., 6., 3.1].map(Some);
    let low = [4., 4., 4., 4., 4., 4., 4., 3., 4., 3.].map(Some);
    let mut high = [100., 5., 5., 5., 5., 5., 5., 100., 6., 5.].map(Some);
    high[1] = None;
    let scores = cdlsticksandwich(&open, &high, &low, &close);
    assert_eq!(scores[..9], [None; 9]);
    assert_eq!(scores[9], Some(0));

    high[2] = Some(15.);
    assert_eq!(cdlsticksandwich(&open, &high, &low, &close)[9], Some(100));
}
