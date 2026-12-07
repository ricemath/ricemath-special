//! Mutation tests for `src/beta.rs` and `src/beta_inc_inv.rs`.
//!
//! Each test fails with one mutant that the other tests did not catch, and passes with the
//! real code. The reference values come from exact mathematics, not from the code under test.

use ricemath_special::{beta_inc_inv, ln_beta};

fn ulps_f64(x: f64, y: f64) -> u64 {
    x.to_bits().abs_diff(y.to_bits())
}

fn ulps_f32(x: f32, y: f32) -> u32 {
    x.to_bits().abs_diff(y.to_bits())
}

// Given a subnormal `a` and `b` equal to the limit of the gamma-product form, `a + b` rounds to
// exactly that limit (170 in f64, 34 in f32). Gamma(a) ~ 1/a overflows there, so the product
// form must not be taken at `c == limit`. Exact mathematics: ln B(a, b) = -ln a + O(a).
#[test]
fn ln_beta_at_exact_product_limit_avoids_gamma_overflow() {
    let a = f64::from_bits(1 << 44); // 2^-1030, subnormal: 1/a overflows f64.
    assert_eq!((a + 170.0).to_bits(), 170.0_f64.to_bits());
    let y = ln_beta(a, 170.0).expect("finite ln B at c == 170");
    let expected = -a.ln();
    assert!(ulps_f64(y, expected) <= 4, "f64: {y:e} vs {expected:e}");
    let y = ln_beta(170.0, a).expect("finite ln B at c == 170, swapped");
    assert!(
        ulps_f64(y, expected) <= 4,
        "f64 swapped: {y:e} vs {expected:e}"
    );

    let a = f32::from_bits(1 << 19); // 2^-130, subnormal: 1/a overflows f32.
    assert_eq!((a + 34.0).to_bits(), 34.0_f32.to_bits());
    let y = ln_beta(a, 34.0).expect("finite ln B at c == 34");
    let expected = -a.ln();
    assert!(ulps_f32(y, expected) <= 4, "f32: {y:e} vs {expected:e}");
}

// Given b = 1, I_x(a, 1) = x^a exactly, so p = 2^(-k a) has the root x = 2^-k. A root below
// 2^-970 (f64) or 2^-103 (f32) lies below MIN_POSITIVE / EPSILON: the start point and the
// bisection floor `tiny` must stay at MIN_POSITIVE * EPSILON to reach it accurately.
#[test]
fn beta_inc_inv_root_below_min_positive_over_epsilon() {
    let x = 2.0_f64.powi(-976);
    for (a, p) in [
        (0.5_f64, 2.0_f64.powi(-488)),
        (0.25, 2.0_f64.powi(-244)),
        (0.125, 2.0_f64.powi(-122)),
    ] {
        let y = beta_inc_inv(a, 1.0, p).unwrap();
        assert!(ulps_f64(y, x) <= 16, "f64 a={a}: {y:e} vs {x:e}");
    }

    let x = f32::from_bits(1 << 21); // 2^-128, subnormal.
    let y = beta_inc_inv(0.25_f32, 1.0, 2.0_f32.powi(-32)).unwrap();
    assert!(ulps_f32(y, x) <= 2, "f32: {y:e} vs {x:e}");
}
