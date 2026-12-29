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
  `None` (Polars `null`) when a value is unavailable, including during warm-up.
  Preserve valid zeros.
- **Preserve precision.** Do not round intermediate values or indicator outputs.
- **Test real data and edge cases.** Add regression tests using the TSLA and
  005930 fixtures and expected values in `data/expected/`. Follow the warm-up
  and gap handling of any indicators you reuse. Test the first valid output,
  recovery after gaps, and relevant cases such as flat inputs or zero denominators.
