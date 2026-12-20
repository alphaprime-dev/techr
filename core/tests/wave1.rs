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
fn supertrend_keeps_equality_and_switches_on_strict_crossings() {
    let price = [
        Some(10.),
        Some(10.),
        Some(10.),
        Some(9.),
        Some(9.),
        Some(10.),
        None,
        Some(12.),
        Some(12.),
    ];
    assert_eq!(
        supertrend(&price, &price, &price, 1, 0.),
        vec![
            None,
            Some(10.),
            Some(10.),
            Some(9.),
            Some(9.),
            Some(10.),
            None,
            None,
            Some(12.)
        ]
    );
    assert_eq!(supertrend(&price, &price, &price, 0, 2.), vec![None; 9]);
}
