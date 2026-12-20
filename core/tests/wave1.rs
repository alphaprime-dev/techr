use techr_core::*;

#[test]
fn moving_averages_align_warmup_and_preserve_gaps() {
    let data = [
        Some(1.),
        Some(2.),
        Some(3.),
        Some(4.),
        Some(5.),
        None,
        Some(7.),
    ];
    assert_eq!(
        round_vec(dema(&data, 2), 8),
        vec![
            None,
            None,
            Some(3.),
            Some(4.),
            Some(5.),
            None,
            Some(6.88888889)
        ]
    );
    assert_eq!(
        tema(&data[..5], 2),
        vec![None, None, None, Some(4.), Some(5.)]
    );
    assert_eq!(
        round_vec(hma(&data, 2), 8),
        vec![
            None,
            Some(2.33333333),
            Some(3.33333333),
            Some(4.33333333),
            Some(5.33333333),
            None,
            None
        ]
    );
    assert_eq!(
        vwma(&data, &[Some(1.); 7], 2),
        vec![None, Some(1.5), Some(2.5), Some(3.5), Some(4.5), None, None]
    );
    assert_eq!(vwma(&data, &[Some(0.); 7], 2), vec![None; 7]);
    for result in [
        hma(&data, 0),
        dema(&data, 0),
        tema(&data, 0),
        vwma(&data, &[], 2),
    ] {
        assert_eq!(result, vec![None; 7]);
    }
}

#[test]
fn volatility_uses_population_variance_and_techr_atr_seed() {
    let high = [Some(2.), Some(4.), Some(5.), Some(8.)];
    let low = [Some(0.), Some(2.), Some(3.), Some(6.)];
    let close = [Some(1.), Some(3.), Some(4.), Some(7.)];
    assert_eq!(
        stddev(&close, 2),
        vec![None, Some(1.), Some(0.5), Some(1.5)]
    );
    // TA-Lib seeds ATR from two ranges at row 2 (2.5); Techr seeds at row 1 (3).
    assert_eq!(
        natr(&high, &low, &close, 2),
        vec![None, Some(100.), Some(62.5), Some(100. * 3.25 / 7.)]
    );
    let (upper, middle, lower) = kc(&high, &low, &close, 2, 2.);
    assert_eq!(
        round_vec(middle, 8),
        vec![None, Some(2.), Some(3.33333333), Some(5.77777778)]
    );
    assert_eq!(
        round_vec(upper, 8),
        vec![None, Some(8.), Some(8.33333333), Some(12.27777778)]
    );
    assert_eq!(
        round_vec(lower, 8),
        vec![None, Some(-4.), Some(-1.66666667), Some(-0.72222222)]
    );
    assert_eq!(
        chop(&[Some(1.); 4], &[Some(1.); 4], &[Some(1.); 4], 2),
        vec![None; 4]
    );
    assert_eq!(
        stddev(&[Some(1.), None, Some(3.), Some(5.)], 2),
        vec![None, None, None, Some(1.)]
    );
}

#[test]
fn vwap_anchors_to_input_and_preserves_totals_across_gaps() {
    let price = [Some(2.), Some(4.), None, Some(8.), Some(10.)];
    let volume = [Some(0.), Some(2.), Some(3.), Some(0.), Some(2.)];
    assert_eq!(
        vwap(&price, &price, &price, &volume),
        vec![None, Some(4.), None, Some(4.), Some(7.)]
    );
    assert_eq!(
        vwap(&price[4..], &price[4..], &price[4..], &volume[4..]),
        vec![Some(10.)]
    );
}

#[test]
fn supertrend_preserves_state_across_gaps() {
    let price = [Some(10.), Some(10.), None, Some(12.), Some(12.)];
    assert_eq!(
        supertrend(&price, &price, &price, 1, 0.),
        vec![None, Some(10.), None, None, Some(12.)]
    );
    assert_eq!(supertrend(&price, &price, &price, 0, 2.), vec![None; 5]);
}

#[test]
fn supertrend_distinguishes_bands_and_preserves_trend_at_equality() {
    let high = [11., 11., 9., 8., 10., 11.].map(Some);
    let low = [9., 9., 7., 6., 8., 9.].map(Some);
    let close = [10., 10., 8., 7., 9., 10.].map(Some);
    assert_eq!(
        supertrend(&high, &low, &close, 1, 1.),
        vec![None, Some(8.), Some(8.), Some(9.), Some(9.), Some(8.)]
    );
}

#[test]
fn chop_recovers_only_after_complete_true_range_windows() {
    let price = [
        Some(1.),
        Some(2.),
        Some(3.),
        None,
        Some(5.),
        Some(6.),
        Some(7.),
    ];
    assert_eq!(
        chop(&price, &price, &price, 2),
        vec![None, None, Some(100.), None, None, None, Some(100.)]
    );
}

