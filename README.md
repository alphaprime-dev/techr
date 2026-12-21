# Techr

Techr calculates technical indicators from price and volume data. Use it in Rust
or add indicators to a Python Polars DataFrame with expressions.

[Browse supported indicators](polars/README.md#supported-indicators) · [Rust source](core/src/indicators)

## Python with Polars

Install Techr and Polars in your Python project.

```sh
uv add techr polars
```

Add a two-period simple moving average (SMA) alongside the closing price.

```python
import polars as pl
import techr as ta

prices = pl.DataFrame({"close": [10.0, 12.0, None, 14.0, 16.0]})
result = prices.with_columns(ta.sma(pl.col("close"), period=2).alias("sma_2"))
print(result["sma_2"].to_list())
# [None, 11.0, None, None, 15.0]
```

The SMA needs two consecutive closing prices. The missing price leaves a gap
in both windows that include it. The average resumes at 15.0 once 14.0 and
16.0 are available. Each result stays on its original row.

## Rust

From your Rust project, add the core crate from this repository.

```sh
cargo add techr-core --git https://github.com/alphaprime-dev/techr.git
```

The same calculation uses `Option<f64>` for both input and output.

```rust
use techr_core::sma;

fn main() {
    let closes = [Some(10.0), Some(12.0), None, Some(14.0), Some(16.0)];
    let averages = sma(&closes, 2);
    assert_eq!(averages, [None, Some(11.0), None, None, Some(15.0)]);
}
```

## Development

When adding or modifying indicators, follow the
[indicator guidelines](docs/indicator-guidelines.md).
