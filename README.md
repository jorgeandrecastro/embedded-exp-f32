
# embedded-exp-f32

[![crates.io](https://img.shields.io/crates/v/embedded-exp-f32.svg)](https://crates.io/crates/embedded-exp-f32)
[![Downloads](https://img.shields.io/crates/d/embedded-exp-f32.svg)](https://crates.io/crates/embedded-exp-f32)
[![docs.rs](https://docs.rs/embedded-exp-f32/badge.svg)](https://docs.rs/embedded-exp-f32)
[![License: GPL v2+](https://img.shields.io/badge/license-GPL--2.0--or--later-blue.svg)](LICENSE)

Calcul de `e^x` en `f32`, sans `libm`, pour cibles `no_std`.

## Méthode

1. **Réduction d'intervalle de Cody-Waite** : `x = k * ln(2) + r`, avec `r`
   ramené dans `[-ln(2)/2, ln(2)/2]`.
2. **Approximation de Padé (2,2)** de `e^r` sur cet intervalle réduit
   (erreur relative < 1e-7 sur l'intervalle réduit).
3. **Recomposition par `2^k`** via manipulation directe de l'exposant
   IEEE 754 du résultat  pas de boucle, pas de `powi`.

## Installation

Ajoutez la dépendance à votre projet avec Cargo :

```bash
cargo add embedded-exp-f32
```

Ou ajoutez-la manuellement dans votre fichier Cargo.toml :

```toml
[dependencies]
embedded-exp-f32 = "0.1.1"
```

## Utilisation

```rust
use embedded_exp_f32::exp_f32;

let y = exp_f32(1.0); // ≈ std::f32::consts::E
```

## Features

| Feature     | Effet                                                                 |
|-------------|------------------------------------------------------------------------|
| *(aucune)*  | Vérifications NaN / overflow / underflow explicites (par défaut)      |
| `fast-path` | Saute ces vérifications  à activer seulement si `x` est déjà borné   |

## Limites

- Entrée `x <= -87.33654` → retourne `0.0`
- Entrée `x >= 88.72284` → retourne `f32::INFINITY`
- Erreur relative < 1e-5 sur tout l'intervalle représentable en `f32`

## Licence

GPL-2.0-or-later

##  Copyright (C) 2026 Jorge Andre Castro