#[test]
fn official_talib_v084_reference_values_and_null_positions() {
    // Official v0.8.4 (999194af), TA_Initialize defaults, period=2, STDDEV nbdev=1.
    let data = [1., 4., 2., 8., 3., 7., 5., 10.].map(Some);
    assert_eq!(
        round_vec(dema(&data, 2), 8),
        vec![
            None,
            None,
            Some(2.),
            Some(7.29629630),
            Some(3.75308642),
            Some(6.58024691),
            Some(5.30315501),
            Some(9.47096479)
        ]
    );
    assert_eq!(
        round_vec(tema(&data, 2), 8),
        vec![
            None,
            None,
            None,
            Some(7.29629630),
            Some(3.25102881),
            Some(6.69272977),
            Some(5.13854595),
            Some(9.76878525)
        ]
    );
    assert_eq!(
        stddev(&data, 2),
        vec![
            None,
            Some(1.5),
            Some(1.),
            Some(3.),
            Some(2.5),
            Some(2.),
            Some(1.),
            Some(2.5)
        ]
    );
    let high = [2., 5., 3., 9., 4., 8., 6., 11.].map(Some);
    let low = [0., 3., 1., 7., 2., 6., 4., 9.].map(Some);
    // TA-Lib starts row 2; Techr additionally emits its ATR seed at row 1.
    assert_eq!(
        round_vec(natr(&high, &low, &data, 2), 8),
        vec![
            None,
            Some(100.),
            Some(175.),
            Some(65.625),
            Some(187.5),
            Some(75.89285714),
            Some(83.125),
            Some(50.78125)
        ]
    );
    // TA-Lib period=1 returns raw TR=4; Techr consistently normalizes to percent.
    assert_eq!(
        natr(&high[..2], &low[..2], &data[..2], 1),
        vec![None, Some(100.)]
    );
}

#[test]
fn invalid_periods_shapes_and_denominators_remain_unavailable() {
    let data = [Some(0.), Some(0.), Some(0.)];
    assert_eq!(hma(&[Some(f64::MAX)], 1), vec![Some(f64::MAX)]);
    for output in [
        hma(&data, 4),
        dema(&data, 4),
        tema(&data, 4),
        stddev(&data, 0),
        chop(&data, &data, &data, 1),
        natr(&data, &[], &data, 2),
        supertrend(&data, &data, &data, 2, -1.),
        vwap(&data, &data, &data, &[]),
    ] {
        assert_eq!(output, vec![None; 3]);
    }
    assert_eq!(natr(&data, &data, &data, 2), vec![None, Some(0.), Some(0.)]);
    assert_eq!(stddev(&data, 1), vec![Some(0.); 3]);
    let gap = [Some(1.), Some(f64::NAN), Some(3.), Some(5.)];
    assert_eq!(stddev(&gap, 2), vec![None, None, None, Some(1.)]);
    assert_eq!(
        vwma(&gap, &[Some(1.); 4], 2),
        vec![None, None, None, Some(4.)]
    );
}

#[test]
fn official_talib_v084_composite_and_volume_references() {
    let data = [1., 4., 2., 8., 3., 7., 5., 10.].map(Some);
    let high = [2., 5., 3., 9., 4., 8., 6., 11.].map(Some);
    let low = [0., 3., 1., 7., 2., 6., 4., 9.].map(Some);
    let volume = [1., 2., 3., 4., 5., 6., 7., 8.].map(Some);
    assert_eq!(
        round_vec(hma(&data, 4), 8),
        vec![
            None,
            None,
            None,
            None,
            Some(5.72222222),
            Some(5.53333333),
            Some(5.83333333),
            Some(8.25555556)
        ]
    );
    assert_eq!(
        round_vec(vwma(&data, &volume, 2), 8),
        vec![
            None,
            Some(3.),
            Some(2.8),
            Some(5.42857143),
            Some(5.22222222),
            Some(5.18181818),
            Some(5.92307692),
            Some(7.66666667)
        ]
    );
    assert_eq!(
        round_vec(chop(&high, &low, &data, 2), 8),
        vec![
            None,
            None,
            Some(80.73549221),
            Some(32.19280949),
            Some(89.30847961),
            Some(87.44691179),
            Some(100.),
            Some(36.25700794)
        ]
    );
    assert_eq!(
        round_vec(vwap(&high, &low, &data, &volume), 8),
        vec![
            Some(1.),
            Some(3.),
            Some(2.5),
            Some(4.7),
            Some(4.13333333),
            Some(4.95238095),
            Some(4.96428571),
            Some(6.08333333)
        ]
    );
    // TA-Lib flat CHOP=100 and leading zero-volume VWAP=0; Techr uses unavailable.
    assert_eq!(
        chop(&[Some(1.); 3], &[Some(1.); 3], &[Some(1.); 3], 2),
        vec![None; 3]
    );
    assert_eq!(
        vwap(&data[..1], &data[..1], &data[..1], &[Some(0.)]),
        vec![None]
    );
    // KC always uses Techr's full-history EMA seed; TA-Lib KC rebases its EMA
    // to the joint lookback (row 2 here), giving 3 rather than 13/6.
    assert!((kc_middle(&high, &low, &data, 2, 2.)[2].unwrap() - 13. / 6.).abs() < 1e-12);
    // Techr's first ATR seeds at row 1: lower band=4-4=0. TA-Lib seeds at
    // row 2: lower band=2-3.5=-1.5. Both seed bullish with strict final-band crossing.
    assert_eq!(supertrend(&high, &low, &data, 2, 1.)[1], Some(0.));
}

#[test]
fn keltner_center_uses_typical_price_instead_of_close() {
    let high = [Some(8.); 3];
    let low = [Some(2.); 3];
    let close = [Some(2.); 3];
    assert_eq!(
        round_vec(kc_middle(&high, &low, &close, 2, 2.), 8),
        vec![None, Some(4.), Some(4.)]
    );
}
