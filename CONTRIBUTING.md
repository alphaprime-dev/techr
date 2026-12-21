# Adding an indicator

- **Keep outputs aligned with inputs.** Return one value per row. Use Rust
  `None` (Polars `null`) when a value is unavailable, including during warm-up.
  Preserve valid zeros and avoid rounding intermediate results.
- **Test boundary cases.** Follow the warm-up and gap handling of any indicators
  you reuse. Test the first valid output, recovery after gaps, and relevant cases
  such as flat inputs or zero denominators.
- **Verify against a reference.** Use a trusted implementation such as TA-Lib
  when available. Compare numeric values within tolerance and null positions
  exactly. Explain and test any intentional differences.
