use techr_core::{cci, stochs, stream};

#[test]
fn previews_leave_history_unchanged_and_reinitializing_replaces_prior_bars() {
    let mut state = stream::Cci::new(3, 2);
    let prices = [1., 2., 4., 3., 9.].map(Some);
    let prior = &prices[..4];
    let (line, signal) = cci(&prices, &prices, &prices, 3, 2);
    state.commit(500., 400., 450.);
    state.initialize(prior, prior, prior);
    state.preview(None, None, None);
    let expected = (line[4], signal[4]);
    assert_eq!(state.preview(9., 9., 9.), expected);
    assert_eq!(state.commit(9., 9., 9.), expected);
    state.reset();
    assert_eq!(state.commit(9., 9., 9.), (None, None));
}

#[test]
fn slow_stochastic_recovers_after_a_gap_and_discards_expired_bars() {
    let mut state = stream::Stochs::new(5, 3, 3);
    let mut close: Vec<_> = (0..80).map(|i| Some((i % 7) as f64)).collect();
    close[33] = None;
    let (k, d) = stochs(&close, &close, &close, 5, 3, 3);
    for (i, &price) in close.iter().enumerate() {
        let (a, b) = state.commit(price, price, price);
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
