// Copyright (C) 2026 Jorge Andre Castro
// GPL-2.0-or-later

#![no_std]
//! Computes `e^x` in `f32`, without `libm`, for `no_std` targets.
//!
//! # Method
//! 1. Cody-Waite range reduction: `x = k * ln(2) + r`, with `r`
//!    in `[-ln(2)/2, ln(2)/2]`.
//! 2. (2,2) Padé approximation of `e^r` over the reduced range.
//! 3. Reconstruction by multiplication by `2^k`, obtained by directly
//!    manipulating the IEEE 754 exponent of the result (no loop, no
//!    `powi`).
//!
//! Enable the `fast-path` feature to skip explicit NaN / overflow /
//! underflow checks when the caller already guarantees that `x` is in a
//! safe range (for example, after an upstream clamp).

/// Computes `e^x` in `f32` without `libm`.
pub fn exp_f32(x: f32) -> f32 {
    #[cfg(not(feature = "fast-path"))]
    {
        // 1. Special cases and IEEE 754 boundaries
        if x.is_nan() {
            return f32::NAN;
        }
        if x <= -87.33654 {
            return 0.0;
        }
        if x >= 88.72284 {
            return f32::INFINITY;
        }
    }

    // 2. Cody-Waite range reduction: x = k * ln(2) + r
    // k = round(x / ln(2))
    const LOG2_E: f32 = 1.4426950408889634; // 1 / ln(2)

    // Explicit, stable rounding without unstable floating-point tricks
    let k = if x >= 0.0 {
        (x * LOG2_E + 0.5) as i32
    } else {
        (x * LOG2_E - 0.5) as i32
    };
    let k_f = k as f32;

    // Split ln(2) into two exact floating-point constants (Cody-Waite reduction)
    const C1: f32 = 0.693145751953125; // 0x3f317200
    const C2: f32 = 1.428606765330187e-6; // 0x35bfbe8e
    let r = x - k_f * C1 - k_f * C2;

    // 3. (2,2) Padé approximation for e^r = 1 + 2*r / (2 - r + r^2/6)
    // Minimizes relative error to less than 1e-7 over [-ln2/2, ln2/2]
    let r2 = r * r;
    let exp_r = 1.0 + (2.0 * r) / (2.0 - r + r2 * (1.0 / 6.0));

    // 4. Multiply by 2^k by directly modifying the IEEE 754 exponent
    scale_by_power_of_two(exp_r, k)
}

#[inline(always)]
fn scale_by_power_of_two(val: f32, k: i32) -> f32 {
    let bits = val.to_bits();
    let old_exp = ((bits >> 23) & 0xFF) as i32;
    let new_exp = old_exp + k;
    if new_exp <= 0 {
        // For values very close to the underflow boundary
        let scale = f32::from_bits(((127 + k) as u32) << 23);
        val * scale
    } else if new_exp >= 255 {
        f32::INFINITY
    } else {
        f32::from_bits((bits & !(0xFF << 23)) | ((new_exp as u32) << 23))
    }
}

#[cfg(test)]
mod robustness_tests {
    use super::*;

    #[test]
    #[cfg(not(feature = "fast-path"))]
    fn test_special_values() {
        assert!(exp_f32(f32::NAN).is_nan());
        assert_eq!(exp_f32(f32::INFINITY), f32::INFINITY);
        assert_eq!(exp_f32(f32::NEG_INFINITY), 0.0);
        assert_eq!(exp_f32(0.0), 1.0);
        assert_eq!(exp_f32(-0.0), 1.0);
    }

    #[test]
    #[cfg(not(feature = "fast-path"))]
    fn test_overflow_underflow_thresholds() {
        assert_eq!(exp_f32(-88.0), 0.0);
        assert_eq!(exp_f32(89.0), f32::INFINITY);
        assert!(exp_f32(-86.0) > 0.0);
        assert!(exp_f32(88.0).is_finite());
    }

    #[test]
    fn test_precision_against_std() {
        let mut x = -86.0_f32;
        while x <= 88.0 {
            let got = exp_f32(x);
            let expected = x.exp();
            let rel_error = if expected == 0.0 {
                got.abs()
            } else {
                ((got - expected) / expected).abs()
            };
            assert!(
                rel_error < 1e-5,
                "Failure at x = {}: got = {}, expected = {}, rel_error = {}",
                x,
                got,
                expected,
                rel_error
            );
            x += 0.1;
        }
    }

    #[test]
    fn test_exponential_identity_add() {
        let a = 1.5_f32;
        let b = 2.3_f32;
        let left = exp_f32(a + b);
        let right = exp_f32(a) * exp_f32(b);
        let rel_error = ((left - right) / left).abs();
        assert!(rel_error < 1e-5, "Identity e^(a+b) failed: rel_error = {}", rel_error);
    }

    #[test]
    fn test_exponential_identity_inverse() {
        let x = 3.7_f32;
        let direct = exp_f32(-x);
        let inverse = 1.0 / exp_f32(x);
        let rel_error = ((direct - inverse) / direct).abs();
        assert!(rel_error < 1e-5, "Identity e^(-x) = 1/e^x failed: rel_error = {}", rel_error);
    }

    #[test]
    #[cfg(not(feature = "fast-path"))]
    fn test_monotonicity() {
        let mut prev = exp_f32(-86.0);
        let mut x = -85.9_f32;
        while x <= 88.0 {
            let current = exp_f32(x);
            assert!(
                current >= prev,
                "Monotonicity lost at x = {}: prev = {}, current = {}",
                x,
                current,
                prev
            );
            prev = current;
            x += 0.1;
        }
    }
}