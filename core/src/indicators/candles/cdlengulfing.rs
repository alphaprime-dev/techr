use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    fixed_window(out, bars, 2, |x, p, _| {
        let up = !p.white() & (x.o <= p.c) & (x.c >= p.o);
        let down = p.white() & (x.o >= p.c) & (x.c <= p.o);
        let strict = (x.o != p.c) & (x.c != p.o);
        let distinct = (x.o != p.c) | (x.c != p.o);
        let score = if strict { 100 } else { 80 };
        signal(
            (up | down) & distinct,
            if p.white() { -score } else { score },
        )
    })
}

#[cfg(test)]
first_signal_after_gap!(cdlengulfing, 2, -80, [8, 15, 5, 12], [12, 13, 6, 7]);

#[test]
fn engulfing_restarts_after_gaps_across_long_series() {
    let open = [Some(1.), Some(3.), Some(2.), Some(5.), None].repeat(8000);
    let close = [Some(1.), Some(2.), Some(4.), Some(1.), Some(1.)].repeat(8000);
    let high = vec![Some(5.); open.len()];
    let low = vec![Some(1.); open.len()];
    assert_eq!(
        cdlengulfing(&open, &high, &low, &close),
        [None, None, Some(80), Some(-100), None].repeat(8000)
    );
}

#[test]
fn engulfing_distinguishes_shared_edges_from_strict_engulfment() {
    let open = [1., 3., 2., 5., 1.].map(Some);
    let close = [1., 2., 4., 1., 5.].map(Some);
    let high = [Some(5.); 5];
    let low = [Some(1.); 5];
    assert_eq!(
        cdlengulfing(&open, &high, &low, &close),
        [None, None, Some(80), Some(-100), Some(0)]
    );
}
