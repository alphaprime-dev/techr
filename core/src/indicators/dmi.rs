pub fn dmi(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    stream::Dmi::new(period).initialize(highs, lows, closes)
}

pub fn dmi_plus(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    dmi_side::<true>(highs, lows, closes, period)
}

pub fn dmi_minus(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    dmi_side::<false>(highs, lows, closes, period)
}

fn dmi_side<const PLUS: bool>(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    if highs.len() != lows.len() || highs.len() != closes.len() {
        return vec![None; highs.len()];
    }
    let mut state = stream::Dmi::new(period);
    (0..highs.len())
        .map(|i| {
            let (p, m) = state.commit(highs[i], lows[i], closes[i]);
            if PLUS {
                p
            } else {
                m
            }
        })
        .collect()
}

pub mod stream {

    #[derive(Clone)]
    pub struct Dmi {
        period: usize,
        previous: Option<(f64, f64, f64)>,
        count: usize,
        totals: [f64; 3],
    }

    impl Default for Dmi {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Dmi {
        pub const DEFAULT_PERIOD: usize = 14;

        pub fn new(period: usize) -> Self {
            Self {
                period,
                previous: None,
                count: 0,
                totals: [0.; 3],
            }
        }

        pub fn initialize(
            &mut self,
            highs: &[Option<f64>],
            lows: &[Option<f64>],
            closes: &[Option<f64>],
        ) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
            self.reset();
            if highs.len() != lows.len() || highs.len() != closes.len() {
                return (vec![None; highs.len()], vec![None; highs.len()]);
            }
            (0..highs.len())
                .map(|i| self.commit(highs[i], lows[i], closes[i]))
                .unzip()
        }

        pub fn preview(
            &self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
        ) -> (Option<f64>, Option<f64>) {
            self.clone().commit(high, low, close)
        }

        pub fn commit(
            &mut self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
        ) -> (Option<f64>, Option<f64>) {
            let high = high.into();
            let low = low.into();
            let close = close.into();

            let prev = self.previous;
            self.previous = high.zip(low).zip(close).map(|((h, l), c)| (h, l, c));
            let (Some((ph, pl, pc)), Some(h), Some(l)) = (prev, high, low) else {
                if self.count < self.period {
                    self.count = 0;
                    self.totals = [0.; 3];
                }
                return (None, None);
            };
            if self.period == 0 {
                return (None, None);
            }
            let up = (h - ph).max(0.);
            let down = (pl - l).max(0.);
            let changes = [
                if up > down { up } else { 0. },
                if down > up { down } else { 0. },
                h.max(pc) - l.min(pc),
            ];
            self.count += 1;
            for (sum, value) in self.totals.iter_mut().zip(changes) {
                if self.count >= self.period {
                    *sum -= *sum / self.period as f64;
                }
                *sum += value;
            }
            let [plus, minus, tr] = self.totals;
            if self.count < self.period || tr == 0. {
                return (None, None);
            }
            (Some(plus / tr * 100.), Some(minus / tr * 100.))
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.period);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_dmi() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let highs = testutils::load_data(&format!("../data/{}.json", symbol), "h")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let lows = testutils::load_data(&format!("../data/{}.json", symbol), "l")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let closes = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let (plus_di, minus_di) = dmi(&highs, &lows, &closes, 14);

            let expected_plus_di = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/dmi_plus_{}.json",
                symbol
            ));
            let expected_minus_di = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/dmi_minus_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(plus_di, 8),
                round_vec(expected_plus_di, 8),
                "DMI +DI test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(minus_di, 8),
                round_vec(expected_minus_di, 8),
                "DMI -DI test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_dmi_with_gap_requires_valid_predecessor_and_resumes() {
        let highs = vec![
            Some(10.0),
            Some(12.0),
            Some(14.0),
            None,
            Some(15.0),
            Some(16.0),
            Some(18.0),
        ];
        let lows = vec![
            Some(8.0),
            Some(9.0),
            Some(11.0),
            None,
            Some(13.0),
            Some(14.0),
            Some(15.0),
        ];
        let closes = vec![
            Some(9.0),
            Some(11.0),
            Some(13.0),
            None,
            Some(14.0),
            Some(15.0),
            Some(17.0),
        ];

        let (plus_di, minus_di) = dmi(&highs, &lows, &closes, 2);

        assert_eq!(
            plus_di,
            vec![
                None,
                None,
                Some(66.66666666666666),
                None,
                None,
                Some(58.82352941176471),
                Some(63.41463414634146),
            ]
        );
        assert_eq!(
            minus_di,
            vec![None, None, Some(0.0), None, None, Some(0.0), Some(0.0)]
        );
    }

    #[test]
    fn test_dmi_requires_contiguous_seed_window() {
        let highs = vec![
            Some(10.0),
            Some(12.0),
            None,
            Some(13.0),
            Some(14.0),
            Some(15.0),
        ];
        let lows = vec![
            Some(8.0),
            Some(9.0),
            None,
            Some(11.0),
            Some(12.0),
            Some(13.0),
        ];
        let closes = vec![
            Some(9.0),
            Some(11.0),
            None,
            Some(12.0),
            Some(13.0),
            Some(14.0),
        ];

        let (plus_di, minus_di) = dmi(&highs, &lows, &closes, 2);

        assert_eq!(plus_di, vec![None, None, None, None, None, Some(50.0)]);
        assert_eq!(minus_di, vec![None, None, None, None, None, Some(0.0)]);
    }

    #[test]
    fn test_dmi_non_synchronous_predecessor_gap_does_not_advance_tr_state() {
        let highs = vec![
            Some(10.0),
            None,
            Some(13.0),
            Some(14.0),
            Some(15.0),
            Some(16.0),
        ];
        let lows = vec![
            Some(8.0),
            None,
            Some(11.0),
            Some(12.0),
            Some(13.0),
            Some(14.0),
        ];
        let closes = vec![
            Some(9.0),
            Some(11.0),
            Some(12.0),
            Some(13.0),
            Some(14.0),
            Some(15.0),
        ];

        let (plus_di, minus_di) = dmi(&highs, &lows, &closes, 2);

        assert_eq!(
            plus_di,
            vec![None, None, None, None, Some(50.0), Some(50.0),]
        );
        assert_eq!(minus_di, vec![None, None, None, None, Some(0.0), Some(0.0)]);
    }

    #[test]
    fn test_dmi_length_mismatch_fails_closed() {
        let highs = vec![Some(10.0), Some(12.0), Some(14.0)];
        let lows = vec![Some(8.0), Some(9.0)];
        let closes = vec![Some(9.0), Some(11.0), Some(13.0)];

        let (plus_di, minus_di) = dmi(&highs, &lows, &closes, 2);

        assert_eq!(plus_di, vec![None, None, None]);
        assert_eq!(minus_di, vec![None, None, None]);
    }
}
