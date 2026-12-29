use super::*;
use crate::testutils::{assert_indicator, load_data_nullable};
#[test]
fn studies_match_talib_on_market_prices() {
    for symbol in ["TSLA", "005930"] {
        let load = |field: &str| load_data_nullable(&format!("../data/{symbol}.json"), field);
        let (h, l, c) = (load("h"), load("l"), load("c"));
        let scores = ht_dcperiod(&c);
        assert_indicator("ht_dcperiod", symbol, &scores);
        let scores = ht_dcphase(&c);
        assert_indicator("ht_dcphase", symbol, &scores);
        let scores = ht_phasor(&c);
        assert_indicator("ht_phasor_inphase", symbol, &scores.0);
        assert_indicator("ht_phasor_quadrature", symbol, &scores.1);
        let scores = ht_sine(&c);
        assert_indicator("ht_sine_sine", symbol, &scores.0);
        assert_indicator("ht_sine_leadsine", symbol, &scores.1);
        let scores = ht_trendmode(&c);
        assert_indicator("ht_trendmode", symbol, &scores);
        let scores = ht_trendline(&c);
        assert_indicator("ht_trendline", symbol, &scores);
        let scores = swak_2php(&c, 20);
        assert_indicator("swak_2php", symbol, &scores);
        let scores = swak_bp(&c, 20, 0.1);
        assert_indicator("swak_bp", symbol, &scores);
        let scores = swak_hp(&c, 20);
        assert_indicator("swak_hp", symbol, &scores);
        let scores = swak_butter(&c, 20);
        assert_indicator("swak_butter", symbol, &scores);
        let scores = swak_gauss(&c, 20);
        assert_indicator("swak_gauss", symbol, &scores);
        let scores = sarext(&h, &l, 0.0, 0.0, [0.02, 0.02, 0.2], [0.02, 0.02, 0.2]);
        assert_indicator("sarext", symbol, &scores);
        let scores = zigzag(&h, &l, 5.0, 1);
        assert_indicator("zigzag_zigzag", symbol, &scores.0);
        assert_indicator("zigzag_trend", symbol, &scores.1);
        assert_indicator("zigzag_pivotidx", symbol, &scores.2);
        let scores = frama(&h, &l, 16);
        assert_indicator("frama", symbol, &scores);
        let scores = alligator(&h, &l, [13, 8, 5]);
        assert_indicator("alligator_jaw", symbol, &scores.0);
        assert_indicator("alligator_teeth", symbol, &scores.1);
        assert_indicator("alligator_lips", symbol, &scores.2);
        let scores = gator(&h, &l, [13, 8, 5], [8, 5, 3]);
        assert_indicator("gator_upper", symbol, &scores.0);
        assert_indicator("gator_lower", symbol, &scores.1);
        let scores = kst(&c, [10, 15, 20, 30], [10, 10, 10, 15], 9);
        assert_indicator("kst_kst", symbol, &scores.0);
        assert_indicator("kst_kstsignal", symbol, &scores.1);
        let scores = kstext(
            &c,
            [10, 15, 20, 30],
            [10, 10, 10, 15],
            9,
            MaType::Sma,
            MaType::Sma,
        );
        assert_indicator("kstext_kst", symbol, &scores.0);
        assert_indicator("kstext_kstsignal", symbol, &scores.1);
        let scores = stc(&c, 23, 50, 10);
        assert_indicator("stc", symbol, &scores);
        let scores = sqzmom(&h, &l, &c, 20, 2.0, 20, [2.0, 1.5, 1.0]);
        assert_indicator("sqzmom_momentum", symbol, &scores.0);
        assert_indicator("sqzmom_squeeze", symbol, &scores.1);
        let scores = wavetrend(&h, &l, &c, 10, 21, 4);
        assert_indicator("wavetrend_wt1", symbol, &scores.0);
        assert_indicator("wavetrend_wt2", symbol, &scores.1);
    }
}

#[test]
fn hilbert_outputs_on_flat_zero_prices_preserve_cycle_phase() {
    let x = [Some(0.); 64];
    assert!((ht_dcperiod(&x)[32].unwrap() - 5.888993599430639).abs() < 1e-9);
    assert!((ht_dcphase(&x)[63].unwrap() + 29.421263387171507).abs() < 1e-9);
    let (real, imag) = ht_phasor(&x);
    assert_eq!((real[32], imag[32]), (Some(0.), Some(0.)));
    let (wave, lead) = ht_sine(&x);
    assert!((wave[63].unwrap() + 0.49122704128834965).abs() < 1e-9);
    assert!((lead[63].unwrap() - 0.268562356953562).abs() < 1e-9);
    assert_eq!(ht_trendmode(&x)[63], Some(0.));
    assert_eq!(ht_trendline(&x)[63], Some(0.));
}

