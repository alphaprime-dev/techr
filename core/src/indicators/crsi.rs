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

composite_stream!(
    Crsi,
    use super::super::momentum::Strength;
    use crate::stream::Percentrank;
    (close),
    (period: usize = 3 => DEFAULT_PERIOD,
     streak_period: usize = 2 => DEFAULT_STREAK_PERIOD,
     rank_period: usize = 100 => DEFAULT_RANK_PERIOD), 1,
    {
        last: Option<f64> = None,
        streak: Option<f64> = None,
        price: Strength = Strength::new(period),
        trend: Strength = Strength::new(streak_period),
        rank: Percentrank = Percentrank::new(rank_period),
    },
    |s| {
        let Some(close) = close.filter(|x| x.is_finite()) else {
            s.reset();
            return None;
        };
        if !((2..=100_000).contains(&s.period)
            && (2..=100_000).contains(&s.streak_period)
            && (2..=10_000).contains(&s.rank_period))
        {
            return None;
        }

        let prev = s.last.replace(close)?;
        let diff = close - prev;
        let streak = s.streak.unwrap_or_default();
        let next = if diff > 0. {
            streak.max(0.) + 1.
        } else if diff < 0. {
            streak.min(0.) - 1.
        } else {
            0.
        };
        let a = s.price.update(diff);
        let b = s
            .streak
            .replace(next)
            .and_then(|prior| s.trend.update(next - prior));
        let c = s.rank.commit(crate::calc_rocp([close, prev]));
        Some((a? + b? + c?) / 3.)
    }
);
