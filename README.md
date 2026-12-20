# Techr

Techr is a library for technical analysis written in Rust.

## Interpreting indicator values

Results keep the input row positions, including warm-up rows. Rust uses `Option<f64>`:
`None` (Polars `null`) means the value is unavailable. `Some(0.0)` is a valid result.
For example, ROC is zero when the price is unchanged from a nonzero reference price
and null when the reference price is zero.

| Indicator | Behavior |
| --- | --- |
| SMA | Requires a full window of consecutive valid inputs. A gap affects every window containing it. |
| EMA and EMA signal lines | Count valid observations during warm-up. Gaps produce null without resetting the count or the average. |
| OBV | Once initialized on the first bar, keeps its running total across gaps. Updates resume when the current and previous closes and current volume are available. |
| CCI | A window of identical typical prices gives null because the mean deviation is zero. |
| Bollinger Bands | When all closes in the window are equal, all three bands equal that close. |
| EOM | Zero-volume bars yield null and do not advance the line or signal averaging window. Their high-low midpoint still serves as the next bar’s reference. |

When detecting crossovers, require both lines on both adjacent bars so a gap cannot
create a signal.

Keep full precision until display. To check a last-bar update,
compare each line and its signal with the final row of a full calculation using the
same history. Check crossover decisions too. For whole series, match null positions exactly and compare numeric
values within tolerance.
