use crate::utils::calc_clv;

pub fn ad(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    volumes: &[Option<f64>],
) -> Vec<Option<f64>> {
    stream::Ad::new().initialize(highs, lows, closes, volumes)
}

composite_stream!(
    Ad, (high, low, close, volume), (), 1,
    { total: f64 = 0. },
    |s| {
        let (high, low, close, volume) = (high?, low?, close?, volume?);
        if high == low {
            return None;
        }
        s.total += super::calc_clv(high, low, close) * volume;
        Some(s.total)
    }
);

#[cfg(test)]
mod stream_tests {
    #[test]
    fn preview_and_commit_match_history_across_gaps() {
        let mut values = [2., 4., 3., 0., 2., 3., 2., 4., 5., 3., 6., 4., 5., 7.].map(Some);
        values[4] = None;
        let low = values.map(|x| x.map(|v| v * 0.5));
        let volume = values.map(|x| x.map(|v| v * 100.));
        let expected = super::ad(&values, &low, &values, &volume);
        let mut state = super::stream::Ad::new();
        assert_eq!(state.initialize(&values, &low, &values, &volume), expected);
        state.reset();
        for i in 0..values.len() {
            let expected = super::ad(&values[..=i], &low[..=i], &values[..=i], &volume[..=i]);
            let point = expected[i];
            assert_eq!(
                state.preview(values[i], low[i], values[i], volume[i]),
                point
            );
            assert_eq!(state.commit(values[i], low[i], values[i], volume[i]), point);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_ad() {
        let test_cases = vec!["005930"];
        for symbol in test_cases {
            let high = testutils::load_data(&format!("../data/{}.json", symbol), "h")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let low = testutils::load_data(&format!("../data/{}.json", symbol), "l")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let close = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let volume = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();

            let result = ad(&high, &low, &close, &volume);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/ad_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 6),
                round_vec(expected, 6),
                "AD test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_ad_with_gap_preserves_running_total() {
        let highs = vec![Some(10.0), Some(12.0), None, Some(14.0)];
        let lows = vec![Some(8.0), Some(10.0), None, Some(12.0)];
        let closes = vec![Some(9.0), Some(11.0), None, Some(13.0)];
        let volumes = vec![Some(100.0), Some(100.0), Some(100.0), Some(100.0)];

        let result = ad(&highs, &lows, &closes, &volumes);

        assert_eq!(result, vec![Some(0.0), Some(0.0), None, Some(0.0)]);
    }
}
