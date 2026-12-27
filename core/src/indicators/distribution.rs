use crate::utils::for_each_finite_run;

pub fn avgdev(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 {
        return out;
    }
    for_each_finite_run(data, period, |start, x| {
        for (i, w) in x.windows(period).enumerate() {
            let mean = w.iter().sum::<f64>() / period as f64;
            out[start + i + period - 1] =
                Some(w.iter().map(|v| (v - mean).abs()).sum::<f64>() / period as f64);
        }
    });
    out
}

pub fn median(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    quantile(data, period, None)
}

/// Nearest-rank percentile on a scale from 0 to 100.0
pub fn percentile(data: &[Option<f64>], period: usize, percentile: f64) -> Vec<Option<f64>> {
    quantile(data, period, Some(percentile))
}

fn quantile(data: &[Option<f64>], period: usize, p: Option<f64>) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 || period > data.len() || p.is_some_and(|v| !(0.0..=100.0).contains(&v)) {
        return out;
    }
    let rank = p.map_or(period / 2, |v| {
        ((v * period as f64 / 100.0).ceil() as usize).saturating_sub(1)
    });
    let average = p.is_none() && period.is_multiple_of(2);
    let mut sorted = Vec::with_capacity(period);
    for_each_finite_run(data, period, |start, x| {
        sorted.clear();
        sorted.extend_from_slice(&x[..period]);
        sorted.sort_unstable_by(f64::total_cmp);
        for i in period - 1..x.len() {
            if i >= period {
                let old = x[i - period];
                let new = x[i];
                if new != old {
                    let from = sorted.partition_point(|&v| v < old);
                    let to = sorted.partition_point(|&v| v < new);
                    if new > old {
                        sorted.copy_within(from + 1..to, from);
                        sorted[to - 1] = new;
                    } else {
                        sorted.copy_within(to..from, to + 1);
                        sorted[to] = new;
                    }
                }
            }
            out[start + i] = Some(if average {
                (sorted[rank] + sorted[rank - 1]) * 0.5
            } else {
                sorted[rank]
            });
        }
    });
    out
}

/// Share of the preceding prices strictly below the current price, in percent.
pub fn percentrank(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 || period >= data.len() {
        return out;
    }
    for_each_finite_run(data, period + 1, |start, x| {
        for i in period..x.len() {
            let less = x[i - period..i].iter().filter(|&&v| v < x[i]).count();
            out[start + i] = Some(100.0 * less as f64 / period as f64);
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_windows_distinguish_median_from_nearest_rank_after_a_gap() {
        let data = [
            Some(8.0),
            Some(2.0),
            Some(2.0),
            Some(4.0),
            None,
            Some(1.0),
            Some(3.0),
            Some(2.0),
            Some(4.0),
        ];
        for (values, first, last) in [
            (median(&data, 4), 3.0, 2.5),
            (percentile(&data, 4, 50.0), 2.0, 2.0),
        ] {
            assert_eq!(&values[..3], &[None; 3]);
            assert_eq!(values[3], Some(first));
            assert_eq!(&values[4..8], &[None; 4]);
            assert_eq!(values[8], Some(last));
        }
        assert_eq!(percentrank(&data, 3)[3], Some(200.0 / 3.0));
        assert_eq!(percentrank(&data, 3)[8], Some(100.0));
        assert_eq!(avgdev(&data, 4)[8], Some(1.0));
    }
}
