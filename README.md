# Techr

Techr calculates technical indicators from price and volume data in Rust,
Python with Polars, and JavaScript or TypeScript with WebAssembly.

[Browse supported indicators](polars/README.md#supported-indicators) · [Rust source](core/src/indicators)

## Python with Polars

```sh
uv add techr
```

Calculate a five-day simple moving average (SMA) from daily closing prices,
ordered from oldest to newest.

```python
import polars as pl
import techr as ta

prices = pl.DataFrame({"close": [67500, 66600, 66700, 67300, 67400, 67700, 67000]})
prices = prices.with_columns(ta.sma(pl.col("close"), period=5).alias("sma_5"))
print(prices.tail(3))
```

| close | sma_5 |
| ---: | ---: |
| 67400 | 67100.0 |
| 67700 | 67140.0 |
| 67000 | 67220.0 |

See the [Polars guide](polars/README.md) for more examples and indicator-specific notes.

## Rust

From your Rust project, add the core crate from this repository.

```sh
cargo add techr-core --git https://github.com/alphaprime-dev/techr.git
```

Calculate the same five-day average in Rust. The first four values are `None`
until the window contains five closing prices.

```rust
use techr_core::sma;

fn main() {
    let closes = [67500.0, 66600.0, 66700.0, 67300.0, 67400.0, 67700.0, 67000.0];
    let averages = sma(&closes.map(Some), 5);
    println!("{averages:?}");
}
```

## JavaScript and TypeScript

After [building and installing the WebAssembly package](docs/wasm.md),
calculate the same five-day average. Missing values appear as `NaN`.

```js
import { sma } from 'techr'

const close = [67500, 66600, 66700, 67300, 67400, 67700, 67000]
console.log(sma(close, { period: 5 }).slice(-3)) // [67100, 67140, 67220]
```

## Streaming

In Rust and JavaScript, use `preview` while a candle is forming and `commit`
once when it closes. See the [streaming guide](docs/streaming.md) for examples.

## Development

When adding or modifying indicators, follow the
[indicator guidelines](docs/indicator-guidelines.md).
