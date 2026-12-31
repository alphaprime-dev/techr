/// Choppiness over complete true-range windows, including the preceding close.
/// Flat ranges and periods below two are unavailable.
pub fn chop(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let mut result = vec![None; high.len()];
    if high.len() != low.len() || high.len() != close.len() || period < 2 || period >= high.len() {
        return result;
    }
    let log_period = (period as f64).ln();
    crate::utils::for_each_rolling_block(
        high.len() - 1,
        period,
        |i| {
            let h = high[i + 1]?;
            let l = low[i + 1]?;
            let p = close[i]?;
            let c = close[i + 1]?;
            (h.is_finite() && l.is_finite() && p.is_finite() && c.is_finite()).then_some((
                h,
                l,
                h.max(p) - l.min(p),
            ))
        },
        |(h, l, t), (high, low, tr)| (h.max(high), l.min(low), t + tr),
        |i, (h, l, total)| {
            result[i + 1] =
                (h > l && total > 0.0).then(|| 100.0 * ((total / (h - l)).ln() / log_period));
        },
    );
    result
}

#[derive(Clone, Default)]
pub(super) struct Choppiness {
    previous: Option<Option<f64>>,
    window: super::statistics::Block<(f64, f64, f64)>,
}

impl Choppiness {
    pub(super) fn next(
        &mut self,
        high: Option<f64>,
        low: Option<f64>,
        close: Option<f64>,
        period: usize,
        include_gap: bool,
    ) -> Option<(f64, f64, f64)> {
        let prev = self.previous.replace(close)?;
        let value = (|| {
            let h = high.filter(|x| x.is_finite())?;
            let l = low.filter(|x| x.is_finite())?;
            let p = prev.filter(|x| x.is_finite())?;
            close.filter(|x| x.is_finite())?;
            let top = h.max(p);
            let bottom = l.min(p);
            let (high, low) = if include_gap { (top, bottom) } else { (h, l) };
            Some((high, low, top - bottom))
        })();
        self.window.update(period, value, |(h, l, t), (x, y, tr)| {
            (h.max(x), l.min(y), t + tr)
        })
    }
}

composite_stream!(
    Chop,
    (high, low, close), (period: usize = 14 => DEFAULT_PERIOD), 1,
    { state: super::Choppiness = Default::default() },
    |s| {
        if s.period < 2 {
            return None;
        }
        let (h, l, total) = s.state.next(high, low, close, s.period, false)?;
        (h > l && total > 0.).then(|| 100. * ((total / (h - l)).ln() / (s.period as f64).ln()))
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_chop() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let high = load_data_nullable(&path, "h");
            let low = load_data_nullable(&path, "l");
            let close = load_data_nullable(&path, "c");
            assert_indicator("chop", symbol, &chop(&high, &low, &close, 20));
        }
    }

    #[test]
    fn test_chop_recovers_only_after_complete_true_range_windows() {
        let price = [
            Some(1.),
            Some(2.),
            Some(3.),
            None,
            Some(5.),
            Some(6.),
            Some(7.),
        ];
        assert_eq!(
            chop(&price, &price, &price, 2),
            vec![None, None, Some(100.), None, None, None, Some(100.)]
        );
    }

    #[test]
    fn test_chop_flat_range_is_unavailable() {
        let data = [Some(1.); 3];
        for period in [1, 2] {
            assert_eq!(chop(&data, &data, &data, period), vec![None; 3]);
        }
    }
}
