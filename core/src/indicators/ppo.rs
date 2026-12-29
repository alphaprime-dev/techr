use super::Series;
use crate::indicators::ema::ema;

pub fn ppo(
    data: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> (Series, Series, Series) {
    let ppo_line = ppo_line(data, fast_period, slow_period);
    let signal_line = ema(&ppo_line, signal_period);
    let histogram = ppo_line
        .iter()
        .zip(signal_line.iter())
        .map(|(&ppo, &signal)| match (ppo, signal) {
            (Some(p), Some(s)) => Some(p - s),
            _ => None,
        })
        .collect();

    (ppo_line, signal_line, histogram)
}

pub fn ppo_histogram(
    data: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Vec<Option<f64>> {
    let ppo_line = ppo_line(data, fast_period, slow_period);
    let signal_line = ema(&ppo_line, signal_period);
    ppo_line
        .iter()
        .zip(signal_line.iter())
        .map(|(&ppo, &signal)| match (ppo, signal) {
            (Some(p), Some(s)) => Some(p - s),
            _ => None,
        })
        .collect()
}

pub fn ppo_signal(
    data: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Vec<Option<f64>> {
    let ppo_line = ppo_line(data, fast_period, slow_period);
    ema(&ppo_line, signal_period)
}

pub fn ppo_line(data: &[Option<f64>], fast_period: usize, slow_period: usize) -> Vec<Option<f64>> {
    let mut ppo_line = vec![None; data.len()];

    if data.len() < slow_period || fast_period > slow_period || fast_period == 0 {
        return ppo_line;
    }

    let fast_ema = ema(data, fast_period);
    let slow_ema = ema(data, slow_period);

    for i in (slow_period - 1)..data.len() {
        if let (Some(fast), Some(slow)) = (fast_ema[i], slow_ema[i]) {
            ppo_line[i] = percentage(fast, slow);
        }
    }

    ppo_line
}

fn percentage(fast: f64, slow: f64) -> Option<f64> {
    (slow != 0.).then(|| (fast - slow) * 100. / slow)
}

pub mod stream {
    use super::super::ema::stream::Ema;
    use super::Series;
    #[derive(Clone)]
    pub struct Ppo {
        fast_period: usize,
        slow_period: usize,
        signal_period: usize,
        fast: Ema,
        slow: Ema,
        signal: Ema,
    }

    impl Default for Ppo {
        fn default() -> Self {
            Self::new(
                Self::DEFAULT_FAST_PERIOD,
                Self::DEFAULT_SLOW_PERIOD,
                Self::DEFAULT_SIGNAL_PERIOD,
            )
        }
    }

    impl Ppo {
        pub const DEFAULT_FAST_PERIOD: usize = 12;
        pub const DEFAULT_SLOW_PERIOD: usize = 26;
        pub const DEFAULT_SIGNAL_PERIOD: usize = 9;

        pub fn new(fast_period: usize, slow_period: usize, signal_period: usize) -> Self {
            Self {
                fast_period,
                slow_period,
                signal_period,
                fast: Ema::new(fast_period),
                slow: Ema::new(slow_period),
                signal: Ema::new(signal_period),
            }
        }

        pub fn initialize(&mut self, value: &[Option<f64>]) -> (Series, Series, Series) {
            self.reset();

            let mut line = Vec::with_capacity(value.len());
            let mut signal = Vec::with_capacity(value.len());
            let mut histogram = Vec::with_capacity(value.len());
            for &row in value {
                let (p, s, h) = self.commit(row);
                line.push(p);
                signal.push(s);
                histogram.push(h);
            }
            (line, signal, histogram)
        }

        pub fn preview(
            &self,
            value: impl Into<Option<f64>>,
        ) -> (Option<f64>, Option<f64>, Option<f64>) {
            self.clone().commit(value)
        }

        pub fn commit(
            &mut self,
            value: impl Into<Option<f64>>,
        ) -> (Option<f64>, Option<f64>, Option<f64>) {
            let value = value.into();
            if self.fast_period > self.slow_period {
                return (None, None, None);
            }
            let fast = self.fast.commit(value);
            let slow = self.slow.commit(value);
            let line = fast
                .zip(slow)
                .and_then(|(fast, slow)| super::percentage(fast, slow));
            let signal = self.signal.commit(line);
            (line, signal, line.zip(signal).map(|(p, s)| p - s))
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.fast_period, self.slow_period, self.signal_period);
        }
    }
}

#[cfg(test)]
mod stream_tests {
    #[test]
    fn preview_and_commit_match_history_across_gaps() {
        let mut values = [2., 4., 3., 0., 2., 3., 2., 4., 5., 3., 6., 4., 5., 7.].map(Some);
        values[4] = None;

        let expected = super::ppo(&values, 2, 3, 2);
        let mut state = super::stream::Ppo::new(2, 3, 2);
        assert_eq!(state.initialize(&values), expected);
        state.reset();
        for (i, &value) in values.iter().enumerate() {
            let expected = super::ppo(&values[..=i], 2, 3, 2);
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

    /// Verifies the standard PPO output against fixture data.
    #[test]
    fn test_ppo() {
        // Given
        let test_cases = vec!["005930", "TSLA"];

        // When
        for symbol in test_cases {
            let input = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let (ppo_line, signal_line, histogram) = ppo(&input, 12, 26, 9);

            let expected_ppo = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/ppo_line_{}.json",
                symbol
            ));
            let expected_signal = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/ppo_signal_{}.json",
                symbol
            ));
            let expected_histogram = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/ppo_histogram_{}.json",
                symbol
            ));

            // Then
            assert_eq!(
                round_vec(ppo_line, 8),
                round_vec(expected_ppo, 8),
                "PPO line test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(signal_line, 8),
                round_vec(expected_signal, 8),
                "PPO signal test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(histogram, 8),
                round_vec(expected_histogram, 8),
                "PPO histogram test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_ppo_signal_follows_base_ema_contract_across_gaps() {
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

        let (line, signal, histogram) = ppo(&input, 2, 3, 2);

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
