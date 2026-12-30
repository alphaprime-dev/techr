# JavaScript and TypeScript with WebAssembly

## Build and install

With Rust and Node.js installed, run these commands from the repository root.
Keep the CLI version in sync with [wasm/Cargo.toml](../wasm/Cargo.toml).

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
cd wasm
npm test
npm pack
```

Both npm commands build the package. In your application, run
`npm install /path/to/techr/wasm/techr-0.1.0.tgz` using the file from `npm pack`.

## Load and calculate

The default ES module initializes WebAssembly using top-level `await`.
Calculations are synchronous once the import completes.

```js
import { rsi } from 'techr'

const close = [10, 12, 11, 14, 13, 16]
const { rsi: line, signal } = rsi(close, { period: 3, signalPeriod: 2 })
```

If your build target lacks top-level `await`, use the manual entry point
inside your application's startup function.

```js
import { init, ema } from 'techr/manual'

async function start(close) {
  await init()
  return ema(close, { period: 20 })
}
```

Each module worker loads its own instance. If your bundler moves the WASM
asset, pass its URL to `init(url)`.

- Pass `number[]` or `Float64Array` in chronological order. Multiple inputs
  use equal-length columns, as in `atr({ high, low, close })`.
- Omitted options use Rust defaults. For example, `rsi(close)` uses periods
  of 14 and 9 for the RSI and its signal.
- Batch results use `Float64Array` for each output. Use `NaN` for gaps.
  Passing `null` in a regular array converts it to zero.
- For [live updates](streaming.md), call `free()` when you discard a stream.
  Automatic cleanup depends on the runtime's garbage collector.
