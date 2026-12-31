use super::momentum::{runs, Strength};

/// Connors RSI combines price RSI, streak RSI and the rank of the latest return.
pub fn crsi(
    c: &[Option<f64>],
    period: usize,
    streak_period: usize,
    rank_period: usize,
) -> Vec<Option<f64>> {
    let mut result = vec![None; c.len()];
    if !(2..=100_000).contains(&period)
        || !(2..=100_000).contains(&streak_period)
        || !(2..=10_000).contains(&rank_period)
        || rank_period >= c.len()
    {
        return result;
    }
    runs([c], |r| {
        if r.len() <= rank_period + 1 {
            return;
        }
        let closes = &c[r.clone()];
        let rank = super::percentrank(&super::rocp(closes, 1), rank_period);
        let mut price = Strength::new(period);
        let mut trend = Strength::new(streak_period);
        let mut streak: f64 = 0.;
        for i in 1..closes.len() {
            let diff = closes[i].unwrap() - closes[i - 1].unwrap();
            let next = if diff > 0. {
                streak.max(0.) + 1.
            } else if diff < 0. {
                streak.min(0.) - 1.
            } else {
                0.
            };
            let a = price.update(diff);
            let b = if i > 1 {
                trend.update(next - streak)
            } else {
                None
            };
            streak = next;
            if let (Some(x), Some(y), Some(z)) = (a, b, rank[i]) {
                result[r.start + i] = Some((x + y + z) / 3.);
            }
        }
    });
    result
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
            assert_indicator("crsi", symbol, &crsi(&c, 3, 2, 100));
        }
    }

    super::super::momentum::flat_after_gap!(
        crsi_counts_flat_returns_as_zero_rank,
        4,
        100. / 3.,
        |x| { crsi(&x, 2, 2, 3) }
    );
}
