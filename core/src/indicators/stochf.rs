use crate::utils::{for_each_valid_window, for_each_valid_window_sum, rolling_max_min};

pub fn stochf_percent_k(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    fastk_period: usize,
) -> Vec<Option<f64>> {
    let len = closes.len();
    let mut percent_k = vec![None; len];

    if len != highs.len() || len != lows.len() || len < fastk_period || fastk_period == 0 {
        return percent_k;
    }

    let (rolling_highs, rolling_lows) = rolling_max_min(highs, lows, fastk_period);

    for i in (fastk_period - 1)..len {
        let (Some(max_high), Some(min_low)) = (rolling_highs[i], rolling_lows[i]) else {
            continue;
        };

        let Some(close) = closes[i] else {
            continue;
        };

        percent_k[i] = if max_high == min_low {
            None
        } else {
            Some(((close - min_low) / (max_high - min_low)) * 100.0)
        };
    }

    percent_k
}

pub fn stochf_percent_d(
    percent_k: &[Option<f64>],
    fastk_period: usize,
    fastd_period: usize,
) -> Vec<Option<f64>> {
    let len = percent_k.len();

    if len < fastk_period {
        return vec![None; len];
    }

    if fastd_period == 1 {
        return percent_k.to_vec();
    }

    let mut percent_d = vec![None; len];
    if fastd_period < 8 {
        for_each_valid_window(percent_k, fastd_period, |i, window| {
            let current = window[fastd_period - 1];
            percent_d[i] = Some(if window.iter().all(|&value| value == current) {
                current
            } else {
                window.iter().fold(0.0, |sum, value| sum + value) / fastd_period as f64
            });
        });
        return percent_d;
    }

    let mut previous = None;
    let mut identical_run = 0;
    for_each_valid_window_sum(
        percent_k,
        fastd_period,
        |_, value| value,
        |i, current, sum| {
            identical_run = match previous {
                Some((previous_index, previous_value)) if i == previous_index + 1 => {
                    if current == previous_value {
                        identical_run + 1
                    } else {
                        1
                    }
                }
                _ => percent_k[i + 1 - fastd_period..=i]
                    .iter()
                    .rev()
                    .take_while(|&&value| value == Some(current))
                    .count()
                    .max(1),
            };
            previous = Some((i, current));
            percent_d[i] = Some(if identical_run >= fastd_period {
                current
            } else {
                sum / fastd_period as f64
            });
        },
    );
    percent_d
}

pub fn stochf(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    fastk_period: usize,
    fastd_period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let percent_k = stochf_percent_k(highs, lows, closes, fastk_period);
    let percent_d = stochf_percent_d(&percent_k, fastk_period, fastd_period);
    (percent_k, percent_d)
}

pub(super) fn fast_k(
    window: &mut super::momentum::RangeWindow,
    high: Option<f64>,
    low: Option<f64>,
    close: Option<f64>,
    period: usize,
) -> Option<f64> {
    let (h, l) = window.range(high, low, period)?;
    let close = close?;
    (h != l).then(|| (close - l) / (h - l) * 100.)
}

composite_stream!(
    Stochf,
    use super::super::momentum::RangeWindow;
    use crate::stream::Sma;
    (highs, lows, closes),
    (fastk_period: usize = 5 => DEFAULT_FASTK_PERIOD,
     fastd_period: usize = 3 => DEFAULT_FASTD_PERIOD), 2,
    {
        window: RangeWindow = RangeWindow::default(),
        mean: Sma = Sma::new(fastd_period),
        previous: Option<f64> = None,
        same: usize = 0,
    },
    |s| {
        let k = super::fast_k(&mut s.window, highs, lows, closes, s.fastk_period);
        s.same = if k == s.previous { s.same + 1 } else { 1 };
        s.previous = k;
        let d = s.mean.commit(k);
        (k, if s.fastd_period != 0 && s.same >= s.fastd_period { k } else { d })
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_stochf() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let highs = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "h");
            let lows = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "l");
            let closes = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");

            let (percent_k, percent_d) = stochf(&highs, &lows, &closes, 14, 3);

            let expected_k = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/stochf_K_{}.json",
                symbol
            ));
            let expected_d = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/stochf_D_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(percent_k, 8),
                round_vec(expected_k, 8),
                "STOCHF %K test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(percent_d, 8),
                round_vec(expected_d, 8),
                "STOCHF %D test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_stochf_gap_invalidates_window_until_full_recovery() {
        let highs = vec![Some(5.0), Some(7.0), None, Some(10.0), Some(12.0)];
        let lows = vec![Some(1.0), Some(3.0), None, Some(6.0), Some(8.0)];
        let closes = vec![Some(4.0), Some(5.0), None, Some(8.0), Some(11.0)];

        let (percent_k, percent_d) = stochf(&highs, &lows, &closes, 2, 2);

        assert_eq!(
            percent_k,
            vec![
                None,
                Some(66.66666666666666),
                None,
                None,
                Some(83.33333333333334)
            ]
        );
        assert_eq!(percent_d, vec![None, None, None, None, None]);
    }
}
