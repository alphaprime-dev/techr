/// Return the Chande Momentum Oscillator using Wilder-smoothed gains and losses.
pub fn cmo(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    compute(data.iter().map(|v| v.filter(|x| x.is_finite())), period)
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`cmo`].
    pub fn cmo(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        if period < 2 || period >= self.0.len() {
            return None;
        }
        Some((compute(self.0.iter().copied().map(Some), period), period))
    }
}

fn compute<T: Default + From<f64> + Copy>(
    rows: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
) -> Vec<T> {
    let mut out = vec![T::default(); rows.len()];
    if period < 2 || period >= rows.len() {
        return out;
    }
    let inv = (period as f64).recip();
    let scale = period as f64 - 1.;
    let score = |up: f64, down: f64| {
        T::from(if up + down == 0. {
            0.
        } else {
            100. * ((up - down) / (up + down))
        })
    };
    let mut rows = rows.zip(&mut out);
    // Seed each uninterrupted run with the first period of price changes.
    'runs: while let Some(mut previous) = rows.find_map(|(price, _)| price) {
        let (mut up, mut down) = (0., 0.);
        for _ in 1..period {
            let Some((Some(price), _)) = rows.next() else {
                continue 'runs;
            };
            let delta = price - previous;
            previous = price;
            up += delta.max(0.);
            down += (-delta).max(0.);
        }
        for (price, value) in rows.by_ref() {
            let Some(price) = price else {
                break;
            };
            let delta = price - previous;
            previous = price;
            up = (up + delta.max(0.)) * inv;
            down = (down + (-delta).max(0.)) * inv;
            *value = score(up, down);
            up *= scale;
            down *= scale;
        }
    }
    out
}

composite_stream!(
    Cmo,
    (value),
    (period: usize = 14 => DEFAULT_PERIOD), 1,
    {
        previous: Option<f64> = None,
        count: usize = 0,
        up: f64 = 0.,
        down: f64 = 0.,
    },
    |s| {
        if s.period < 2 {
            return None;
        }
        let Some(price) = value.filter(|x| x.is_finite()) else {
            s.reset();
            return None;
        };
        let delta = price - s.previous.replace(price)?;
        s.up += delta.max(0.);
        s.down += (-delta).max(0.);
        s.count += 1;
        if s.count < s.period {
            return None;
        }
        let inv = (s.period as f64).recip();
        let up = s.up * inv;
        let down = s.down * inv;
        s.up = up * (s.period as f64 - 1.);
        s.down = down * (s.period as f64 - 1.);
        Some(if up + down == 0. {
            0.
        } else {
            100. * ((up - down) / (up + down))
        })
    }
);

#[cfg(test)]
mod tests {

    #[test]
    fn stream_tracks_changes_across_gaps_and_reinitialization() {
        let mut data: Vec<_> = (0..100)
            .map(|i| Some(((i * 13) % 29) as f64 / 5.))
            .collect();
        data[48] = None;
        let expected = super::cmo(&data, 14);
        let mut state = super::stream::Cmo::default();
        for (i, &v) in data.iter().enumerate() {
            state.preview(999.);
            let point = expected[i];
            assert_eq!(state.preview(v), point);
            assert_eq!(state.commit(v), point);
        }
        assert_eq!(state.initialize(&data), expected);
    }
}
