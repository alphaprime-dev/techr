use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    doji(out, bars, |_, _| true)
}

#[cfg(test)]
first_signal_after_gap!(cdldoji, 10, 100, [9, 12, 8, 10]);

#[test]
fn doji_accepts_finite_prices_even_when_their_sum_overflows() {
    let prices = [Some(f64::MAX); 11];
    let scores = cdldoji(&prices, &prices, &prices, &prices);
    assert_eq!(scores[10], Some(100));
}

#[test]
fn doji_uses_ten_previous_ranges_and_restarts_after_missing_bars() {
    let open = [Some(5.); 24];
    let mut high = [Some(10.); 24];
    let low = [Some(0.); 24];
    let mut close = open;
    close[10] = Some(6.);
    close[11] = Some(7.);
    high[12] = None;
    let scores = cdldoji(&open, &high, &low, &close);
    assert_eq!(&scores[..10], &[None; 10]);
    assert_eq!(&scores[10..12], &[Some(100), Some(0)]);
    assert_eq!(&scores[12..23], &[None; 11]);
    assert_eq!(scores[23], Some(100));
}

#[test]
fn doji_keeps_the_serial_threshold_after_a_large_range_expires() {
    let open = vec![Some(0.0); 40_000];
    let mut high = vec![Some(10.0); open.len()];
    let close = vec![Some(1.0); open.len()];
    // A huge range absorbs the other nine terms. Re-seeding later would
    // incorrectly restore the threshold to 1 before the next gap.
    high[150] = Some(1e20);
    high[30_000] = None;
    let scores = cdldoji(&open, &high, &open, &close);
    assert_eq!(scores[149], Some(100));
    assert_eq!(scores[29_999], Some(0));
    assert_eq!(&scores[30_000..30_011], &[None; 11]);
    assert_eq!(scores[30_011], Some(100));
}

#[test]
fn reused_buffer_clears_old_signals_on_gaps_and_invalid_lengths() {
    let open = [5.; 25];
    let high = [10.; 25];
    let low = [0.; 25];
    let mut close = open;
    let mut out = [100; 25];
    let pattern = CandlePattern::Doji;
    assert_eq!(pattern.write_dense([&open, &high, &low, &close], &mut out), Some(10));
    assert_eq!(out[11], 100);
    close[11] = f64::NAN;
    close[22] = 8.;
    let columns = [&open[..], &high, &low, &close];
    assert_eq!(pattern.write_dense(columns, &mut out), None);
    let scores = out.map(candle_score);
    assert_eq!(scores[..10], [None; 10]);
    assert_eq!(scores[10], Some(100));
    assert_eq!(scores[11..22], [None; 11]);
    assert_eq!(scores[22..], [Some(0), Some(100), Some(100)]);
    let dense = pattern.scores_dense(columns);
    assert_eq!(dense.warmup(), None);
    assert!(dense.validity().eq(scores.iter().map(Option::is_some)));
    assert_eq!(dense.into_values(), out);
    assert_eq!(pattern.write_dense([&open, &high, &low, &close[..24]], &mut out), None);
    assert_eq!(out.map(candle_score), [None; 25]);
}
