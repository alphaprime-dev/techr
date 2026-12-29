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
