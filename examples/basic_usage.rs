//! Minimal example: computes several e^x values and compares them with std.
//!
//! Run with: `cargo run --example basic_usage`

use embedded_exp_f32::exp_f32;

fn main() {
    let inputs = [-10.0_f32, -1.0, 0.0, 0.5, 1.0, 2.5, 10.0];

    println!("{:>8} | {:>14} | {:>14} | {:>10}", "x", "exp_f32(x)", "std::f32::exp", "err. rel.");
    println!("{}", "-".repeat(56));

    for &x in &inputs {
        let got = exp_f32(x);
        let expected = x.exp();
        let rel_err = ((got - expected) / expected).abs();
        println!("{:>8.2} | {:>14.7} | {:>14.7} | {:>10.2e}", x, got, expected, rel_err);
    }
}