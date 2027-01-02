# Indicator guidelines

- **Use one Rust file per indicator.** Under `core/src/indicators/`, name the
  file after the public function (e.g. `rma.rs`). Put each candlestick pattern
  in `candles/<pattern>.rs` (e.g. `candles/cdldoji.rs`). Register the indicator
  in the corresponding `mod.rs`.
- **Keep each indicator's code together.** Put its nullable and dense
  implementations, output components (e.g. the MACD signal line), and
  indicator-specific tests in the same file. Share common calculations
  without grouping distinct indicators in one file.
- **Keep outputs aligned with inputs.** Return one value per row. Use Rust
  `None` (Polars `null`, JavaScript `NaN`) when a value is unavailable, including during warm-up.
  Preserve valid zeros.
- **Preserve precision.** Do not round intermediate values or indicator outputs.
- **Test real data and edge cases.** Add regression tests using the TSLA and
  005930 fixtures and expected values in `data/expected/`. Follow the warm-up
  and gap handling of any indicators you reuse. Test the first valid output,
  recovery after gaps, and relevant cases such as flat inputs or zero denominators.

## Adding a streaming indicator

- Keep the [stream](streaming.md) beside the batch function and re-export its
  type through `indicators::stream`. Use `composite_stream!` for a custom
  update step and `History` for lookbacks shared with previews. Write a dedicated struct
  when the indicator needs a different initialization or preview strategy.
- Share the calculation and preserve the order of floating-point operations.
  Compare `preview` and `commit` with the batch result for the same history,
  including after gaps and when a large outlier leaves the window.
- Define defaults in Rust. Prefer TA-Lib defaults where available and use
  market conventions otherwise. Register the [WASM binding](../wasm/indicators.txt)
  in argument order. Each row contains the batch name, Rust type, inputs,
  options and outputs, followed by any read-only stream properties.
  Use `?` for an optional trailing input, `!` for floats and `#` for MA selectors.
  Write `periods=jaw_period+teeth_period+lips_period` to group flat JS options
  into a Rust array, or `var:variance` to give a batch function a JS alias.
