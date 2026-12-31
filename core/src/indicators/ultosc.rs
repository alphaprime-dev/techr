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

    if len != closes.len() || len != lows.len() || len <= period_long {
        return ultosc;
    }

    let periods = [period_short, period_medium, period_long];
    let history_len = periods
        .into_iter()
        .max()
        .unwrap()
        .saturating_add(1)
        .min(len);
    let history_mask = history_len.next_power_of_two() - 1;
    let mut history = vec![(None, None); history_mask + 1];
    let mut windows = [OscillatorWindow::default(); 3];
    let mut last_pressure_end = 0;
    let mut last_range_end = 0;

    for i in 1..len {
        let pressure = closes[i]
            .zip(lows[i])
            .zip(closes[i - 1])
            .map(|((close, low), previous)| close - low.min(previous));
        let range = closes[i - 1]
            .zip(highs[i])
            .zip(lows[i])
            .map(|((previous, high), low)| high.max(previous) - low.min(previous));
        history[i & history_mask] = (pressure, range);
        let end = i + 1;
        if pressure.is_some_and(|value| value != 0.0) {
            last_pressure_end = end;
        }
        if range.is_some_and(|value| value != 0.0) {
            last_range_end = end;
        }

        for (window, period) in windows.iter_mut().zip(periods) {
            if i <= period_long.saturating_sub(period) {
                continue;
            }
            window.pressure.add(pressure);
            window.range.add(range);
            if i >= period_long {
                let start = end.saturating_sub(period);
                if last_pressure_end <= start {
                    window.pressure.sum = 0.0;
                }
                if last_range_end <= start {
                    window.range.sum = 0.0;
                }
            }
        }

        let [short, medium, long] = windows;
        if let (Some(short), Some(medium), Some(long)) = (
            short.ratio(period_short),
            medium.ratio(period_medium),
            long.ratio(period_long),
        ) {
            let point = ((long + 2.0 * medium + 4.0 * short) * 100.0) / 7.0;
            if point.is_finite() {
                ultosc[i] = Some(point);
            }
        }
        if i >= period_long {
            for (window, period) in windows.iter_mut().zip(periods) {
                if period == 0 || period > end {
                    continue;
                }
                let (pressure, range) = history[(end - period) & history_mask];
                window.pressure.remove(pressure, || {
                    (end - period + 1..end).filter_map(|idx| history[idx & history_mask].0)
                });
                window.range.remove(range, || {
                    (end - period + 1..end).filter_map(|idx| history[idx & history_mask].1)
                });
            }
        }
    }

    ultosc
}

#[derive(Clone, Copy, Default)]
struct OscillatorWindow {
    pressure: RangeSum,
    range: RangeSum,
}

impl OscillatorWindow {
    fn ratio(self, period: usize) -> Option<f64> {
        if self.pressure.count == period && self.range.count == period && self.range.sum != 0.0 {
            Some(self.pressure.sum / self.range.sum)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Default)]
struct RangeSum {
    sum: f64,
    count: usize,
}

impl RangeSum {
    fn add(&mut self, current: Option<f64>) {
        if let Some(value) = current {
            self.sum += value;
            self.count += 1;
        }
    }

    fn remove<I: Iterator<Item = f64>>(
        &mut self,
        outgoing: Option<f64>,
        remaining: impl FnOnce() -> I,
    ) {
        if let Some(value) = outgoing {
            self.sum = crate::utils::drop_term(self.sum, value, remaining);
            self.count -= 1;
        }
    }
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
