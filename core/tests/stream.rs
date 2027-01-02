use techr_core::{cci, stochs, stream};

#[test]
fn previews_leave_history_unchanged_and_reinitializing_replaces_prior_bars() {
    let mut state = stream::Cci::new(3, 2);
    let prices = [1., 2., 4., 3., 9.].map(Some);
    let high = [3., 5., 6., 4., 12.].map(Some);
    let low = [0., 1., 2., 1., 8.].map(Some);
    let (line, signal) = cci(&high, &low, &prices, 3, 2);
    state.commit(500., 400., 450.);
    state.initialize(&high[..4], &low[..4], &prices[..4]);
    state.preview(None, None, None);
    let expected = (line[4], signal[4]);
    assert_eq!(state.preview(12., 8., 9.), expected);
    assert_eq!(state.commit(12., 8., 9.), expected);
    state.reset();
    assert_eq!(state.commit(12., 8., 9.), (None, None));
}

#[test]
fn slow_stochastic_recovers_after_a_gap_and_discards_expired_bars() {
    let mut state = stream::Stochs::new(5, 3, 3);
    let mut close: Vec<_> = (0..80).map(|i| Some((i % 7) as f64)).collect();
    let high: Vec<_> = (0..80).map(|i| Some(7. + (i % 3) as f64)).collect();
    let low: Vec<_> = (0..80).map(|i| Some(-((i % 5) as f64))).collect();
    close[33] = None;
    let (k, d) = stochs(&high, &low, &close, 5, 3, 3);
    for (i, &price) in close.iter().enumerate() {
        let (a, b) = state.commit(high[i], low[i], price);
        for (actual, expected) in [(a, k[i]), (b, d[i])] {
            assert_eq!(actual.is_some(), expected.is_some());
            assert!((actual.unwrap_or_default() - expected.unwrap_or_default()).abs() < 1e-10);
        }
    }
}

#[test]
fn regression_preserves_batch_centering_after_an_outlier_expires() {
    let prices = [0., 7., 3., 10., 6., 1e14, 9., 5., 1., 8.].map(Some);
    let mut state = stream::Linearreg::new(5);
    state.initialize(&prices);
    assert_eq!(state.preview(4.), Some(4.));
    assert_eq!(state.commit(4.), Some(4.));
}

#[test]
fn centered_moments_keep_the_initial_block_origin_when_a_window_moves() {
    let prices = [1., 2., 0.3, 0.3, 0.1 + 0.2].map(Some);
    let mut percent = stream::Percentb::new(3, 2., 2.);
    let expected = techr_core::percentb(&prices, 3, 2., 2.)[4];
    percent.initialize(&prices[..4]);
    assert_eq!(percent.preview(prices[4]), expected);
    assert_eq!(percent.commit(prices[4]), expected);

    let first = [1., 1., 1.1, 1.21, 1.331, 1.6, 1.8, 2., 2.4].map(Some);
    let second = [1., 2., 3., 4., 5., 6., 7., 8., 9.].map(Some);
    let mut beta = stream::Beta::new(3);
    let expected = techr_core::beta(&first, &second, 3);
    beta.initialize(&first[..4], &second[..4]);
    for i in 4..first.len() {
        assert_eq!(beta.preview(first[i], second[i]), expected[i]);
        assert_eq!(beta.commit(first[i], second[i]), expected[i]);
    }
}

#[test]
fn oversized_lookbacks_stay_in_warmup() {
    let mut slow = stream::Stochs::new(usize::MAX, 3, 3);
    let mut fast = stream::Stochf::new(usize::MAX, 3);
    let mut coppock = stream::Coppock::new(10, 11, usize::MAX);
    assert_eq!(slow.commit(3., 1., 2.), (None, None));
    assert_eq!(fast.commit(3., 1., 2.), (None, None));
    assert_eq!(coppock.commit(2.), None);
}

#[test]
fn vwap_uses_typical_price_only_when_trading_value_is_missing() {
    let mut state = stream::Vwap::new();
    let history = state.initialize(&[Some(15.)], &[Some(6.)], &[Some(9.)], &[Some(2.)], None);
    assert_eq!(history, [Some(10.)]);
    assert_eq!(state.commit(14., 8., 11., None, None), None);
    assert_eq!(state.preview(16., 10., 13., 2., None), Some(11.5));
    assert_eq!(state.commit(16., 10., 13., 2., 30.), Some(12.5));
}

#[test]
fn regression_recovers_when_a_dominant_price_expires() {
    let prices = [1e20, 1., 2., 3., 4., 5.].map(Some);
    assert_eq!(
        stream::Linearreg::new(3).initialize(&prices),
        techr_core::linearreg(&prices, 3)
    );
    let pair = [f64::MAX, -f64::MAX].map(Some);
    assert_eq!(stream::Linearreg::new(2).initialize(&pair)[1], pair[1]);
    assert_eq!(
        stream::LinearregIntercept::new(2).initialize(&pair)[1],
        pair[0]
    );
}

#[test]
fn squeeze_momentum_preserves_the_regression_origin_after_an_outlier() {
    let mut prices: Vec<_> = (0..340).map(|i| Some(10. + (i % 7) as f64)).collect();
    prices[54] = Some(1e20);
    prices[91] = None;
    let expected = techr_core::sqzmom(&prices, &prices, &prices, 20, 2., 20, [2., 1.5, 1.]);
    let mut state = stream::Sqzmom::default();
    for (i, &x) in prices.iter().enumerate() {
        assert_eq!(
            state.commit(x, x, x),
            (expected.0[i], expected.1[i]),
            "row {i}"
        );
    }
}

#[test]
fn weighted_macd_waits_for_both_legs_before_starting_the_signal() {
    use techr_core::MaType::Wma;
    let mut state = stream::Macdext::new(2, Wma, 3, Wma, 2, Wma);
    let prices = [1., 2., 3., 5., 6.].map(Some);
    for (i, &price) in prices.iter().enumerate() {
        let (line, signal, hist) = techr_core::macdext(&prices[..=i], 2, Wma, 3, Wma, 2, Wma);
        assert_eq!(state.commit(price), (line[i], signal[i], hist[i]));
    }
}

#[test]
fn median_snapshots_expire_duplicate_prices_independently() {
    let mut state = stream::Median::new(4);
    state.initialize(&[1., 2., 2., 4.].map(Some));
    let mut fork = state.clone();
    for x in [1., 2., 5., 6.] {
        assert_eq!(state.preview(x), state.commit(x));
        fork.commit(-x);
    }
    assert_eq!(state.preview(7.), Some(5.5));
    assert_eq!(fork.preview(-7.), Some(-5.5));
}

#[test]
fn cci_preserves_batch_precision_after_a_long_flat_run() {
    let mut prices = vec![Some(100.1); 5000];
    prices[4999] = Some(150.1);
    let mut state = stream::Cci::new(5000, 9);
    assert_eq!(
        state.initialize(&prices, &prices, &prices),
        techr_core::cci(&prices, &prices, &prices, 5000, 9)
    );
}
