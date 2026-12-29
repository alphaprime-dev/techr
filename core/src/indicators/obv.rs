use crate::indicators::ema::ema;

pub fn obv(
    data: &[Option<f64>],
    volumes: &[Option<f64>],
    signal_period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let obv_line = obv_line(data, volumes);
    let obv_signal = ema(&obv_line, signal_period);

    (obv_line, obv_signal)
}

pub fn obv_signal(
    data: &[Option<f64>],
    volumes: &[Option<f64>],
    signal_period: usize,
) -> Vec<Option<f64>> {
    let obv_line = obv_line(data, volumes);
    ema(&obv_line, signal_period)
}

pub fn obv_line(data: &[Option<f64>], volumes: &[Option<f64>]) -> Vec<Option<f64>> {
    if data.len() != volumes.len() {
        return vec![None; data.len()];
    }
    let mut state = stream::Obv::default();
    data.iter()
        .zip(volumes)
        .map(|(&c, &v)| state.next_line(c, v))
        .collect()
}

pub mod stream {
    use super::super::ema::stream::Ema;
    #[derive(Clone)]
    pub struct Obv {
        signal_period: usize,
        started: bool,
        previous: Option<f64>,
        total: Option<f64>,
        signal: Ema,
    }

    impl Default for Obv {
        fn default() -> Self {
            Self::new(Self::DEFAULT_SIGNAL_PERIOD)
        }
    }

    impl Obv {
        pub const DEFAULT_SIGNAL_PERIOD: usize = 9;

        pub fn new(signal_period: usize) -> Self {
            Self {
                signal_period,
                started: false,
                previous: None,
                total: None,
                signal: Ema::new(signal_period),
            }
        }

        pub fn initialize(
            &mut self,
            close: &[Option<f64>],
            volume: &[Option<f64>],
        ) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
            self.reset();
            if volume.len() != close.len() {
                return (vec![None; close.len()], vec![None; close.len()]);
            }

            (0..close.len())
                .map(|i| self.commit(close[i], volume[i]))
                .unzip()
        }

        pub fn preview(
            &self,
            close: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
        ) -> (Option<f64>, Option<f64>) {
            self.clone().commit(close, volume)
        }

        pub fn commit(
            &mut self,
            close: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
        ) -> (Option<f64>, Option<f64>) {
            let close = close.into();
            let volume = volume.into();
            let line = self.next_line(close, volume);
            (line, self.signal.commit(line))
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.signal_period);
        }
        pub(super) fn next_line(&mut self, close: Option<f64>, volume: Option<f64>) -> Option<f64> {
            let previous = std::mem::replace(&mut self.previous, close);
            if !self.started {
                self.started = true;
                self.total = close.and(volume);
                return self.total;
            }
            let (previous, close, volume) = (previous?, close?, volume?);
            let change = if close > previous {
                volume
            } else if close < previous {
                -volume
            } else {
                0.
            };
            self.total = Some(self.total? + change);
            self.total
        }
    }
}

#[cfg(test)]
mod stream_tests {
    #[test]
    fn preview_and_commit_match_history_across_gaps() {
        let mut values = [2., 4., 3., 0., 2., 3., 2., 4., 5., 3., 6., 4., 5., 7.].map(Some);
        values[4] = None;
        let low = values.map(|x| x.map(|v| v * 0.5));

        let expected = super::obv(&values, &low, 2);
        let mut state = super::stream::Obv::new(2);
        assert_eq!(state.initialize(&values, &low), expected);
        state.reset();
        for i in 0..values.len() {
            let expected = super::obv(&values[..=i], &low[..=i], 2);
            let point = (expected.0[i], expected.1[i]);
            assert_eq!(state.preview(values[i], low[i]), point);
            assert_eq!(state.commit(values[i], low[i]), point);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    /// Verifies the standard OBV outputs against fixture data.
    #[test]
    fn test_obv() {
        // Given
        let test_cases = vec!["005930", "TSLA"];

        // When
        for symbol in test_cases {
            let close = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let volume = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();

            let (line, signal) = obv(&close, &volume, 9);
            let expected_line = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/obv_line_{}.json",
                symbol
            ));
            let expected_signal = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/obv_signal_{}.json",
                symbol
            ));

            // Then
            assert_eq!(
                round_vec(line, 4),
                round_vec(expected_line, 4),
                "OBV test failed for symbol {}.",
                symbol
            );

            assert_eq!(
                round_vec(signal, 4),
                round_vec(expected_signal, 4),
                "OBV test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_obv_with_gap_preserves_state_until_valid_predecessor_returns() {
        let closes = vec![Some(10.0), Some(11.0), None, Some(13.0), Some(12.0)];
        let volumes = vec![Some(100.0), Some(50.0), Some(40.0), Some(30.0), Some(20.0)];

        let result = obv_line(&closes, &volumes);

        assert_eq!(
            result,
            vec![Some(100.0), Some(150.0), None, None, Some(130.0)]
        );
    }

    #[test]
    fn test_obv_signal_follows_base_ema_contract_across_gaps() {
        let closes = vec![
            Some(10.0),
            Some(11.0),
            None,
            Some(13.0),
            Some(12.0),
            Some(14.0),
        ];
        let volumes = vec![
            Some(100.0),
            Some(50.0),
            Some(40.0),
            Some(30.0),
            Some(20.0),
            Some(10.0),
        ];

        let (line, signal) = obv(&closes, &volumes, 2);

        assert_eq!(
            line,
            vec![
                Some(100.0),
                Some(150.0),
                None,
                None,
                Some(130.0),
                Some(140.0)
            ]
        );
        assert_eq!(signal, ema(&line, 2));
        assert_eq!(
            round_vec(signal, 8),
            round_vec(
                vec![
                    None,
                    Some(125.0),
                    None,
                    None,
                    Some(128.33333333333334),
                    Some(136.11111111111111),
                ],
                8,
            )
        );
    }
}
