use crate::indicators::ema::ema;

pub fn sonar(
    data: &[Option<f64>],
    period: usize,
    step: usize,
    signal_period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let sonar_line = sonar_line(data, period, step);
    let signal_line = ema(&sonar_line, signal_period);

    (sonar_line, signal_line)
}

pub fn sonar_signal(
    data: &[Option<f64>],
    period: usize,
    step: usize,
    signal_period: usize,
) -> Vec<Option<f64>> {
    let sonar_line = sonar_line(data, period, step);
    ema(&sonar_line, signal_period)
}

pub fn sonar_line(data: &[Option<f64>], period: usize, step: usize) -> Vec<Option<f64>> {
    let mut sonar_line = vec![None; data.len()];

    if period == 0 || period > data.len().saturating_sub(step) {
        return sonar_line;
    }

    let ema_values = ema(data, period);

    for i in (period + step - 1)..data.len() {
        if let (Some(current_ema), Some(previous_ema)) = (ema_values[i], ema_values[i - step]) {
            sonar_line[i] = Some(current_ema - previous_ema);
        }
    }

    sonar_line
}

pub mod stream {
    use super::super::ema::stream::Ema;
    use crate::indicators::history::History;
    #[derive(Clone)]
    pub struct Sonar {
        period: usize,
        step: usize,
        signal_period: usize,
        average: Ema,
        history: History<Option<f64>>,
        signal: Ema,
    }

    impl Default for Sonar {
        fn default() -> Self {
            Self::new(
                Self::DEFAULT_PERIOD,
                Self::DEFAULT_STEP,
                Self::DEFAULT_SIGNAL_PERIOD,
            )
        }
    }

    impl Sonar {
        pub const DEFAULT_PERIOD: usize = 9;
        pub const DEFAULT_STEP: usize = 6;
        pub const DEFAULT_SIGNAL_PERIOD: usize = 5;

        pub fn new(period: usize, step: usize, signal_period: usize) -> Self {
            Self {
                period,
                step,
                signal_period,
                average: Ema::new(period),
                history: History::new(),
                signal: Ema::new(signal_period),
            }
        }

        pub fn initialize(
            &mut self,
            value: &[Option<f64>],
        ) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
            self.reset();

            (0..value.len()).map(|i| self.commit(value[i])).unzip()
        }

        pub fn preview(&self, value: impl Into<Option<f64>>) -> (Option<f64>, Option<f64>) {
            let line = self.difference(self.average.preview(value));
            (line, self.signal.preview(line))
        }

        pub fn commit(&mut self, value: impl Into<Option<f64>>) -> (Option<f64>, Option<f64>) {
            let value = value.into();
            let current = self.average.commit(value);
            let line = self.difference(current);
            if self.step > 0 {
                if self.history.len() == self.step {
                    self.history.pop_front();
                }
                self.history.push_back(current);
            }
            (line, self.signal.commit(line))
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.period, self.step, self.signal_period);
        }
        fn difference(&self, current: Option<f64>) -> Option<f64> {
            if self.step == 0 {
                return current.map(|_| 0.);
            }
            if self.history.len() < self.step {
                return None;
            }
            Some(current? - self.history[0]?)
        }
    }
}

#[cfg(test)]
mod stream_tests {
    #[test]
    fn zero_period_and_zero_step_leave_the_line_and_signal_unavailable() {
        let data = [Some(1.), Some(2.)];
        let expected = (vec![None; 2], vec![None; 2]);
        assert_eq!(super::sonar(&data, 0, 0, 1), expected);
        assert_eq!(
            super::stream::Sonar::new(0, 0, 1).initialize(&data),
            expected
        );
    }

    #[test]
    fn preview_and_commit_match_history_across_gaps() {
        let mut values = [2., 4., 3., 0., 2., 3., 2., 4., 5., 3., 6., 4., 5., 7.].map(Some);
        values[4] = None;

        let expected = super::sonar(&values, 2, 2, 2);
        let mut state = super::stream::Sonar::new(2, 2, 2);
        assert_eq!(state.initialize(&values), expected);
        state.reset();
        for (i, &value) in values.iter().enumerate() {
            let expected = super::sonar(&values[..=i], 2, 2, 2);
            let point = (expected.0[i], expected.1[i]);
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

    /// Verifies the standard SONAR outputs against fixture data.
    #[test]
    fn test_sonar() {
        // Given
        let test_cases = vec!["005930", "TSLA"];

        // When
        for symbol in test_cases {
            let input = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let (sonar_line, signal_line) = sonar(&input, 9, 6, 5);

            let expected_sonar = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/sonar_line_{}.json",
                symbol
            ));
            let expected_signal = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/sonar_signal_{}.json",
                symbol
            ));

            // Then
            assert_eq!(
                round_vec(sonar_line, 8),
                round_vec(expected_sonar, 8),
                "SONAR line test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(signal_line, 8),
                round_vec(expected_signal, 8),
                "SONAR signal test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_sonar_with_gap_requires_valid_current_and_stepped_prior_state() {
        let input = vec![
            Some(1.0),
            Some(2.0),
            Some(3.0),
            None,
            Some(4.0),
            Some(5.0),
            Some(6.0),
        ];

        let line = sonar_line(&input, 2, 2);

        assert_eq!(
            line,
            vec![None, None, None, None, Some(1.0), None, Some(2.0)]
        );
    }

    #[test]
    fn test_sonar_signal_follows_base_ema_contract_across_gaps() {
        let input = vec![
            Some(1.0),
            Some(2.0),
            Some(3.0),
            Some(4.0),
            None,
            Some(5.0),
            Some(6.0),
            Some(7.0),
        ];

        let (line, signal) = sonar(&input, 2, 1, 2);

        assert_eq!(
            line,
            vec![
                None,
                None,
                Some(1.0),
                Some(1.0),
                None,
                None,
                Some(1.0),
                Some(1.0),
            ]
        );
        assert_eq!(
            signal,
            vec![
                None,
                None,
                None,
                Some(1.0),
                None,
                None,
                Some(1.0),
                Some(1.0),
            ]
        );
        assert_eq!(signal, ema(&line, 2));
    }
}
