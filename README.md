
# embedded-exp-f32

[![crates.io](https://img.shields.io/crates/v/embedded-exp-f32.svg)](https://crates.io/crates/embedded-exp-f32)
[![Downloads](https://img.shields.io/crates/d/embedded-exp-f32.svg)](https://crates.io/crates/embedded-exp-f32)
[![docs.rs](https://docs.rs/embedded-exp-f32/badge.svg)](https://docs.rs/embedded-exp-f32)
[![License: GPL v2+](https://img.shields.io/badge/license-GPL--2.0--or--later-blue.svg)](LICENSE)

Computes `e^x` in `f32`, without `libm`, for `no_std` targets.

## Method

1. **Cody-Waite range reduction**: `x = k * ln(2) + r`, with `r`
   reduced to `[-ln(2)/2, ln(2)/2]`.
2. **(2,2) Padé approximation** of `e^r` over the reduced range
   (relative error < 1e-7 over the reduced range).
3. **Reconstruction by `2^k`** through direct manipulation of the
   IEEE 754 exponent of the result: no loop, no `powi`.

## Installation

Add the dependency to your project with Cargo:

```bash
cargo add embedded-exp-f32
```

Or add it manually to your `Cargo.toml` file:

```toml
[dependencies]
embedded-exp-f32 = "0.2"
```

## Usage

```rust
use embedded_exp_f32::exp_f32;

let y = exp_f32(1.0); // ≈ std::f32::consts::E
```

## Features

| Feature     | Effect                                                              |
|-------------|---------------------------------------------------------------------|
| *(none)*    | Explicit NaN / overflow / underflow checks (default)               |
| `fast-path` | Skips those checks; enable only when `x` is already within bounds |

## Limits

- Input `x <= -87.33654` → returns `0.0`
- Input `x >= 88.72284` → returns `f32::INFINITY`
- Relative error < 1e-5 across the full `f32` representable range

## License

GPL-2.0-or-later

##  Copyright (C) 2026 Jorge Andre Castro