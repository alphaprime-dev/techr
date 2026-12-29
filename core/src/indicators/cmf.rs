use crate::utils::calc_clv;

pub fn cmf(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    volumes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let mut cmf = vec![None; highs.len()];
    let len = highs.len();

    if len != lows.len()
        || len != closes.len()
        || len != volumes.len()
        || len < period
        || period == 0
    {
        return cmf;
    }

    let mut window = vec![(0.0, 0.0); period];
    let mut sum_money_flow = 0.0;
    let mut sum_volume = 0.0;
    let mut valid_start = 0;
    let mut last_nonzero_volume_end = 0;

    let rows = highs.iter().zip(lows).zip(closes).zip(volumes);
    for (i, ((((high, low), close), volume), result)) in rows.zip(&mut cmf).enumerate() {
        let slot = i % period;
        let (old_flow, old_volume) = std::mem::take(&mut window[slot]);
        let empty = last_nonzero_volume_end <= i.saturating_sub(period - 1);
        sum_money_flow = crate::utils::remaining_sum(sum_money_flow, old_flow, empty, || {
            window.iter().map(|x| x.0)
        });
        sum_volume = crate::utils::remaining_sum(sum_volume, old_volume, empty, || {
            window.iter().map(|x| x.1)
        });

        let (Some(high), Some(low), Some(close), Some(volume)) = (
            *high,
            *low,
            *close,
            volume.filter(|volume| volume.is_finite()),
        ) else {
            valid_start = i + 1;
            continue;
        };
        let (flow, volume) = if high == low {
            (0.0, 0.0)
        } else {
            (calc_clv(high, low, close) * volume, volume)
        };
        window[slot] = (flow, volume);
        sum_money_flow += flow;
        sum_volume += volume;
        if volume != 0.0 {
            last_nonzero_volume_end = i + 1;
        }

        if i + 1 - valid_start >= period && sum_volume != 0.0 {
            *result = Some(sum_money_flow / sum_volume);
        }
    }

    cmf
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_cmf() {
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
            let volume = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let result = cmf(&high, &low, &close, &volume, 21);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/cmf_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "CMF test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_cmf_gap_invalidates_window_until_full_window_recovers() {
        let highs = vec![Some(10.0), Some(12.0), None, Some(14.0), Some(16.0)];
        let lows = vec![Some(8.0), Some(10.0), None, Some(12.0), Some(14.0)];
        let closes = vec![Some(9.0), Some(11.0), None, Some(13.0), Some(15.0)];
        let volumes = vec![Some(100.0), Some(100.0), None, Some(100.0), Some(100.0)];

        let result = cmf(&highs, &lows, &closes, &volumes, 2);

        assert_eq!(result, vec![None, Some(0.0), None, None, Some(0.0)]);
    }

    #[test]
    fn test_cmf_period_one_reports_each_bar() {
        let highs = [Some(2.0); 3];
        let lows = [Some(0.0); 3];
        let closes = [2.0, 2.0, 0.0].map(Some);
        let volumes = [100.0, 0.0, 100.0].map(Some);

        assert_eq!(
            cmf(&highs, &lows, &closes, &volumes, 1),
            [Some(1.0), None, Some(-1.0)]
        );
    }

    #[test]
    fn test_cmf_recovers_when_nonfinite_volume_leaves_the_window() {
        let highs = [Some(2.0); 6];
        let lows = [Some(0.0); 6];
        let closes = highs;

        for missing_volume in [f64::NAN, f64::INFINITY] {
            let volumes = [100.0, 100.0, missing_volume, 0.0, 0.0, 100.0].map(Some);
            assert_eq!(
                cmf(&highs, &lows, &closes, &volumes, 2),
                [None, Some(1.0), None, None, None, Some(1.0)]
            );
        }
    }

    #[test]
    fn test_cmf_returns_none_for_zero_volume_windows() {
        let highs = [Some(2.0); 7];
        let lows = [Some(0.0); 7];
        let closes = [0.0, 2.0, 2.0, 2.0, 2.0, 2.0, 0.0].map(Some);
        let volumes = [0.0, 0.0, 0.1, 0.2, 0.0, 0.0, 1.0].map(Some);

        assert_eq!(
            cmf(&highs, &lows, &closes, &volumes, 2),
            [
                None,
                None,
                Some(1.0),
                Some(1.0),
                Some(1.0),
                None,
                Some(-1.0)
            ]
        );
    }

    #[test]
    fn test_cmf_excludes_volume_from_flat_bars() {
        let highs = [2.0, 1.0, 1.0].map(Some);
        let lows = [0.0, 1.0, 3.0].map(Some);
        let closes = [2.0, 2.0, 3.0].map(Some);
        let volumes = [Some(1.0); 3];

        assert_eq!(
            cmf(&highs, &lows, &closes, &volumes, 2),
            [None, Some(1.0), Some(-1.0)]
        );
    }

    #[test]
    fn cmf_uses_only_the_new_selling_volume_after_buying_volume_expires() {
        let closes = [1., 1., 0., 0.].map(Some);
        let volumes = [0.1, 0.2, 0., 1e-30].map(Some);
        assert_eq!(
            cmf(&[Some(1.); 4], &[Some(0.); 4], &closes, &volumes, 2)[3],
            Some(-1.)
        );
    }

    #[test]
    fn cmf_balances_small_opposing_flows_after_large_volume_expires() {
        let volumes = [1e9, 1e-8, 1e-8].map(Some);
        let closes = [1., 0.25, 1.].map(Some);
        assert_eq!(
            cmf(&[Some(1.); 3], &[Some(0.); 3], &closes, &volumes, 2)[2],
            Some(0.25)
        );
    }
}
