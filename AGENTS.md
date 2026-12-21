## Project Overview

Techr is a library for technical analysis written in Rust.

## Architecture

- `core/` — Rust indicator implementations
- `polars/` — Polars expression plugins
- `data/` — Market data and expected indicator values

## Commands

```bash
make test-core
make test-polars
make test
```

## Development Guides

- When adding or modifying indicators, follow the
  [Indicator Guidelines](docs/indicator-guidelines.md).
