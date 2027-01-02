# Streaming indicators

Use one stream per price series and indicator configuration. Feed completed
candles in chronological order. You can start empty or load history with
`initialize`, which replaces the previous state and returns the full result.

```rust
use techr_core::stream::Ema;

fn main() {
    let mut ema = Ema::new(3);
    ema.initialize(&[Some(10.0), Some(12.0), Some(14.0)]);
    assert_eq!(ema.preview(16.0), Some(14.0));
    assert_eq!(ema.preview(18.0), Some(15.0));
    assert_eq!(ema.commit(18.0), Some(15.0));
}
```

The same candle can have many previews. Only `commit` advances the stream.
Calling it twice counts two candles, even when the prices match.

```js
import { stream } from 'techr'

const ema = new stream.EMA({ period: 3 })
try {
  ema.initialize([10, 12, 14])
  ema.preview(16) // 14
  ema.commit(18)  // 15
} finally {
  ema.free()
}
```

Call `reset()` to clear history and keep the settings. If an earlier candle
changes, call `initialize` again with the corrected history. Preserve missing
bars with Rust `None` or JavaScript `NaN`. Each indicator follows its batch
rules for warm-up and recovery.

## Chart alignment

- **Ichimoku** places the lagging span before the current bar and the two
  leading spans after it. Use `displacement()` in Rust or `displacement` in
  JavaScript for the offset in bars. When the history first reaches the base
  period (26 bars by default), call `initialize` with all bars to fill earlier
  conversion values and any shorter leading span B.
- **NVI and PVI** hide their initial value until the second bar. If the first
  close and volume are present, call `initialize` with both bars to populate
  the first index value (1000).
- **MACD** with equal fast and slow periods needs a refresh when the history
  first reaches that period. Call `initialize` to set the MACD line to zero
  for every bar with a closing price.
- **WMA** caps its period at the available history. If you display a shorter
  history, refresh the full result as it grows until the window fills.
  This also applies to MA with WMA selected, KDJ with a weighted K or D,
  and MACDEXT with a weighted signal. After a gap, KDJ and MACDEXT start
  a new run, so refresh while the selected average warms up again.
