pub fn psl(closes: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let len = closes.len();
    let mut result = vec![None; len];

    if len <= period || period == 0 {
        return result;
    }

    let mut positive_count = 0usize;
    let mut valid_count = 0usize;

    for i in 1..len {
        if let (Some(current), Some(previous)) = (closes[i], closes[i - 1]) {
            valid_count += 1;
            if current > previous {
                positive_count += 1;
            }
        }

        if i > period {
            let remove_index = i - period;
            if let (Some(current), Some(previous)) =
                (closes[remove_index], closes[remove_index - 1])
            {
                valid_count -= 1;
                if current > previous {
                    positive_count -= 1;
                }
            }
        }

        if i >= period && valid_count == period {
            result[i] = Some((positive_count as f64 / period as f64) * 100.0);
        }
    }

    result
}

composite_stream!(
    Psl,
    use crate::stream::Sma;
    (closes), (period: usize = 12 => DEFAULT_PERIOD), 1,
    {
        mean: Sma = Sma::new(period),
        previous: Option<f64> = None,
    },
    |s| {
        let old = std::mem::replace(&mut s.previous, closes);
        let gain = closes.zip(old).map(|(c, p)| f64::from(c > p));
        s.mean.commit(gain).map(|mean| mean * 100.)
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_psl() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let close = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");
            let result = psl(&close, 12);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/psl_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "PSL test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_psl_gap_invalidates_until_full_change_window_recovers() {
        let closes = vec![
            Some(1.0),
            Some(2.0),
            Some(3.0),
            None,
            Some(5.0),
            Some(4.0),
            Some(6.0),
        ];

        let result = psl(&closes, 2);

        assert_eq!(
            result,
            vec![None, None, Some(100.0), None, None, None, Some(50.0)]
        );
    }

    #[test]
    fn test_psl_period_one_counts_only_strict_increases() {
        let closes = [1.0, 2.0, 2.0, 1.0, 2.0].map(Some);

        assert_eq!(
            psl(&closes, 1),
            [None, Some(100.0), Some(0.0), Some(0.0), Some(100.0)]
        );
    }
}
