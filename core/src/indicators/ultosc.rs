use crate::utils::RollingSum;

pub fn ultosc(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period_short: usize,
    period_medium: usize,
    period_long: usize,
) -> Vec<Option<f64>> {
    let len = highs.len();
    let mut ultosc = vec![None; len];

    if len != closes.len() || len != lows.len() {
        return ultosc;
    }

    let periods = [period_short, period_medium, period_long];
    let longest = period_short.max(period_medium).max(period_long);
    if periods.contains(&0) || longest >= len {
        return ultosc;
    }
    let size = longest.next_power_of_two();
    let mut history = vec![[0.; 2]; size];
    let empty = periods.map(|n| [RollingSum::new(n); 2]);
    let mut sums = empty;
    let mut valid = 0;
    let mut last_pressure = 0;
    let mut last_range = 0;
    for i in 1..len {
        // Both terms need a full window, so one contiguous count covers all six sums.
        let (Some(close), Some(previous), Some(high), Some(low)) =
            (closes[i], closes[i - 1], highs[i], lows[i])
        else {
            valid = 0;
            sums = empty;
            continue;
        };
        let bottom = low.min(previous);
        let pressure = close - bottom;
        let range = high.max(previous) - bottom;
        valid += 1;
        if pressure != 0. {
            last_pressure = i;
        }
        if range != 0. {
            last_range = i;
        }
        history[i & (size - 1)] = [pressure, range];
        let mut ratios = [0.; 3];
        let mut defined = valid >= longest;
        for (([p, r], ratio), period) in sums.iter_mut().zip(&mut ratios).zip(periods) {
            if valid <= longest - period {
                continue;
            }
            p.add(pressure);
            r.add(range);
            if valid < longest {
                continue;
            }
            let start = i + 1 - period;
            if last_pressure < start {
                *p = RollingSum::new(period);
            }
            if last_range < start {
                *r = RollingSum::new(period);
            }
            if r.total() == 0. {
                defined = false;
            } else {
                *ratio = p.total() / r.total();
            }
            let [old_p, old_r] = history[start & (size - 1)];
            let remaining = || (start + 1..=i).map(|k| history[k & (size - 1)]);
            p.remove(old_p, || remaining().map(|v| v[0]));
            r.remove(old_r, || remaining().map(|v| v[1]));
        }
        if defined {
            let [short, medium, long] = ratios;
            let point = ((long + 2. * medium + 4. * short) * 100.) / 7.;
            if point.is_finite() {
                ultosc[i] = Some(point);
            }
        }
    }
    ultosc
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn recovers_after_dominant_value_expires() {
        let high = [2., 1e20, 2., 2.].map(Some);
        let low = [Some(0.); 4];
        let x = [Some(1.); 4];
        assert_eq!(ultosc(&high, &low, &x, 2, 2, 2)[3], Some(50.));
    }

    #[test]
    fn each_window_restarts_after_a_missing_high() {
        let x = [Some(1.); 12];
        let mut high = [Some(2.); 12];
        high[5] = None;
        let low = [Some(0.); 12];
        for (short, long) in [(1, 4), (4, 1)] {
            let values = ultosc(&high, &low, &x, short, 2, long);
            assert_eq!(&values[5..9], &[None; 4]);
            assert_eq!(&values[9..], &[Some(50.); 3]);
        }
        assert_eq!(ultosc(&high, &low, &x, 0, 2, 4), [None; 12]);
    }

    #[test]
    fn test_ultosc() {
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
            let result = ultosc(&high, &low, &close, 7, 14, 28);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/ultosc_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "ULTOSC test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_ultosc_gap_invalidates_all_windows_until_full_valid_recovery() {
        let highs = vec![
            Some(10.0),
            Some(12.0),
            Some(13.0),
            None,
            Some(15.0),
            Some(16.0),
            Some(17.0),
        ];
        let lows = vec![
            Some(8.0),
            Some(10.0),
            Some(11.0),
            None,
            Some(13.0),
            Some(14.0),
            Some(15.0),
        ];
        let closes = vec![
            Some(9.0),
            Some(11.0),
            Some(12.0),
            None,
            Some(14.0),
            Some(15.0),
            Some(16.0),
        ];

        let result = ultosc(&highs, &lows, &closes, 2, 3, 4);

        assert_eq!(result, vec![None, None, None, None, None, None, None]);
    }
}
