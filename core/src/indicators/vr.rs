/// Volume Ratio (VR)
pub fn vr(closes: &[Option<f64>], volumes: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let len = closes.len();
    if len != volumes.len() || period == 0 || len <= period {
        return vec![None; len];
    }

    // Each bucket stays below the largest consecutive integer representable by f64.
    let limit = (1_u64 << f64::MANTISSA_DIGITS) as f64 / period as f64;
    if volumes
        .iter()
        .flatten()
        .all(|&volume| volume >= 0.0 && volume < limit && volume.fract() == 0.0)
    {
        volume_ratio::<false>(closes, volumes, period)
    } else {
        volume_ratio::<true>(closes, volumes, period)
    }
}

fn volume_ratio<const COMPENSATE: bool>(
    closes: &[Option<f64>],
    volumes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let len = closes.len();
    let mut result = vec![None; len];
    let mut window: Vec<Option<[f64; 3]>> = vec![None; period];
    let mut up = VolumeSum::default();
    let mut down = VolumeSum::default();
    let mut flat = VolumeSum::default();
    let mut valid_count = 0;

    for i in 1..len {
        let slot = &mut window[(i - 1) % period];
        if let Some([outgoing_up, outgoing_down, outgoing_flat]) = slot.take() {
            up.remove::<COMPENSATE>(outgoing_up);
            down.remove::<COMPENSATE>(outgoing_down);
            flat.remove::<COMPENSATE>(outgoing_flat);
            valid_count -= 1;
        }

        let (Some(close), Some(prev_close), Some(volume)) = (closes[i], closes[i - 1], volumes[i])
        else {
            continue;
        };
        let [up_volume, down_volume, flat_volume] = if close > prev_close {
            [volume, 0.0, 0.0]
        } else if close < prev_close {
            [0.0, volume, 0.0]
        } else {
            [0.0, 0.0, volume]
        };
        *slot = Some([up_volume, down_volume, flat_volume]);
        up.add::<COMPENSATE>(up_volume);
        down.add::<COMPENSATE>(down_volume);
        flat.add::<COMPENSATE>(flat_volume);
        valid_count += 1;

        if valid_count == period {
            let half_flat = flat.total::<COMPENSATE>() * 0.5;
            let denominator = down.total::<COMPENSATE>() + half_flat;
            if denominator != 0.0 {
                result[i] = Some((up.total::<COMPENSATE>() + half_flat) / denominator * 100.0);
            }
        }
    }

    result
}

#[derive(Default)]
struct VolumeSum {
    sum: f64,
    correction: f64,
    nonzero_count: usize,
}

impl VolumeSum {
    fn add<const COMPENSATE: bool>(&mut self, volume: f64) {
        if !COMPENSATE {
            self.sum += volume;
        } else if volume != 0.0 {
            self.nonzero_count += 1;
            self.accumulate(volume);
        }
    }

    fn remove<const COMPENSATE: bool>(&mut self, volume: f64) {
        if !COMPENSATE {
            self.sum -= volume;
        } else if volume != 0.0 {
            self.nonzero_count -= 1;
            if self.nonzero_count == 0 {
                *self = Self::default();
            } else {
                self.accumulate(-volume);
            }
        }
    }

    fn total<const COMPENSATE: bool>(&self) -> f64 {
        if COMPENSATE {
            self.sum + self.correction
        } else {
            self.sum
        }
    }

    fn accumulate(&mut self, volume: f64) {
        // Keep small contributions when a much larger volume enters or leaves the window.
        let next = self.sum + volume;
        self.correction += if self.sum.abs() >= volume.abs() {
            (self.sum - next) + volume
        } else {
            (volume - next) + self.sum
        };
        self.sum = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_vr() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let close = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let volume = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let result = vr(&close, &volume, 20);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/vr_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "VR test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_vr_gap_invalidates_window_until_full_pairwise_window_returns() {
        let closes = vec![
            Some(10.0),
            Some(11.0),
            Some(10.0),
            None,
            Some(10.0),
            Some(11.0),
        ];
        let volumes = vec![Some(1.0), Some(3.0), Some(2.0), None, Some(4.0), Some(5.0)];

        let result = vr(&closes, &volumes, 2);

        assert_eq!(result, vec![None, None, Some(150.0), None, None, None]);
    }

    #[test]
    fn test_vr_is_missing_on_zero_volume_or_consecutive_rises() {
        let closes = [4.0, 3.0, 2.0, 3.0, 4.0, 4.0, 3.0].map(Some);
        let zero_volumes = [Some(0.0); 7];
        let volumes = [0.0, 0.1, 0.2, 1.0, 1.0, 2.0, 3.0].map(Some);

        assert_eq!(vr(&closes, &zero_volumes, 2), [None; 7]);
        assert_eq!(
            round_vec(vr(&closes, &volumes, 2), 8),
            [
                None,
                None,
                Some(0.0),
                Some(500.0),
                None,
                Some(200.0),
                Some(25.0)
            ]
        );
    }

    #[test]
    fn test_vr_keeps_the_remaining_down_volume_when_a_large_bar_leaves() {
        let closes = [4.0, 3.0, 2.0, 3.0].map(Some);
        let volumes = [0.0, 2.0_f64.powi(54), 1.0, 2.0].map(Some);

        assert_eq!(
            vr(&closes, &volumes, 2),
            [None, None, Some(0.0), Some(200.0)]
        );
    }
}
