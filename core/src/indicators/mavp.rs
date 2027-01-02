use super::MaType;

/// Variable-period moving average, with periods truncated and clamped to the supplied bounds.
pub fn mavp(
    data: &[Option<f64>],
    periods: &[Option<f64>],
    min: usize,
    max: usize,
    kind: MaType,
) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if periods.len() != data.len() || min == 0 || max < min || max > 10000 {
        return out;
    }
    if kind == MaType::Identity || max == 1 {
        for (i, p) in periods.iter().enumerate() {
            if p.is_some_and(f64::is_finite) {
                out[i] = data[i].filter(|x| x.is_finite());
            }
        }
        return out;
    }
    // Short SMA windows are cheaper to sum directly than to materialize every period.
    if matches!(kind, MaType::Sma | MaType::Default) && max <= DIRECT_SMA_LIMIT {
        crate::utils::for_each_finite_run(data, max, |offset, prices| {
            for end in max..=prices.len() {
                let i = offset + end - 1;
                if let Some(p) = periods[i].filter(|x| x.is_finite()) {
                    let len = (p as usize).clamp(min, max);
                    out[i] = Some(prices[end - len..end].iter().sum::<f64>() / len as f64);
                }
            }
        });
        return out;
    }
    let mut start = 0;
    for run in data.split(|x| !x.is_some_and(f64::is_finite)) {
        let end = start + run.len();
        if !run.is_empty() {
            mavp_run(
                run,
                &periods[start..end],
                min,
                max,
                kind,
                &mut out[start..end],
            );
        }
        start = end + 1;
    }
    out
}

fn mavp_run(
    data: &[Option<f64>],
    periods: &[Option<f64>],
    min: usize,
    max: usize,
    kind: MaType,
    out: &mut [Option<f64>],
) {
    let start = kind.lookback(max);
    if start >= data.len() {
        return;
    }
    let longest = kind.smooth(data, max);
    let mut groups = vec![Vec::new(); max - min + 1];
    for (i, p) in periods.iter().enumerate() {
        if let Some(p) = p.filter(|x| x.is_finite()) {
            if longest[i].is_some() {
                groups[(p as usize).clamp(min, max) - min].push(i);
            }
        }
    }
    for (j, indices) in groups.iter().enumerate() {
        if indices.is_empty() {
            continue;
        }
        let period = min + j;
        if period == max || period == 1 {
            let source = if period == max { &longest[..] } else { data };
            for &i in indices {
                out[i] = source[i];
            }
            continue;
        }
        // Keep the full rolling history for SMA to preserve rounding order.
        let (values, offset) = if matches!(kind, MaType::Sma | MaType::Default) {
            (kind.smooth(data, period), 0)
        } else {
            kind.aligned(data, period, start)
        };
        for &i in indices {
            out[i] = values[i - offset];
        }
    }
}

const DIRECT_SMA_LIMIT: usize = 128;
const MAX_CACHED_PERIODS: usize = 128;

fn initialize(
    state: &mut stream::Mavp,
    data: &[Option<f64>],
    periods: &[Option<f64>],
    min: usize,
    max: usize,
    kind: MaType,
) -> Vec<Option<f64>> {
    if max.saturating_sub(min) < MAX_CACHED_PERIODS {
        return data
            .iter()
            .zip(periods)
            .map(|(&x, &p)| state.commit(x, p))
            .collect();
    }
    // Group historical selections by period to avoid replaying the entire
    // run on every eviction. Only the final finite run affects future bars.
    let out = mavp(data, periods, min, max, kind);
    let start = data
        .iter()
        .rposition(|x| !x.is_some_and(f64::is_finite))
        .map_or(0, |i| i + 1);
    if let Some((&last, prefix)) = data[start..].split_last() {
        for &price in prefix {
            state.commit(price, None);
        }
        state.commit(last, periods[data.len() - 1]);
    }
    out
}

