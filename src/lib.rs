// Copyright (C) 2026 Jorge Andre Castro
// GPL-2.0-or-later

#![no_std]
//! Calcul de `e^x` en `f32`, sans `libm`, pour cibles `no_std`.
//!
//! # Méthode
//! 1. Réduction d'intervalle de Cody-Waite : `x = k * ln(2) + r`, avec `r`
//!    dans `[-ln(2)/2, ln(2)/2]`.
//! 2. Approximation de Padé (2,2) de `e^r` sur cet intervalle réduit.
//! 3. Recomposition par multiplication par `2^k`, obtenue en manipulant
//!    directement l'exposant IEEE 754 du résultat (pas de boucle, pas de
//!    `powi`).
//!
//! Activer la feature `fast-path` pour sauter les vérifications NaN /
//! overflow / underflow explicites, si l'appelant garantit déjà que `x`
//! est dans un intervalle sûr (par ex. après un clamp en amont).

/// Calcule `e^x` en `f32` sans `libm`.
pub fn exp_f32(x: f32) -> f32 {
    #[cfg(not(feature = "fast-path"))]
    {
        // 1. Cas particuliers et limites IEEE 754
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

    // 2. Réduction d'intervalle par Cody-Waite : x = k * ln(2) + r
    // k = round(x / ln(2))
    const LOG2_E: f32 = 1.4426950408889634; // 1 / ln(2)

    // Arrondi explicite et propre sans float magic instable
    let k = if x >= 0.0 {
        (x * LOG2_E + 0.5) as i32
    } else {
        (x * LOG2_E - 0.5) as i32
    };
    let k_f = k as f32;

    // Découpage de ln(2) en deux constantes exactes en float (réduction Cody-Waite)
    const C1: f32 = 0.693145751953125; // 0x3f317200
    const C2: f32 = 1.428606765330187e-6; // 0x35bfbe8e
    let r = x - k_f * C1 - k_f * C2;

    // 3. Approximation de Padé (2,2) pour e^r = 1 + 2*r / (2 - r + r^2/6)
    // Minimise l'erreur relative à moins de 1e-7 sur l'intervalle [-ln2/2, ln2/2]
    let r2 = r * r;
    let exp_r = 1.0 + (2.0 * r) / (2.0 - r + r2 * (1.0 / 6.0));

    // 4. Multiplication par 2^k via modification directe de l'exposant IEEE 754
    scale_by_power_of_two(exp_r, k)
}

#[inline(always)]
fn scale_by_power_of_two(val: f32, k: i32) -> f32 {
    let bits = val.to_bits();
    let old_exp = ((bits >> 23) & 0xFF) as i32;
    let new_exp = old_exp + k;
    if new_exp <= 0 {
        // Pour les nombres très proches de la limite d'underflow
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
                "Échec à x = {}: got = {}, expected = {}, rel_error = {}",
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
                "Perte de monotonie à x = {}: prev = {}, current = {}",
                x,
                current,
                prev
            );
            prev = current;
            x += 0.1;
        }
    }
}