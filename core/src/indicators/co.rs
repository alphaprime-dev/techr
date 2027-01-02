use crate::utils::calc_clv;

pub fn co(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    volumes: &[Option<f64>],
    period_short: usize,
    period_long: usize,
) -> Vec<Option<f64>> {
    stream::Co::new(period_short, period_long).initialize(highs, lows, closes, volumes)
}

composite_stream!(
    Co,
    (high, low, close, volume),
    (
        period_short: usize = 3 => DEFAULT_PERIOD_SHORT,
        period_long: usize = 10 => DEFAULT_PERIOD_LONG
    ), 1,
    {
        ad: f64 = 0.,
        short: Option<f64> = None,
        long: Option<f64> = None,
        count: usize = 0,
    },
    |s| {
        if s.period_short == 0 || s.period_long == 0 {
            return None;
        }
        if s.period_short == s.period_long {
            s.count += 1;
            return (s.count >= s.period_long.max(2)
                && high? != low?
                && close.is_some()
                && volume.is_some())
            .then_some(0.);
        }
        let (Some(high), Some(low), Some(close), Some(volume)) = (high, low, close, volume)
        else {
            if s.count < s.period_long {
                s.count = 0;
                s.short = None;
                s.long = None;
            }
            return None;
        };
        s.count += 1;
        if high == low {
            return None;
        }
        s.ad += super::calc_clv(high, low, close) * volume;
        let smooth = |previous: Option<f64>, period: usize| {
            let alpha = 2. / (period as f64 + 1.);
            if period == 1 {
                s.ad
            } else {
                previous.map_or(s.ad, |prev| s.ad * alpha + prev * (1. - alpha))
            }
        };
        let short = smooth(s.short, s.period_short);
        let long = smooth(s.long, s.period_long);
        s.short = Some(short);
        s.long = Some(long);
        (s.count >= s.period_long).then_some(short - long)
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_co() {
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
            let volumes = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();

            let co_result = co(&highs, &lows, &closes, &volumes, 3, 10);

            let expected_co = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/co_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(co_result, 4),
                round_vec(expected_co, 4),
                "CO test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_co_requires_contiguous_seed_window_and_resumes_after_gap() {
        let highs = vec![
            Some(10.0),
            Some(12.0),
            None,
            Some(14.0),
            Some(16.0),
            Some(18.0),
            None,
            Some(20.0),
        ];
        let lows = vec![
            Some(8.0),
            Some(10.0),
            None,
            Some(12.0),
            Some(14.0),
            Some(16.0),
            None,
            Some(18.0),
        ];
        let closes = vec![
            Some(9.0),
            Some(11.0),
            None,
            Some(13.0),
            Some(15.0),
            Some(17.0),
            None,
            Some(19.0),
        ];
        let volumes = vec![
            Some(100.0),
            Some(100.0),
            None,
            Some(100.0),
            Some(100.0),
            Some(100.0),
            None,
            Some(100.0),
        ];

        let result = co(&highs, &lows, &closes, &volumes, 2, 3);

        assert_eq!(
            result,
            vec![None, None, None, None, None, Some(0.0), None, Some(0.0)]
        );
    }

    #[test]
    fn test_co_equal_periods_return_zero_on_valid_ad_rows() {
        let highs = vec![Some(10.0), Some(12.0), None, Some(14.0), Some(16.0)];
        let lows = vec![Some(8.0), Some(10.0), None, Some(12.0), Some(14.0)];
        let closes = vec![Some(9.0), Some(11.0), None, Some(13.0), Some(15.0)];
        let volumes = vec![Some(100.0), Some(100.0), None, Some(100.0), Some(100.0)];

        let result = co(&highs, &lows, &closes, &volumes, 3, 3);

        assert_eq!(result, vec![None, None, None, Some(0.0), Some(0.0)]);
    }
}
