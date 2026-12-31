use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        11,
        || [Body(1), Body(0)],
        |x, p, _, [long, short]| harami(x, p, long, short),
    )
}

#[cfg(test)]
first_signal_after_gap!(cdlharami, 11, -80, [6, 15, 5, 14], [9, 10, 6, 6]);

#[test]
fn harami_and_homing_pigeon_recover_when_an_overflowing_body_expires() {
    let mut open = [Some(10.); 14];
    let mut close = [Some(11.); 14];
    let mut high = [Some(21.); 14];
    let mut low = [Some(9.); 14];
    high[1] = Some(1e308);
    low[1] = Some(-1e308);
    open[1] = high[1];
    close[1] = low[1];
    open[12] = Some(20.);
    close[12] = Some(10.);
    open[13] = Some(16.);
    close[13] = Some(15.);
    assert_eq!(cdlharami(&open, &high, &low, &close)[13], Some(100));
    assert_eq!(cdlhomingpigeon(&open, &high, &low, &close)[13], Some(100));
}
