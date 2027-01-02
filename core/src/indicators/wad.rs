/// Return Williams Accumulation/Distribution by accumulating signed moves from the true low or
/// high.
pub fn wad(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    if highs.len() != lows.len() || highs.len() != closes.len() {
        return vec![None; highs.len()];
    }
    wad_iter(highs, lows, closes).collect()
}

/// Yield [`wad`] values up to the shortest input length.
pub fn wad_iter<'a, T: Copy + Into<Option<f64>>>(
    highs: &'a [T],
    lows: &'a [T],
    closes: &'a [T],
) -> impl Iterator<Item = Option<f64>> + 'a {
    let mut state = stream::Wad::new();
    highs
        .iter()
        .zip(lows)
        .zip(closes)
        .map(move |((&h, &l), &c)| state.commit(h, l, c))
}

composite_stream!(
    Wad, (h, l, c), (), 1,
    { total: f64 = 0., previous: Option<f64> = None },
    |s| {
        let current = c.filter(|x| x.is_finite());
        let before = std::mem::replace(&mut s.previous, current);
        let close = current?;
        let high = h.filter(|x| x.is_finite())?;
        let low = l.filter(|x| x.is_finite())?;
        let prev = before.unwrap_or(close);
        if close > prev {
            s.total += close - low.min(prev);
        } else if close < prev {
            s.total += close - high.max(prev);
        }
        Some(s.total)
    }
);

#[test]
fn preview_does_not_accumulate_wad() {
    let mut wad = stream::Wad::new();
    assert_eq!(wad.commit(9., 5., 7.), Some(0.));
    assert_eq!(wad.preview(10., 6., 9.), Some(3.));
    assert_eq!(wad.commit(10., 6., 9.), Some(3.));
    assert_eq!(wad.commit(10., 4., 5.), Some(-2.));
}
