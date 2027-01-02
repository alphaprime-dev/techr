/// Return Price Volume Trend by accumulating volume times the fractional change in close.
pub fn pvt(closes: &[Option<f64>], volumes: &[Option<f64>]) -> Vec<Option<f64>> {
    if closes.len() != volumes.len() {
        return vec![None; closes.len()];
    }
    pvt_iter(closes, volumes).collect()
}

/// Yield [`pvt`] values up to the shortest input length.
pub fn pvt_iter<'a, T: Copy + Into<Option<f64>>>(
    closes: &'a [T],
    volumes: &'a [T],
) -> impl Iterator<Item = Option<f64>> + 'a {
    let mut state = stream::Pvt::new();
    closes
        .iter()
        .zip(volumes)
        .map(move |(&c, &v)| state.commit(c, v))
}

composite_stream!(
    Pvt, (close, volume), (), 1,
    { total: f64 = 0., previous: f64 = 0. },
    |s| {
        let current = close.filter(|v| v.is_finite());
        let previous = std::mem::replace(&mut s.previous, current.unwrap_or(0.));
        let close = current?;
        let volume = volume.filter(|v| v.is_finite())?;
        if previous != 0. {
            s.total += ((close - previous) / previous) * volume;
        }
        Some(s.total)
    }
);

#[cfg(test)]
mod stream_tests {
    #[test]
    fn preview_and_commit_match_history_across_gaps() {
        let mut values = [2., 4., 3., 0., 2., 3., 2., 4., 5., 3., 6., 4., 5., 7.].map(Some);
        values[4] = None;
        let low = values.map(|x| x.map(|v| v * 0.5));

        let expected = super::pvt(&values, &low);
        let mut state = super::stream::Pvt::new();
        assert_eq!(state.initialize(&values, &low), expected);
        state.reset();
        for i in 0..values.len() {
            let expected = super::pvt(&values[..=i], &low[..=i]);
            let point = expected[i];
            assert_eq!(state.preview(values[i], low[i]), point);
            assert_eq!(state.commit(values[i], low[i]), point);
        }
    }
}