#[test]
fn filters_seed_from_the_first_price_after_a_gap() {
    let x = [Some(7.), None, Some(3.)];
    for values in [swak_hp(&x, 5), swak_2php(&x, 2), swak_bp(&x, 5, 0.1)] {
        assert_eq!(values, [Some(0.), None, Some(0.)]);
    }
    for values in [swak_butter(&x, 20), swak_gauss(&x, 20)] {
        assert!((values[2].unwrap() - 3.).abs() < 1e-12);
    }
}

#[test]
fn rising_highs_reverse_short_stops_and_keep_absolute_pivot_positions() {
    let h = [None, Some(10.), Some(12.)];
    let l = [None, Some(8.), Some(9.)];
    let (p, d, index) = zigzag(&h, &l, 5., 1);
    assert_eq!((p[2], d[2], index[2]), (Some(12.), Some(1.), Some(2.)));
    assert_eq!(
        sarext(&h, &l, -11., 0., [0.02, 0.02, 0.2], [0.02, 0.02, 0.2])[2],
        Some(9.)
    );
}

#[test]
fn flat_midpoints_have_equal_alligator_lines_and_no_gator_spread() {
    let x = [Some(3.); 17];
    assert_eq!(frama(&x, &x, 16)[16], Some(3.));
    assert_eq!(frama(&x, &x, 3), [None; 17]);
    let (j, t, l) = alligator(&x, &x, [13, 8, 5]);
    assert_eq!((j[12], t[12], l[12]), (Some(3.), Some(3.), Some(3.)));
    let (u, d) = gator(&x, &x, [13, 8, 5], [8, 5, 3]);
    assert_eq!((u[15], d[15]), (Some(0.), Some(0.)));
}

#[test]
fn zero_ranges_produce_neutral_momentum_and_signal_lines() {
    let x = [Some(0.); 68];
    assert_eq!(stc(&x, 23, 50, 10)[67], Some(0.));
    for ((a, b), index) in [
        (kst(&x, [10, 15, 20, 30], [10, 10, 10, 15], 9), 52),
        (
            kstext(
                &x,
                [10, 15, 20, 30],
                [10, 10, 10, 15],
                9,
                MaType::Ema,
                MaType::Ema,
            ),
            52,
        ),
        (sqzmom(&x, &x, &x, 20, 2., 20, [2., 1.5, 1.]), 38),
        (wavetrend(&x, &x, &x, 10, 21, 4), 41),
    ] {
        assert_eq!((a[index], b[index]), (Some(0.), Some(0.)));
    }
}

#[test]
fn sarext_stays_long_when_the_low_is_one_ulp_above_the_stop() {
    let h = [2., 8., 9.].map(Some);
    let l = [1., 7., 1.1400000000000001].map(Some);
    let side = [0.02, 0.02, 0.2];
    assert_eq!(
        sarext(&h, &l, 0., 0., side, side),
        [None, Some(1.), Some(1.14)]
    );
}

#[cfg(feature = "parallel")]
#[test]
fn frama_and_kst_preserve_order_across_parallel_windows() {
    let high: Vec<_> = (0..35027)
        .map(|i| Some(2.0 + ((i * 37) % 101) as f64 / 7.0))
        .collect();
    let low: Vec<_> = high.iter().map(|x| x.map(|v| v - 1.)).collect();
    let run = || {
        (
            frama(&high, &low, 18),
            kst(&high, [10, 15, 20, 30], [10, 10, 10, 15], 9),
        )
    };
    // Nested work stays sequential, providing a reference for each boundary.
    let sequential = rayon::join(run, || ()).0;
    assert_eq!(run(), sequential);
}

#[test]
fn sqzmom_overflow_preserves_prior_momentum_and_squeeze_level() {
    let x = [1., 1., 1., f64::MAX, f64::MAX].map(Some);
    let (momentum, squeeze) = sqzmom(&x, &x, &x, 2, 2., 2, [2., 1.5, 1.]);
    assert_eq!(momentum[2], Some(0.));
    assert_eq!(momentum[4], None);
    assert_eq!(squeeze[2], Some(0.));
}

#[test]
fn kst_accepts_longer_smoothing_windows_than_kstext() {
    let prices = vec![Some(1.); 10_002];
    let periods = [10_001, 1, 1, 1];
    let (line, signal) = kst(&prices, [1; 4], periods, 1);
    assert_eq!(&line[10_000..], &[None, Some(0.)]);
    assert_eq!(&signal[10_000..], &[None, Some(0.)]);
    let (line, signal) = kstext(&prices, [1; 4], periods, 1, MaType::Sma, MaType::Sma);
    assert_eq!(line[10_001], None);
    assert_eq!(signal[10_001], None);
}