composite_stream!(
    Mavp,
    seed initialize;
    use super::super::momentum::Smoother;
    use crate::MaType;
    use crate::indicators::history::History;
    (data, periods),
    (min_period: usize = 2 => DEFAULT_MIN_PERIOD, max_period: usize = 30 => DEFAULT_MAX_PERIOD,
     ma_type: MaType = MaType::Sma => DEFAULT_MA_TYPE), 1,
    {
        count: usize = 0,
        prices: History<f64> = History::new(),
        averages: Vec<Smoother> = Vec::new(),
        active: Vec<(usize, Smoother)> = Vec::new()
    },
    |s| {
        let (min, max, kind) = (s.min_period, s.max_period, s.ma_type);
        if min == 0 || max < min || max > 10000 {
            return None;
        }
        let Some(price) = data.filter(|x| x.is_finite()) else {
            s.reset();
            return None;
        };
        let selected = periods.filter(|p| p.is_finite()).map(|p| (p as usize).clamp(min, max));
        if kind == MaType::Identity || max == 1 {
            return selected.map(|_| price);
        }
        let sma = matches!(kind, MaType::Sma | MaType::Default);
        if sma && max <= super::DIRECT_SMA_LIMIT {
            s.prices.push_back(price);
            if s.prices.len() < max {
                return None;
            }
            let value = selected.map(|p| s.prices.range(max - p..max).sum::<f64>() / p as f64);
            s.prices.pop_front();
            return value;
        }

        let i = s.count;
        s.count += 1;
        let first = kind.lookback(max);
        let offset = |p| if sma { 0 } else { first.saturating_sub(kind.lookback(p)) };

        // Small ranges can update every smoother. For a wide range, retain
        // recently requested periods so switching back does not replay the run.
        let wide = max - min >= super::MAX_CACHED_PERIODS;
        let from = if wide { max } else { min };
        if s.averages.is_empty() {
            s.averages = (from..=max).map(|p| Smoother::new(kind, p)).collect();
        }
        let mut result = None;
        if wide {
            if let Some(p) = selected.filter(|&p| p < max && i >= first) {
                if let Some(pos) = s.active.iter().position(|(old, _)| *old == p) {
                    s.active[pos..].rotate_left(1);
                } else {
                    if s.active.len() == super::MAX_CACHED_PERIODS - 1 {
                        s.active.remove(0);
                    }
                    let mut average = Smoother::new(kind, p);
                    let retained_start = i - s.prices.len();
                    let start = offset(p).saturating_sub(retained_start);
                    for &v in s.prices.range(start..s.prices.len()) {
                        average.update(Some(v));
                    }
                    s.active.push((p, average));
                }
            }
            // Finite windows need at most the longest lookback before this bar.
            // Recursive smoothers need the full run to seed an uncached period.
            if (sma || matches!(kind, MaType::Wma | MaType::Trima | MaType::Alma | MaType::Hma))
                && s.prices.len() == first {
                s.prices.pop_front();
            }
            s.prices.push_back(price);
            for (p, average) in &mut s.active {
                let value = average.update(Some(price));
                if selected == Some(*p) { result = value; }
            }
        }
        for (p, average) in (from..=max).zip(&mut s.averages) {
            if i < offset(p) {
                continue;
            }
            let value = average.update(Some(price));
            if selected == Some(p) {
                result = value;
            }
            if p == max {
                value?;
            }
        }
        selected.filter(|_| i >= first)?;
        result
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let c = load_data_nullable(&path, "c");
            let periods: Vec<_> = (0..c.len()).map(|i| Some((2 + i % 29) as f64)).collect();
            assert_indicator("mavp", symbol, &mavp(&c, &periods, 2, 30, MaType::Sma));
        }
    }

    #[test]
    fn variable_period_streams_realign_after_gaps_and_missing_periods() {
        let mut prices: Vec<_> = (0..240).map(|i| Some(((i * 7) % 23) as f64)).collect();
        let mut periods: Vec<_> = (0..240).map(|i| Some(((i / 3) % 12) as f64)).collect();
        prices[90] = None;
        periods[72] = None;
        periods[94] = Some(f64::INFINITY);
        for code in 0..=16 {
            let kind = MaType::from_code(code).unwrap();
            let mut state = stream::Mavp::new(1, 7, kind);
            assert_eq!(
                state.initialize(&prices, &periods),
                mavp(&prices, &periods, 1, 7, kind),
                "{kind:?}"
            );
        }
        for kind in [MaType::Sma, MaType::Ema, MaType::Wma] {
            let mut state = stream::Mavp::new(1, 129, kind);
            assert_eq!(
                state.initialize(&prices, &periods),
                mavp(&prices, &periods, 1, 129, kind),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn finite_windows_resume_after_wide_period_eviction() {
        let prices: Vec<_> = (0..600).map(|i| Some(100.1 + (i % 31) as f64)).collect();
        let periods: Vec<_> = (0..600).map(|i| Some((2 + i % 128) as f64)).collect();
        for kind in [
            MaType::Sma,
            MaType::Wma,
            MaType::Trima,
            MaType::Alma,
            MaType::Hma,
        ] {
            let expected = mavp(&prices, &periods, 2, 130, kind);
            let mut state = stream::Mavp::new(2, 130, kind);
            state.initialize(&prices[..300], &periods[..300]);
            for i in 300..600 {
                let value = state.preview(prices[i], periods[i]);
                assert_eq!(value, state.commit(prices[i], periods[i]));
                assert!(
                    (value.unwrap() - expected[i].unwrap()).abs() < 1e-8,
                    "{kind:?} row {i}"
                );
            }
        }
    }

    #[test]
    fn wide_period_rotation_continues_after_initialization() {
        let prices: Vec<_> = (0..700).map(|i| Some((i % 31) as f64)).collect();
        let periods: Vec<_> = (0..700).map(|i| Some((2 + i % 128) as f64)).collect();
        let expected = mavp(&prices, &periods, 2, 130, MaType::Ema);
        let mut state = stream::Mavp::new(2, 130, MaType::Ema);
        assert_eq!(
            state.initialize(&prices[..550], &periods[..550]),
            expected[..550]
        );
        for i in 550..700 {
            assert_eq!(state.preview(prices[i], periods[i]), expected[i]);
            assert_eq!(state.commit(prices[i], periods[i]), expected[i]);
        }
    }

    #[test]
    fn mavp_clamps_periods_and_waits_for_the_maximum_period() {
        let prices = [1., 2., 3., 4., 5.].map(Some);
        let periods = [2., 2., 1., 9., 2.9].map(Some);
        assert_eq!(
            mavp(&prices, &periods, 2, 3, MaType::Sma),
            [None, None, Some(2.5), Some(3.), Some(4.5)]
        );
    }

    #[test]
    fn mavp_reseeds_ema_after_short_and_complete_runs() {
        let prices = [Some(1.), Some(2.), Some(5.), Some(9.)];
        assert_eq!(
            mavp(&prices, &[Some(1.); 4], 1, 4, MaType::Ema),
            [None, None, None, Some(9.)]
        );
        let data = [&prices[..2], &[None], &prices, &[None], &prices].concat();
        let values = mavp(&data, &[Some(2.); 12], 2, 4, MaType::Ema);
        assert_eq!(&values[3..7], &[None, None, None, Some(7.)]);
        assert_eq!(&values[7..], &[None, None, None, None, Some(7.)]);
    }
}
