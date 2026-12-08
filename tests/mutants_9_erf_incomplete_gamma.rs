//! Stop-rule regression for the power series of the regularized incomplete gamma `P(a, x)`.
//!
//! The `f32` power series stops when the last added term is at most `s * EPSILON / 4`. A looser
//! rule (`* 4` in place of `/ 4`) stops one or two terms early and moves the last bits.
//! The reference is the `f64` value of the same public function rounded to `f32`: its error
//! is far below one `f32` unit, so it acts as an exact value here.

use ricemath_special::{gamma_p, gamma_q};

/// Sum over `xs` of the `f32` distance in units in the last place between `f(x)` in `f32`
/// and `g(x)` in `f64` rounded to `f32`.
fn total_ulps(xs: &[f32], f: impl Fn(f32) -> f32, g: impl Fn(f64) -> f64) -> u32 {
    let mut w = 0;
    for &x in xs {
        // Round to f32 through 31 significant digits: no cast, and no double-rounding at
        // this scale.
        let want: f32 = format!("{:.30e}", g(f64::from(x))).parse().unwrap();
        w += f(x).to_bits().abs_diff(want.to_bits());
    }
    w
}

/// `k / 64` for `k = 1, 2, ...` while below `limit`; each value is exact in `f32`.
fn grid_below(limit: f32) -> Vec<f32> {
    (1..=256_u16)
        .map(|k| f32::from(k) / 64.0)
        .filter(|&x| x < limit)
        .collect()
}

// Given a >= 1 and 0 < x < a + 1 (the power series of P), when gamma_p runs in f32, then the
// largest per-a total distance to the f64 value rounded to f32 stays at most 1812 units
// (the value of the stop rule `s * EPSILON / 4`; the rule `s * EPSILON * 4` gives 1838).
#[test]
fn gamma_power_series_f32_total_ulps() {
    let mut wp = 0;
    let mut wq = 0;
    for a in [1.0_f32, 1.5, 2.0, 3.25, 5.0, 10.0] {
        let xs = grid_below(a + 1.0);
        let a64 = f64::from(a);
        wp = wp.max(total_ulps(
            &xs,
            |x| gamma_p(a, x).unwrap(),
            |x| gamma_p(a64, x).unwrap(),
        ));
        wq = wq.max(total_ulps(
            &xs,
            |x| gamma_q(a, x).unwrap(),
            |x| gamma_q(a64, x).unwrap(),
        ));
    }
    println!("power series P total {wp} Q total {wq}");
    assert!(wp <= 1812, "gamma_p f32 power series: {wp} units");
    assert!(wq <= 295, "gamma_q f32 power series: {wq} units");
}

// Given a < 1 and 0 < x < a + 1 (the small-a series of P and Q), when gamma_p or gamma_q runs
// in f32 at one of these grid points (a = i / 64, x = k / 512, all exact in f32), then the
// result has the same bits as the f64 value rounded to f32. The looser stop rule
// `r * EPSILON * 4` (in place of `/ 4`) stops one term early and moves each result by one unit.
#[test]
fn gamma_small_a_series_f32_bits() {
    // (i, k, true for P or false for Q)
    let points = [
        (1_u8, 518_u16, false),
        (3, 517, false),
        (13, 367, false),
        (13, 368, false),
        (13, 370, true),
        (13, 370, false),
        (14, 371, false),
    ];
    for (i, k, lower) in points {
        let a = f32::from(i) / 64.0;
        let x = f32::from(k) / 512.0;
        let (a64, x64) = (f64::from(a), f64::from(x));
        let (got, want64) = if lower {
            (gamma_p(a, x).unwrap(), gamma_p(a64, x64).unwrap())
        } else {
            (gamma_q(a, x).unwrap(), gamma_q(a64, x64).unwrap())
        };
        let want: f32 = format!("{want64:.30e}").parse().unwrap();
        assert_eq!(
            got.to_bits(),
            want.to_bits(),
            "a = {i}/64, x = {k}/512, P = {lower}"
        );
    }
}
