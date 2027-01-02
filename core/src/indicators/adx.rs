pub fn adx(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    dmi_period: usize,
    adx_period: usize,
) -> Vec<Option<f64>> {
    stream::Adx::new(dmi_period, adx_period).initialize(highs, lows, closes)
}

composite_stream!(
    Adx,
    use crate::stream::Dmi;
    (high, low, close),
    (
        dmi_period: usize = 14 => DEFAULT_DMI_PERIOD,
        adx_period: usize = 14 => DEFAULT_ADX_PERIOD
    ), 1,
    {
        dmi: Dmi = Dmi::new(dmi_period),
        count: usize = 0,
        sum: f64 = 0.,
        average: Option<f64> = None,
    },
    |s| {
        if s.adx_period == 0 || s.dmi_period <= 1 {
            return None;
        }
        let (plus, minus) = s.dmi.commit(high, low, close);
        let Some((p, m)) = plus.zip(minus).filter(|(p, m)| p + m != 0.) else {
            if s.average.is_none() && (high.is_none() || low.is_none() || close.is_none()) {
                s.count = 0;
                s.sum = 0.;
            }
            return None;
        };
        let dx = (p - m).abs() / (p + m) * 100.;
        if let Some(avg) = s.average {
            s.average =
                Some((avg * (s.adx_period - 1) as f64 + dx) / s.adx_period as f64);
        } else {
            s.sum += dx;
            s.count += 1;
            if s.count == s.adx_period {
                s.average = Some(s.sum / s.adx_period as f64);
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
    fn test_adx() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let highs = testutils::load_data(&format!("../data/{}.json", symbol), "h");
            let lows = testutils::load_data(&format!("../data/{}.json", symbol), "l");
            let closes = testutils::load_data(&format!("../data/{}.json", symbol), "c");

            let highs = highs.into_iter().map(Some).collect::<Vec<_>>();
            let lows = lows.into_iter().map(Some).collect::<Vec<_>>();
            let closes = closes.into_iter().map(Some).collect::<Vec<_>>();

            let result = adx(&highs, &lows, &closes, 14, 14);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/adx_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "ADX test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_adx_requires_contiguous_seed_window_and_resumes_after_gap() {
        let highs = vec![
            Some(10.0),
            Some(12.0),
            Some(14.0),
            None,
            Some(15.0),
            Some(16.0),
            Some(18.0),
            None,
            Some(19.0),
            Some(20.0),
        ];
        let lows = vec![
            Some(8.0),
            Some(9.0),
            Some(11.0),
            None,
            Some(13.0),
            Some(14.0),
            Some(15.0),
            None,
            Some(17.0),
            Some(18.0),
        ];
        let closes = vec![
            Some(9.0),
            Some(11.0),
            Some(13.0),
            None,
            Some(14.0),
            Some(15.0),
            Some(17.0),
            None,
            Some(18.0),
            Some(19.0),
        ];

        let result = adx(&highs, &lows, &closes, 2, 2);

        assert_eq!(
            result,
            vec![
                None,
                None,
                None,
                None,
                None,
                None,
                Some(100.0),
                None,
                None,
                Some(100.0)
            ]
        );
    }

    #[test]
    fn test_adx_length_mismatch_fails_closed() {
        let highs = vec![Some(10.0), Some(12.0), Some(14.0)];
        let lows = vec![Some(8.0), Some(9.0)];
        let closes = vec![Some(9.0), Some(11.0), Some(13.0)];

        let result = adx(&highs, &lows, &closes, 2, 2);

        assert_eq!(result, vec![None, None, None]);
    }
}
