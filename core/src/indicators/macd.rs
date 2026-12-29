use super::Series;
use crate::indicators::ema::ema;

pub fn macd(
    data: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> (Series, Series, Series) {
    let macd_line = macd_line(data, fast_period, slow_period);
    let signal_line = macd_signal_from_line(&macd_line, fast_period, slow_period, signal_period);
    let histogram = macd_line
        .iter()
        .zip(signal_line.iter())
        .map(|(&macd, &signal)| match (macd, signal) {
            (Some(m), Some(s)) => Some(m - s),
            _ => None,
        })
        .collect();

    (macd_line, signal_line, histogram)
}

pub fn macd_histogram(
    data: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Vec<Option<f64>> {
    let macd_line = macd_line(data, fast_period, slow_period);
    let signal_line = macd_signal_from_line(&macd_line, fast_period, slow_period, signal_period);

    macd_line
        .iter()
        .zip(signal_line.iter())
        .map(|(&macd, &signal)| match (macd, signal) {
            (Some(m), Some(s)) => Some(m - s),
            _ => None,
        })
        .collect()
}

pub fn macd_signal(
    data: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Vec<Option<f64>> {
    let macd_line = macd_line(data, fast_period, slow_period);
    macd_signal_from_line(&macd_line, fast_period, slow_period, signal_period)
}

fn macd_signal_from_line(
    line: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Vec<Option<f64>> {
    if fast_period == slow_period {
        return vec![None; line.len()];
    }
    ema(line, signal_period)
}

pub fn macd_line(data: &[Option<f64>], fast_period: usize, slow_period: usize) -> Vec<Option<f64>> {
    let mut macd_line = vec![None; data.len()];

    if data.len() < slow_period || fast_period > slow_period || fast_period == 0 {
        return macd_line;
    }

    if fast_period == slow_period {
        return data.iter().map(|value| value.map(|_| 0.0)).collect();
    }

    let fast_ema = ema(data, fast_period);
    let slow_ema = ema(data, slow_period);

    for i in (slow_period - 1)..data.len() {
        if let (Some(fast), Some(slow)) = (fast_ema[i], slow_ema[i]) {
            macd_line[i] = Some(fast - slow);
        }
    }

    macd_line
}

pub mod stream {

    use super::Series;
    use crate::indicators::ema::stream::Ema;
    #[derive(Clone)]
    pub struct Macd {
        fast: Ema,
        slow: Ema,
        signal: Ema,
        fast_period: usize,
        slow_period: usize,
        seen: usize,
    }

    impl Default for Macd {
        fn default() -> Self {
            Self::new(
                Self::DEFAULT_FAST_PERIOD,
                Self::DEFAULT_SLOW_PERIOD,
                Self::DEFAULT_SIGNAL_PERIOD,
            )
        }
    }

    impl Macd {
        pub const DEFAULT_FAST_PERIOD: usize = 12;
        pub const DEFAULT_SLOW_PERIOD: usize = 26;
        pub const DEFAULT_SIGNAL_PERIOD: usize = 9;

        pub fn new(fast_period: usize, slow_period: usize, signal_period: usize) -> Self {
            Self {
                fast: Ema::new(fast_period),
                slow: Ema::new(slow_period),
                signal: Ema::new(signal_period),
                fast_period,
                slow_period,
                seen: 0,
            }
        }

        pub fn initialize(&mut self, data: &[Option<f64>]) -> (Series, Series, Series) {
            self.reset();
            // Equal-period MACD fills the warmup with zeros once enough bars exist.
            if self.fast_period == self.slow_period {
                self.seen = data.len();
                return super::macd(data, self.fast_period, self.slow_period, 0);
            }
            let mut lines = Vec::with_capacity(data.len());
            let mut signals = Vec::with_capacity(data.len());
            let mut histograms = Vec::with_capacity(data.len());
            for &value in data {
                let (line, signal, histogram) = self.commit(value);
                lines.push(line);
                signals.push(signal);
                histograms.push(histogram);
            }
            (lines, signals, histograms)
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
            if self.fast_period == 0 || self.fast_period > self.slow_period {
                return (None, None, None);
            }
            let value = value.into();
            if self.fast_period == self.slow_period {
                self.seen = self.seen.saturating_add(1);
                return (
                    value.filter(|_| self.seen >= self.slow_period).map(|_| 0.),
                    None,
                    None,
                );
            }
            let line = self
                .fast
                .commit(value)
                .zip(self.slow.commit(value))
                .map(|(f, s)| f - s);
            let signal = self.signal.commit(line);
            (line, signal, line.zip(signal).map(|(v, s)| v - s))
        }

        pub fn reset(&mut self) {
            self.seen = 0;
            self.fast.reset();
            self.slow.reset();
            self.signal.reset();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn stream_resumes_macd_from_history_and_keeps_signal_across_previews() {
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
        for fast in [0, 2, 3, 4] {
            let mut state = super::stream::Macd::new(fast, 3, 2);
            assert_eq!(
                state.initialize(&data[..4]),
                super::macd(&data[..4], fast, 3, 2)
            );
            let (line, signal, hist) = super::macd(&data, fast, 3, 2);
            for (i, &v) in data.iter().enumerate().skip(4) {
                state.preview(500.);
                assert_eq!(state.preview(v), (line[i], signal[i], hist[i]));
                assert_eq!(state.commit(v), (line[i], signal[i], hist[i]));
            }
        }
    }

    /// Verifies the standard MACD outputs against fixture data.
    #[test]
    fn test_macd() {
        // Given
        let test_cases = vec!["005930", "TSLA"];

        // When
        for symbol in test_cases {
            let input = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let (macd_line, signal_line, histogram) = macd(&input, 12, 26, 9);

            let expected_macd = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/macd_line_{}.json",
                symbol
            ));
            let expected_signal = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/macd_signal_{}.json",
                symbol
            ));
            let expected_histogram = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/macd_histogram_{}.json",
                symbol
            ));

            // Then
            assert_eq!(
                round_vec(macd_line, 8),
                round_vec(expected_macd, 8),
                "MACD line test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(signal_line, 8),
                round_vec(expected_signal, 8),
                "MACD signal test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(histogram, 8),
                round_vec(expected_histogram, 8),
                "MACD histogram test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_macd_signal_follows_base_ema_contract_across_gaps() {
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

        let (line, signal, histogram) = macd(&input, 2, 3, 2);

        assert_eq!(
            line,
            vec![
                None,
                None,
                Some(0.5),
                Some(0.5),
                None,
                Some(0.5),
                Some(0.5),
                Some(0.5),
            ]
        );
        assert_eq!(
            signal,
            vec![
                None,
                None,
                None,
                Some(0.5),
                None,
                Some(0.5),
                Some(0.5),
                Some(0.5),
            ]
        );
        assert_eq!(signal, ema(&line, 2));
        assert_eq!(
            histogram,
            vec![
                None,
                None,
                None,
                Some(0.0),
                None,
                Some(0.0),
                Some(0.0),
                Some(0.0),
            ]
        );
    }
}
