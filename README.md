# Techr

Techr is a library for technical analysis written in Rust.

## Adding an indicator

- **Align every output with the input.** Keep one value per row, including warm-up
  rows. Use Rust `None` (Polars `null`) when a value is unavailable. Preserve
  `Some(0.0)` when the formula yields zero.
- **Define when calculation starts and resumes.** Specify the first valid output
  and whether a gap invalidates a window, resets state, or preserves it. Make
  formula-specific rules for flat inputs, zero denominators, and other exceptions
  explicit in the implementation and tests.
- **Check precision and boundaries.** Avoid rounding intermediate values. Test
  the warm-up boundary, gaps and recovery, and relevant degenerate inputs.
  Compare against reference values with an appropriate numeric tolerance and
  match null positions exactly.
- **Check alternate calculation paths.** If last-bar updates are supported,
  compare them with the final row of a full calculation on the same history.
  Include signal lines and crossover decisions where applicable.
