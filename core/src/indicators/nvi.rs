use crate::indicators::ema::ema;

pub fn nvi(
    closes: &[Option<f64>],
    volumes: &[Option<f64>],
    signal_period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let nvi_line = nvi_line(closes, volumes);
    let signal = ema(&nvi_line, signal_period);

    (nvi_line, signal)
}

pub fn nvi_signal(
    closes: &[Option<f64>],
    volumes: &[Option<f64>],
    signal_period: usize,
) -> Vec<Option<f64>> {
    let nvi_line = nvi_line(closes, volumes);
    ema(&nvi_line, signal_period)
}

pub fn nvi_line(closes: &[Option<f64>], volumes: &[Option<f64>]) -> Vec<Option<f64>> {
    if closes.len() < 2 || closes.len() != volumes.len() {
        return vec![None; closes.len()];
    }
    let mut index = VolumeIndex::default();
    closes
        .iter()
        .zip(volumes)
        .map(|(&c, &v)| index.next(c, v, std::cmp::Ordering::Less))
        .collect()
}

#[derive(Clone, Default)]
pub(super) struct VolumeIndex {
    previous: Option<(Option<f64>, Option<f64>)>,
    value: Option<f64>,
}

impl VolumeIndex {
    pub(super) fn is_empty(&self) -> bool {
        self.previous.is_none()
    }

    pub(super) fn next(
        &mut self,
        close: Option<f64>,
        volume: Option<f64>,
        direction: std::cmp::Ordering,
    ) -> Option<f64> {
        let previous = self.previous.replace((close, volume));
        let (close, volume) = (close?, volume?);
        let Some((price, previous_volume)) = previous else {
            self.value = Some(1000.);
            return self.value;
        };
        let (price, previous_volume) = (price?, previous_volume?);
        if volume.partial_cmp(&previous_volume) == Some(direction) {
            if price == 0. {
                return None;
            }
            self.value = Some(self.value? + (close - price) * 100. / price);
        }
        self.value
    }
}

pub mod stream {
    use super::super::ema::stream::Ema;
    use super::VolumeIndex;
    #[derive(Clone)]
    pub struct Nvi {
        signal_period: usize,
        index: VolumeIndex,
        signal: Ema,
    }

    impl Default for Nvi {
        fn default() -> Self {
            Self::new(Self::DEFAULT_SIGNAL_PERIOD)
        }
    }

    impl Nvi {
        pub const DEFAULT_SIGNAL_PERIOD: usize = 255;

        pub fn new(signal_period: usize) -> Self {
            Self {
                signal_period,
                index: VolumeIndex::default(),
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
                .map(|i| self.advance(close[i], volume[i], close.len() == 1))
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
            self.advance(close.into(), volume.into(), self.index.is_empty())
        }

        fn advance(
            &mut self,
            close: Option<f64>,
            volume: Option<f64>,
            single_row: bool,
        ) -> (Option<f64>, Option<f64>) {
            let line = self.index.next(close, volume, std::cmp::Ordering::Less);
            let signal = self.signal.commit(line);
            // A one-row batch hides both seeds until a second bar arrives.
            if single_row {
                (None, None)
            } else {
                (line, signal)
            }
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.signal_period);
        }
    }
}

#[cfg(test)]
mod stream_tests {
    #[test]
    fn one_bar_history_seeds_the_next_index_and_signal() {
        let close = [Some(10.), Some(12.)];
        let volume = [Some(100.), Some(80.)];
        let mut state = super::stream::Nvi::new(2);
        assert_eq!(state.commit(close[0], volume[0]), (None, None));
        assert_eq!(
            state.commit(close[1], volume[1]),
            (Some(1020.), Some(1010.))
        );
        assert_eq!(
            state.initialize(&close[..1], &volume[..1]),
            (vec![None], vec![None])
        );
        assert_eq!(
            state.commit(close[1], volume[1]),
            (Some(1020.), Some(1010.))
        );
    }

    #[test]
    fn preview_and_commit_match_history_across_gaps() {
        let mut values = [2., 4., 3., 0., 2., 3., 2., 4., 5., 3., 6., 4., 5., 7.].map(Some);
        values[4] = None;
        let low = values.map(|x| x.map(|v| v * 0.5));

        let expected = super::nvi(&values, &low, 2);
        let mut state = super::stream::Nvi::new(2);
        assert_eq!(state.initialize(&values, &low), expected);
        state.reset();
        for i in 0..values.len() {
            let expected = super::nvi(&values[..=i], &low[..=i], 2);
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

    #[test]
    fn test_nvi() {
        // Given
        let test_cases = vec!["005930", "TSLA"];

        // When
        for symbol in test_cases {
            let closes = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let volumes = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();

            let (nvi, signal) = nvi(&closes, &volumes, 255);

            let expected_nvi = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/nvi_line_{}.json",
                symbol
            ));
            let expected_signal = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/nvi_signal_{}.json",
                symbol
            ));

            // Then
            assert_eq!(
                round_vec(nvi, 8),
                round_vec(expected_nvi, 8),
                "NVI line test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(signal, 8),
                round_vec(expected_signal, 8),
                "NVI signal test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_nvi_with_gap_requires_valid_predecessor_to_resume() {
        let closes = vec![Some(10.0), Some(12.0), None, Some(15.0), Some(18.0)];
        let volumes = vec![Some(100.0), Some(80.0), Some(90.0), Some(70.0), Some(60.0)];

        let result = nvi_line(&closes, &volumes);

        assert_eq!(
            result,
            vec![Some(1000.0), Some(1020.0), None, None, Some(1040.0)]
        );
    }

    #[test]
    fn test_nvi_signal_follows_base_ema_contract_across_gaps() {
        let closes = vec![
            Some(10.0),
            Some(12.0),
            None,
            Some(15.0),
            Some(18.0),
            Some(27.0),
        ];
        let volumes = vec![
            Some(100.0),
            Some(80.0),
            Some(90.0),
            Some(70.0),
            Some(60.0),
            Some(50.0),
        ];

        let (line, signal) = nvi(&closes, &volumes, 2);

        assert_eq!(
            line,
            vec![
                Some(1000.0),
                Some(1020.0),
                None,
                None,
                Some(1040.0),
                Some(1090.0),
            ]
        );
        assert_eq!(signal, ema(&line, 2));
        assert_eq!(
            round_vec(signal, 8),
            round_vec(
                vec![None, Some(1010.0), None, None, Some(1030.0), Some(1070.0),],
                8,
            )
        );
    }
}
