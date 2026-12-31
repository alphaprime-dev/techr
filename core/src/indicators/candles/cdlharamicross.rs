use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        11,
        || [Body(1), Range(0)],
        |x, p, _, [long, range]| harami(x, p, long, 0.1 * range),
    )
}

#[cfg(test)]
first_signal_after_gap!(cdlharamicross, 11, 100, [14, 15, 5, 6], [9, 11, 8, 10]);

#[test]
fn harami_cross_recovers_when_an_overflowing_range_expires() {
    let mut open = [Some(10.); 13];
    let mut close = [Some(11.); 13];
    let mut high = [Some(21.); 13];
    let mut low = [Some(9.); 13];
    high[1] = Some(1e308);
    low[1] = Some(-1e308);
    close[11] = Some(20.);
    open[12] = Some(15.);
    close[12] = Some(16.);
    assert_eq!(cdlharamicross(&open, &high, &low, &close)[12], Some(-100));
}
