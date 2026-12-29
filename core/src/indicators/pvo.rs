use super::Series;
use crate::indicators::ema::ema;

pub fn pvo(
    data: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> (Series, Series, Series) {
    let pvo_line = pvo_line(data, fast_period, slow_period);
    let signal_line = ema(&pvo_line, signal_period);
    let histogram = pvo_line
        .iter()
        .zip(signal_line.iter())
        .map(|(&pvo, &signal)| match (pvo, signal) {
            (Some(p), Some(s)) => Some(p - s),
            _ => None,
        })
        .collect();

    (pvo_line, signal_line, histogram)
}

pub fn pvo_histogram(
    data: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Vec<Option<f64>> {
    let pvo_line = pvo_line(data, fast_period, slow_period);
    let signal_line = ema(&pvo_line, signal_period);
    pvo_line
        .iter()
        .zip(signal_line.iter())
        .map(|(&pvo, &signal)| match (pvo, signal) {
            (Some(p), Some(s)) => Some(p - s),
            _ => None,
        })
        .collect()
}

pub fn pvo_signal(
    data: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Vec<Option<f64>> {
    let pvo_line = pvo_line(data, fast_period, slow_period);
    ema(&pvo_line, signal_period)
}

pub fn pvo_line(data: &[Option<f64>], fast_period: usize, slow_period: usize) -> Vec<Option<f64>> {
    super::ppo::ppo_line(data, fast_period, slow_period)
}

pub mod stream {
    pub use super::super::ppo::stream::Ppo as Pvo;
}
#[cfg(test)]
mod stream_tests {
    #[test]
    fn preview_and_commit_match_history_across_gaps() {
        let mut values = [2., 4., 3., 0., 2., 3., 2., 4., 5., 3., 6., 4., 5., 7.].map(Some);
        values[4] = None;

        let expected = super::pvo(&values, 2, 3, 2);
        let mut state = super::stream::Pvo::new(2, 3, 2);
        assert_eq!(state.initialize(&values), expected);
        state.reset();
        for (i, &value) in values.iter().enumerate() {
            let expected = super::pvo(&values[..=i], 2, 3, 2);
            let point = (expected.0[i], expected.1[i], expected.2[i]);
            assert_eq!(state.preview(value), point);
            assert_eq!(state.commit(value), point);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    /// Verifies the standard PVO output against fixture data.
    #[test]
    fn test_pvo() {
        // Given
        let test_cases = vec!["005930", "TSLA"];

        // When
        for symbol in test_cases {
            let input = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let (pvo_line, signal_line, histogram) = pvo(&input, 12, 26, 9);

            let expected_pvo = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/pvo_line_{}.json",
                symbol
            ));
            let expected_signal = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/pvo_signal_{}.json",
                symbol
            ));
            let expected_histogram = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/pvo_histogram_{}.json",
                symbol
            ));

            // Then
            assert_eq!(
                round_vec(pvo_line, 8),
                round_vec(expected_pvo, 8),
                "PVO line test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(signal_line, 8),
                round_vec(expected_signal, 8),
                "PVO signal test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(histogram, 8),
                round_vec(expected_histogram, 8),
                "PVO histogram test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_pvo_signal_follows_base_ema_contract_across_gaps() {
        let input = vec![
            Some(10.0),
            Some(11.0),
            Some(12.0),
            Some(13.0),
            None,
            Some(14.0),
            Some(15.0),
            Some(16.0),
        ];

        let (line, signal, histogram) = pvo(&input, 2, 3, 2);

        assert!(line[3].is_some());
        assert_eq!(line[4], None);
        assert!(line[5].is_some());
        assert!(line[6].is_some());

        assert!(signal[3].is_some());
        assert_eq!(signal[4], None);
        assert_eq!(signal, ema(&line, 2));
        assert_eq!(
            round_vec(signal.clone(), 8),
            round_vec(
                vec![
                    None,
                    None,
                    None,
                    Some(4.356060606060606),
                    None,
                    Some(4.016122766122766),
                    Some(3.7196599696599697),
                    Some(3.4621088787755454),
                ],
                8,
            )
        );

        assert!(histogram[3].is_some());
        assert_eq!(histogram[4], None);
        assert_eq!(
            round_vec(histogram, 8),
            round_vec(
                vec![
                    None,
                    None,
                    None,
                    Some(-0.189393939393939),
                    None,
                    Some(-0.16996891996891972),
                    Some(-0.14823139823139803),
                    Some(-0.12877554544221196),
                ],
                8,
            )
        );
    }
}
