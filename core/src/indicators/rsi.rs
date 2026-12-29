use crate::indicators::ema::ema;

pub fn rsi(
    data: &[Option<f64>],
    period: usize,
    signal_period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let line = rsi_line(data, period);
    let signal = ema(&line, signal_period);

    (line, signal)
}

pub fn rsi_line(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut state = stream::Rsi::new(period, 0);
    data.iter().map(|&v| state.next_line(v)).collect()
}

pub fn rsi_signal(data: &[Option<f64>], period: usize, signal_period: usize) -> Vec<Option<f64>> {
    let line = rsi_line(data, period);
    ema(&line, signal_period)
}

pub mod stream {

    use crate::indicators::ema::stream::Ema;
    use crate::indicators::Series;
    #[derive(Clone)]
    pub struct Rsi {
        period: usize,
        previous: Option<f64>,
        changes: usize,
        up: f64,
        down: f64,
        signal: Ema,
    }

    impl Default for Rsi {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD, Self::DEFAULT_SIGNAL_PERIOD)
        }
    }

    impl Rsi {
        pub const DEFAULT_PERIOD: usize = 14;
        pub const DEFAULT_SIGNAL_PERIOD: usize = 9;

        pub fn new(period: usize, signal_period: usize) -> Self {
            Self {
                period,
                previous: None,
                changes: 0,
                up: 0.,
                down: 0.,
                signal: Ema::new(signal_period),
            }
        }

        pub fn initialize(&mut self, data: &[Option<f64>]) -> (Series, Series) {
            self.reset();
            data.iter().map(|&v| self.commit(v)).unzip()
        }

        pub fn preview(&self, value: impl Into<Option<f64>>) -> (Option<f64>, Option<f64>) {
            self.clone().commit(value)
        }

        pub fn commit(&mut self, value: impl Into<Option<f64>>) -> (Option<f64>, Option<f64>) {
            let line = self.next_line(value.into());
            (line, self.signal.commit(line))
        }

        pub fn reset(&mut self) {
            self.previous = None;
            self.changes = 0;
            self.up = 0.;
            self.down = 0.;
            self.signal.reset();
        }
        pub(super) fn next_line(&mut self, value: Option<f64>) -> Option<f64> {
            if self.period <= 1 {
                return None;
            }
            let seed = self.period - 1;
            let previous = std::mem::replace(&mut self.previous, value);
            let (Some(current), Some(prev)) = (value, previous) else {
                if self.changes < seed {
                    self.changes = 0;
                    self.up = 0.;
                    self.down = 0.;
                }
                return None;
            };
            let change = current - prev;
            if self.changes < seed {
                if change > 0. {
                    self.up += change;
                } else {
                    self.down += change.abs();
                }
                self.changes += 1;
                if self.changes == seed {
                    self.up /= seed as f64;
                    self.down /= seed as f64;
                }
                return None;
            }
            self.up = (self.up * seed as f64 + change.max(0.)) / self.period as f64;
            self.down = (self.down * seed as f64 + change.min(0.).abs()) / self.period as f64;
            match (self.up, self.down) {
                (0., 0.) => None,
                (_, 0.) => Some(100.),
                (0., _) => Some(0.),
                (up, down) => Some(up / (up + down) * 100.),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn preview_preserves_rsi_seed_and_signal_across_gaps() {
        let data = [
            Some(2.),
            None,
            Some(4.),
            Some(3.),
            Some(2.),
            Some(5.),
            Some(1.),
            None,
            Some(1.),
            Some(2.),
        ];
        let (line, signal) = super::rsi(&data, 3, 2);
        let mut state = super::stream::Rsi::new(3, 2);
        for (i, &v) in data.iter().enumerate() {
            state.preview(500.);
            assert_eq!(state.preview(v), (line[i], signal[i]));
            assert_eq!(state.commit(v), (line[i], signal[i]));
        }
        assert_eq!(state.initialize(&data), (line, signal));
    }

    #[test]
    fn test_rsi() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let input = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let (result, signal) = rsi(&input, 14, 9);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/rsi_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                expected,
                "RSI test failed for symbol {}.",
                symbol
            );
            assert_eq!(signal, rsi_signal(&input, 14, 9));
        }
    }

    #[test]
    fn test_rsi_with_interior_gap_resumes_from_prior_state() {
        let aligned = vec![
            Some(1.0),
            Some(2.0),
            Some(3.0),
            Some(2.0),
            None,
            Some(4.0),
            Some(5.0),
        ];

        let result = rsi_line(&aligned, 3);

        assert_eq!(
            result,
            vec![
                None,
                None,
                None,
                Some(66.66666666666666),
                None,
                None,
                Some(77.77777777777779),
            ]
        );
    }

    #[test]
    fn test_rsi_requires_contiguous_seed_window() {
        let aligned = vec![
            Some(1.0),
            Some(2.0),
            None,
            Some(3.0),
            Some(4.0),
            Some(5.0),
            Some(4.0),
        ];

        let result = rsi_line(&aligned, 3);

        assert_eq!(
            result,
            vec![None, None, None, None, None, None, Some(66.66666666666666)]
        );
    }

    #[test]
    fn test_rsi_signal_follows_base_ema_contract() {
        let aligned = vec![
            Some(1.0),
            Some(2.0),
            Some(3.0),
            Some(2.0),
            None,
            Some(4.0),
            Some(5.0),
            Some(6.0),
        ];

        let line = rsi_line(&aligned, 3);
        let signal = rsi_signal(&aligned, 3, 2);
        let (composite_line, composite_signal) = rsi(&aligned, 3, 2);

        assert_eq!(signal, ema(&line, 2));
        assert_eq!(composite_line, line);
        assert_eq!(composite_signal, signal);
    }
}
