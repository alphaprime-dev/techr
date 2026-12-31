use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(
    out: &mut [O],
    bars: impl Fn(usize) -> Bar + Sync,
    pen: f64,
) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        11,
        || [Body(1)],
        |x, p, _, [long]| {
            signal(
                p.white() & !x.white() & (x.o > p.h)
                    && p.body() > long
                    && x.c > p.o
                    && x.c < p.c - p.body() * pen,
                -100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdldarkcloudcover(0.5),
    11,
    -100,
    [21, 28, 21, 28],
    [30, 31, 21, 23]
);

#[test]
fn reset_keeps_the_custom_penetration_threshold() {
    let mut custom = stream::DarkCloudCover::new(0.8);
    let mut standard = stream::DarkCloudCover::default();
    for state in [&mut custom, &mut standard] {
        state.commit(12., 13., 8., 10.);
        state.reset();
        for _ in 0..10 {
            state.commit(8., 15., 5., 12.);
        }
        state.commit(21., 28., 21., 28.);
    }
    assert_eq!(standard.preview(30., 31., 21., 23.), Some(-100));
    assert_eq!(custom.preview(30., 31., 21., 23.), Some(0));
    assert_eq!(custom.commit(30., 31., 21., 22.), Some(-100));
}
