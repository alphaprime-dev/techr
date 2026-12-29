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
    if matches!(kind, MaType::Sma | MaType::Default) && max <= 128 {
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
    let longest = kind.apply(data, max);
    let Some(start) = longest.iter().position(Option::is_some) else {
        return;
    };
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
        let mut values = kind.apply(data, period);
        let Some(warmup) = values.iter().position(Option::is_some) else {
            continue;
        };
        // Seed recursive averages relative to the common first output row.
        let offset = if matches!(kind, MaType::Sma | MaType::Default) {
            0
        } else {
            start.saturating_sub(warmup)
        };
        if offset > 0 {
            values = kind.apply(&data[offset..], period);
        }
        for &i in indices {
            out[i] = values[i - offset];
        }
    }
}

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
