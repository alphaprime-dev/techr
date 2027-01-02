pub fn atr(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    stream::Atr::new(period).initialize(highs, lows, closes)
}

composite_stream!(
    Atr,
    use crate::stream::Trange;
    (high, low, close),
    (period: usize = 14 => DEFAULT_PERIOD), 1,
    {
        range: Trange = Trange::new(),
        count: usize = 0,
        sum: f64 = 0.,
        average: Option<f64> = None,
    },
    |s| {
        let range = s.range.commit(high, low, close).filter(|v| v.is_finite());
        match s.period {
            0 => return None,
            1 => return range,
            _ => {}
        }
        let Some(value) = range else {
            if s.average.is_none() {
                s.sum = 0.;
                s.count = 0;
            }
            return None;
        };
        if let Some(avg) = s.average {
            s.average = Some((avg * (s.period - 1) as f64 + value) / s.period as f64);
        } else {
            s.sum += value;
            s.count += 1;
            if s.count == s.period - 1 {
                s.average = Some(s.sum / s.count as f64);
            }
        }
        s.average
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn preview_preserves_previous_close_and_recovers_after_gaps() {
        let high = [
            Some(4.),
            Some(9.),
            None,
            Some(4.),
            Some(0.),
            Some(4.),
            Some(1.),
            Some(10.),
        ];
        let low = [
            Some(2.),
            Some(8.),
            Some(2.),
            Some(2.),
            Some(0.),
            None,
            Some(0.),
            Some(8.),
        ];
        let close = [3., 8.5, 3., 2.5, 0., 3., 0.5, 9.].map(Some);
        let mut state = super::stream::Atr::new(2);
        let expected = super::atr(&high, &low, &close, 2);
        for i in 0..high.len() {
            state.preview(100., 0., 22.);
            assert_eq!(state.preview(high[i], low[i], close[i]), expected[i]);
            assert_eq!(state.commit(high[i], low[i], close[i]), expected[i]);
        }
        assert_eq!(state.initialize(&high, &low, &close), expected);
    }

    #[test]
    fn test_atr_skips_non_finite_ranges_and_resumes_smoothing() {
        let high = [11., 11., f64::INFINITY, 11., 11., 13.].map(Some);
        let low = [9., 9., 9., f64::NAN, 9., 9.].map(Some);
        let close = [10., 10., 10., f64::NEG_INFINITY, 10., 10.].map(Some);
        assert_eq!(
            atr(&high, &low, &close, 2),
            vec![None, Some(2.), None, None, None, Some(3.)]
        );
        assert_eq!(
            atr(&high, &low, &close, 1),
            vec![None, Some(2.), None, None, None, Some(4.)]
        );
    }

    #[test]
    fn test_atr() {
        let test_cases = vec!["005930", "TSLA"];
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
            let result = atr(&high, &low, &close, 20);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/atr_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 6),
                round_vec(expected, 6),
                "ATR test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_atr_with_gap_resumes_from_prior_state() {
        let highs = vec![
            Some(10.0),
            Some(12.0),
            Some(13.0),
            None,
            Some(15.0),
            Some(16.0),
        ];
        let lows = vec![
            Some(8.0),
            Some(10.0),
            Some(11.0),
            None,
            Some(13.0),
            Some(14.0),
        ];
        let closes = vec![
            Some(9.0),
            Some(11.0),
            Some(12.0),
            None,
            Some(14.0),
            Some(15.0),
        ];

        let result = atr(&highs, &lows, &closes, 3);

        assert_eq!(
            result,
            vec![None, None, Some(2.5), None, None, Some(2.3333333333333335)]
        );
    }

    #[test]
    fn test_atr_requires_contiguous_seed_window() {
        let highs = vec![
            Some(10.0),
            Some(12.0),
            None,
            Some(14.0),
            Some(15.0),
            Some(16.0),
        ];
        let lows = vec![
            Some(8.0),
            Some(10.0),
            None,
            Some(12.0),
            Some(13.0),
            Some(14.0),
        ];
        let closes = vec![
            Some(9.0),
            Some(11.0),
            None,
            Some(13.0),
            Some(14.0),
            Some(15.0),
        ];

        let result = atr(&highs, &lows, &closes, 3);

        assert_eq!(result, vec![None, None, None, None, None, Some(2.0)]);
    }
}
