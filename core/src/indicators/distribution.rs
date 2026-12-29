use crate::utils::{for_each_finite_run, map_window_chunks, WindowValue};

pub(super) trait Samples: WindowValue {
    fn runs(input: &[Self], window: usize, visit: impl FnMut(usize, &[f64]));
}

impl Samples for Option<f64> {
    fn runs(input: &[Self], window: usize, visit: impl FnMut(usize, &[f64])) {
        for_each_finite_run(input, window, visit);
    }
}

impl Samples for f64 {
    fn runs(input: &[Self], _: usize, mut visit: impl FnMut(usize, &[f64])) {
        visit(0, input);
    }
}

pub(super) fn distribution<T: Samples>(
    data: &[T],
    window: usize,
    compute: impl Fn(&[f64], &mut [T]) + Sync,
) -> Vec<T> {
    if window < 2 {
        return vec![T::default(); data.len()];
    }
    map_window_chunks(data, window, |_, input, rows| {
        T::runs(input, window, |start, x| {
            compute(x, &mut rows[start..start + x.len() + 1 - window]);
        });
    })
}

pub(super) fn quantile<T: Samples>(data: &[T], period: usize, p: Option<f64>) -> Vec<T> {
    if p.is_some_and(|v| !(0.0..=100.0).contains(&v)) {
        return vec![T::default(); data.len()];
    }
    let rank = p.map_or(period / 2, |v| {
        ((v * period as f64 / 100.0).ceil() as usize).saturating_sub(1)
    });
    let average = p.is_none() && period.is_multiple_of(2);
    distribution(data, period, |x, rows| {
        let mut sorted = x[..period].to_vec();
        sorted.sort_unstable_by(f64::total_cmp);
        for (j, row) in rows.iter_mut().enumerate() {
            let i = j + period - 1;
            if i >= period {
                let old = x[i - period];
                let new = x[i];
                if new != old {
                    // For short windows the two counts vectorize together in a
                    // single pass. Keep logarithmic searches for long windows.
                    let (from, to) = if period <= 128 {
                        let (mut from, mut to) = (0, 0);
                        for &v in &sorted {
                            from += usize::from(v < old);
                            to += usize::from(v < new);
                        }
                        (from, to)
                    } else {
                        (
                            sorted.partition_point(|&v| v < old),
                            sorted.partition_point(|&v| v < new),
                        )
                    };
                    if new > old {
                        sorted.copy_within(from + 1..to, from);
                        sorted[to - 1] = new;
                    } else {
                        sorted.copy_within(to..from, to + 1);
                        sorted[to] = new;
                    }
                }
            }
            *row = T::from(if average {
                (sorted[rank] + sorted[rank - 1]) * 0.5
            } else {
                sorted[rank]
            });
        }
    })
}
