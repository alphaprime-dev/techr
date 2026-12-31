use super::ulcer::drawdown_squared;
use crate::utils::{for_each_rolling_block, map_window_chunks};

/// Return the root mean square of percentage drawdowns from each bar's trailing peak.
pub fn ulcer_roll(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period < 2 || period > data.len() {
        return vec![None; data.len()];
    }
    let drawdowns = map_window_chunks(data, period, |_, data, out| {
        for_each_rolling_block(
            data.len(),
            period,
            |i| data[i].filter(|x| x.is_finite()),
            f64::max,
            |i, peak| out[i + 1 - period] = Some(drawdown_squared(data[i].unwrap(), peak)),
        );
    });
    map_window_chunks(&drawdowns, period, |_, data, out| {
        for_each_rolling_block(
            data.len(),
            period,
            |i| data[i],
            |a, b| a + b,
            |i, sum| out[i + 1 - period] = Some((sum / period as f64).sqrt()),
        );
    })
}

composite_stream!(
    UlcerRoll,
    use super::super::statistics::Block;
    (data), (period: usize = 14 => DEFAULT_PERIOD), 1,
    {
        peaks: Block<f64> = Block::default(),
        drawdowns: Block<f64> = Block::default(),
        warmup: usize = 0,
    },
    |s| {
        if s.period < 2 {
            return None;
        }
        let price = data.filter(|v| v.is_finite());
        let peak = s.peaks.update(s.period, price, f64::max);
        s.warmup += 1;
        if s.warmup < s.period {
            return None;
        }
        let drawdown = price.zip(peak).map(|(v, p)| super::drawdown_squared(v, p));
        let sum = s.drawdowns.update(s.period, drawdown, |a, b| a + b)?;
        Some((sum / s.period as f64).sqrt())
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ulcer_roll_retains_the_previous_peak_and_restarts_after_a_gap() {
        let prices = [
            Some(10.),
            Some(5.),
            Some(5.),
            None,
            Some(2.),
            Some(2.),
            Some(2.),
        ];

        assert_eq!(
            ulcer_roll(&prices, 2),
            [
                None,
                None,
                Some(1250.0_f64.sqrt()),
                None,
                None,
                None,
                Some(0.)
            ]
        );
    }
}
