pub fn vr(closes: &[Option<f64>], volumes: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let len = closes.len();
    let mut result = vec![None; len];
    if len != volumes.len() || period == 0 || len <= period {
        return result;
    }
    let classify = |i: usize| {
        let close = closes[i]?;
        let previous = closes[i - 1]?;
        let volume = volumes[i]?;
        let category = if close > previous {
            0
        } else if close < previous {
            1
        } else {
            2
        };
        Some((category, volume))
    };
    let empty = crate::utils::RollingSum::new(period);
    let mut sums = [empty; 3];
    let mut last_nonzero = [0; 3];
    let mut run = 0;

    for (i, value) in result.iter_mut().enumerate().skip(1) {
        let Some((category, volume)) = classify(i) else {
            sums = [empty; 3];
            last_nonzero = [0; 3];
            run = 0;
            continue;
        };
        sums[category].add(volume);
        if volume != 0.0 {
            last_nonzero[category] = i;
        }
        run += 1;

        if run >= period {
            let half_flat = sums[2].total() * 0.5;
            let denominator = sums[1].total() + half_flat;
            if denominator != 0.0 {
                *value = Some(((sums[0].total() + half_flat) / denominator) * 100.0);
            }
            let start = i + 1 - period;
            let (outgoing, volume) = classify(start).unwrap();
            if last_nonzero[outgoing] <= start {
                sums[outgoing] = empty;
            } else {
                sums[outgoing].remove(volume, || {
                    (start + 1..=i)
                        .filter_map(classify)
                        .filter_map(|(k, v)| (k == outgoing).then_some(v))
                });
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn recovers_after_dominant_value_expires() {
        let x = [1., 2., 3., 2., 3.].map(Some);
        let v = [1., 1e20, 2., 3., 4.].map(Some);
        assert_eq!(vr(&x, &v, 3)[4], Some(200.));
    }

    #[test]
    fn test_vr() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let close = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let volume = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let result = vr(&close, &volume, 20);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/vr_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "VR test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_vr_gap_invalidates_window_until_full_pairwise_window_returns() {
        let closes = vec![
            Some(10.0),
            Some(11.0),
            Some(10.0),
            None,
            Some(10.0),
            Some(11.0),
        ];
        let volumes = vec![Some(1.0), Some(3.0), Some(2.0), None, Some(4.0), Some(5.0)];

        let result = vr(&closes, &volumes, 2);

        assert_eq!(result, vec![None, None, Some(150.0), None, None, None]);
    }

    #[test]
    fn test_vr_is_missing_on_zero_volume_or_consecutive_rises() {
        let closes = [4.0, 3.0, 2.0, 3.0, 4.0, 4.0, 3.0].map(Some);
        let zero_volumes = [Some(0.0); 7];
        let volumes = [0.0, 0.1, 0.2, 1.0, 1.0, 2.0, 3.0].map(Some);

        assert_eq!(vr(&closes, &zero_volumes, 2), [None; 7]);
        assert_eq!(
            round_vec(vr(&closes, &volumes, 2), 8),
            [
                None,
                None,
                Some(0.0),
                Some(500.0),
                None,
                Some(200.0),
                Some(25.0)
            ]
        );
    }

    #[test]
    fn vr_restores_small_down_volume_when_large_volume_expires() {
        let closes = [4.0, 3.0, 2.0, 3.0].map(Some);
        let volumes = [0.0, 2.0_f64.powi(54), 1.0, 2.0].map(Some);

        assert_eq!(
            vr(&closes, &volumes, 2),
            [None, None, Some(0.0), Some(200.)]
        );
    }

    #[test]
    fn vr_discards_expired_fractional_up_volume() {
        let prices = [1., 2., 3., 2., 1.].map(Some);
        let volume = [0., 0.1, 0.2, 1e-30, 1e-30].map(Some);
        assert_eq!(vr(&prices, &volume, 2)[4], Some(0.));
        let rebound = [1., 2., 3., 2., 3.].map(Some);
        assert_eq!(vr(&rebound, &volume, 2)[4], Some(100.));
    }
}
