
# embedded-exp-f32

[![crates.io](https://img.shields.io/crates/v/embedded-exp-f32.svg)](https://crates.io/crates/embedded-exp-f32)
[![Downloads](https://img.shields.io/crates/d/embedded-exp-f32.svg)](https://crates.io/crates/embedded-exp-f32)
[![docs.rs](https://docs.rs/embedded-exp-f32/badge.svg)](https://docs.rs/embedded-exp-f32)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)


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

## 🛡️ License

Licensed under either of:

    MIT license (http://opensource.org/licenses/MIT)

    Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)

at your option.

## 🦅 About

Developed by Jorge Andre Castro.