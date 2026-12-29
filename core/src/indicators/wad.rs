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

pub mod stream {
    #[derive(Clone, Default)]
    pub struct Wad {
        previous: Option<f64>,
        total: f64,
    }

    impl Wad {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn reset(&mut self) {
            *self = Self::new();
        }

        pub fn initialize(
            &mut self,
            highs: &[Option<f64>],
            lows: &[Option<f64>],
            closes: &[Option<f64>],
        ) -> Vec<Option<f64>> {
            self.reset();
            if highs.len() != lows.len() || highs.len() != closes.len() {
                return vec![None; highs.len()];
            }
            (0..highs.len())
                .map(|i| self.commit(highs[i], lows[i], closes[i]))
                .collect()
        }

        pub fn preview(
            &self,
            h: impl Into<Option<f64>>,
            l: impl Into<Option<f64>>,
            c: impl Into<Option<f64>>,
        ) -> Option<f64> {
            self.clone().commit(h, l, c)
        }

        pub fn commit(
            &mut self,
            h: impl Into<Option<f64>>,
            l: impl Into<Option<f64>>,
            c: impl Into<Option<f64>>,
        ) -> Option<f64> {
            let current = c.into().filter(|x| x.is_finite());
            let before = std::mem::replace(&mut self.previous, current);
            let close = current?;
            let high = h.into().filter(|x| x.is_finite())?;
            let low = l.into().filter(|x| x.is_finite())?;
            let prev = before.unwrap_or(close);
            if close > prev {
                self.total += close - low.min(prev);
            } else if close < prev {
                self.total += close - high.max(prev);
            }
            Some(self.total)
        }
    }
}

#[test]
fn preview_does_not_accumulate_wad() {
    let mut wad = stream::Wad::new();
    assert_eq!(wad.commit(9., 5., 7.), Some(0.));
    assert_eq!(wad.preview(10., 6., 9.), Some(3.));
    assert_eq!(wad.commit(10., 6., 9.), Some(3.));
    assert_eq!(wad.commit(10., 4., 5.), Some(-2.));
}
