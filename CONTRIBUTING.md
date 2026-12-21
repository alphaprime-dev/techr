# Adding an indicator

- **Keep outputs aligned with inputs.** Return one value per row. Use Rust
  `None` (Polars `null`) when a value is unavailable, including during warm-up.
  Preserve valid zeros.
- **Round only for display.** Keep intermediate values and indicator outputs
  at full precision. Leave display rounding to the caller.
- **Test boundary cases.** Follow the warm-up and gap handling of any indicators
  you reuse. Test the first valid output, recovery after gaps, and relevant cases
  such as flat inputs or zero denominators.
