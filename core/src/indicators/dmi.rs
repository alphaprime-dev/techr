use crate::utils::{calc_true_ranges_aligned, wilders_smoothing_aligned};

pub fn dmi(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let trs = calc_true_ranges_aligned(highs, lows, closes);
    let tr_sum = wilders_smoothing_aligned(&trs, period);
    (
        direction::<true>(highs, lows, &trs, &tr_sum, period),
        direction::<false>(highs, lows, &trs, &tr_sum, period),
    )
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
    let trs = calc_true_ranges_aligned(highs, lows, closes);
    let tr_sum = wilders_smoothing_aligned(&trs, period);
    direction::<PLUS>(highs, lows, &trs, &tr_sum, period)
}

fn direction<const PLUS: bool>(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    trs: &[Option<f64>],
    tr_sum: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let len = highs.len();
    let mut movement = vec![None; len];
    if len != lows.len() || len != trs.len() || period == 0 {
        return movement;
    }
    for i in 1..len {
        let (Some(prev_high), Some(high), Some(prev_low), Some(low), Some(_)) =
            (highs[i - 1], highs[i], lows[i - 1], lows[i], trs[i])
        else {
            continue;
        };

        let delta_high = (high - prev_high).max(0.0);
        let delta_low = (prev_low - low).max(0.0);

        let (delta, opposite) = if PLUS {
            (delta_high, delta_low)
        } else {
            (delta_low, delta_high)
        };
        movement[i] = Some(if delta > opposite { delta } else { 0.0 });
    }
    let mut line = wilders_smoothing_aligned(&movement, period);
    for (point, &total) in line.iter_mut().zip(tr_sum) {
        *point = point
            .zip(total)
            .and_then(|(dm, tr)| (tr != 0.0).then(|| dm / tr * 100.0));
    }
    line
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
