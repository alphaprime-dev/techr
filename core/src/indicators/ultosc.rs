pub fn ultosc(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period_short: usize,
    period_medium: usize,
    period_long: usize,
) -> Vec<Option<f64>> {
    stream::Ultosc::new(period_short, period_medium, period_long).initialize(highs, lows, closes)
}

composite_stream!(
    Ultosc,
    use super::OscillatorWindow;
    use crate::indicators::history::History;
    (high, low, close),
    (period_short: usize = 7 => DEFAULT_PERIOD_SHORT,
     period_medium: usize = 14 => DEFAULT_PERIOD_MEDIUM,
     period_long: usize = 28 => DEFAULT_PERIOD_LONG), 1,
    {
        previous: Option<f64> = None,
        history: History<(Option<f64>, Option<f64>)> = History::new(),
        windows: [OscillatorWindow; 3] = [OscillatorWindow::default(); 3],
        seen: usize = 0,
        last_pressure_end: usize = 0,
        last_range_end: usize = 0,
    },
    |s| {
        let periods = [s.period_short, s.period_medium, s.period_long];
        let i = s.seen;
        s.seen += 1;
        let previous = std::mem::replace(&mut s.previous, close);
        if i == 0 || periods.contains(&0) {
            return None;
        }
        let pressure = close.zip(low).zip(previous)
            .map(|((close, low), previous)| close - low.min(previous));
        let range = previous.zip(high).zip(low)
            .map(|((previous, high), low)| high.max(previous) - low.min(previous));
        s.history.push_back((pressure, range));
        let end = i + 1;
        if pressure.is_some_and(|value| value != 0.0) {
            s.last_pressure_end = end;
        }
        if range.is_some_and(|value| value != 0.0) {
            s.last_range_end = end;
        }

        for (window, period) in s.windows.iter_mut().zip(periods) {
            if i <= s.period_long.saturating_sub(period) {
                continue;
            }
            window.pressure.add(pressure);
            window.range.add(range);
            if i >= s.period_long {
                let start = end.saturating_sub(period);
                if s.last_pressure_end <= start {
                    window.pressure.sum = 0.0;
                }
                if s.last_range_end <= start {
                    window.range.sum = 0.0;
                }
            }
        }
        if i < s.period_long {
            return None;
        }
        let [short, medium, long] = s.windows;
        let len = s.history.len();
        for (window, period) in s.windows.iter_mut().zip(periods) {
            if period <= len {
                let (pressure, range) = s.history[len - period];
                window.pressure.remove(pressure);
                window.range.remove(range);
            }
        }
        if len == periods.into_iter().max().unwrap() {
            s.history.pop_front();
        }

        let point = ((long.ratio(s.period_long)? + 2.0 * medium.ratio(s.period_medium)?
            + 4.0 * short.ratio(s.period_short)?) * 100.0) / 7.0;
        point.is_finite().then_some(point)
    }
);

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

    fn remove(&mut self, outgoing: Option<f64>) {
        if let Some(value) = outgoing {
            self.sum -= value;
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
    fn streaming_ultosc_keeps_rolling_totals_after_an_extreme_price_expires() {
        let prices = [
            1., 1e12, 1.2, 2.4, 3.5, 2.2, 1.1, 4.5, 3.3, 5.1, 2.5, 3.8, 4.1,
        ];
        let high = prices.map(|p| Some(p + 1.));
        let low = prices.map(|p| Some(p - 1.));
        let close = prices.map(Some);
        let mut state = stream::Ultosc::new(2, 3, 4);
        state.initialize(&high[..12], &low[..12], &close[..12]);
        let expected = 49.308714088832964;
        assert_eq!(state.preview(high[12], low[12], close[12]), Some(expected));
        assert_eq!(state.commit(high[12], low[12], close[12]), Some(expected));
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
