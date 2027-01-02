use super::average_difference;

/// Return the Qstick indicator as the rolling mean of close minus open.
pub fn qstick(opens: &[Option<f64>], closes: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    average_difference(closes, opens, period)
}
composite_stream!(
    Qstick,
    use crate::stream::Adr;
    (opens, closes), (period: usize = 10 => DEFAULT_PERIOD), 1,
    {
        mean: Adr = Adr::new(period),
    },
    |s| {
        s.mean.commit(closes, opens)
    }
);
