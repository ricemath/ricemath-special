//! Stop-rule regressions for the series of `erf` and of the incomplete gamma tails.
//!
//! The `f32` series stop when the last added term is at most `|sum| * EPSILON / 4`. A looser
//! rule (`* 4` in place of `/ 4`) drops a term of a few `f32` units and moves the last bits.
//! The reference is the `f64` value of the same public function rounded to `f32`: its error
//! is below `1e-15` relative, far below one `f32` unit, so it acts as an exact value here.

use ricemath_special::{erf, erfc, gamma_p, gamma_q};

/// Distance in `f32` units in the last place between `got` and `want` (both finite, same sign).
fn ulps(got: f32, want: f32) -> u32 {
    got.to_bits().abs_diff(want.to_bits())
}

/// Largest `f32` distance over `xs` between `f(x)` in `f32` and `g(x)` in `f64` rounded to `f32`.
fn worst(xs: &[f64], f: impl Fn(f32) -> f32, g: impl Fn(f64) -> f64) -> u32 {
    let mut w = 0;
    for &x in xs {
        #[allow(clippy::cast_possible_truncation)]
        let xf = x as f32;
        #[allow(clippy::cast_possible_truncation)]
        let want = g(f64::from(xf)) as f32;
        w += ulps(f(xf), want);
    }
    w
}

/// `k / d` for `k = 1..=m`, all exact in `f32` when `d` is a power of two.
fn grid(m: u32, d: f64) -> Vec<f64> {
    (1..=m).map(|k| f64::from(k) / d).collect()
}

#[test]
fn probe() {
    for k in 1..=65536_u32 {
        let x = k as f32 / 65536.0;
        if erf(x).unwrap() != erf(f64::from(x)).unwrap() as f32 {
            println!("P erf {x:e}");
        }
    }
    for a in [1.0_f32, 1.5, 2.0, 3.25, 5.0, 10.0, 0.125, 0.25, 0.5, 0.75, 0.875] {
        for k in 1..=4096_u32 {
            let x = k as f32 / 1024.0;
            if x >= a + 1.0 {
                break;
            }
            let a6 = f64::from(a);
            let x6 = f64::from(x);
            if gamma_p(a, x).unwrap() != gamma_p(a6, x6).unwrap() as f32 {
                println!("P gp {a:e} {x:e}");
            }
            if gamma_q(a, x).unwrap() != gamma_q(a6, x6).unwrap() as f32 {
                println!("P gq {a:e} {x:e}");
            }
        }
    }
}

// Given f32 arguments 1/256 .. 1 (the Taylor series of erf), when erf and erfc run in f32,
// then each result is within 1 unit of the f64 value rounded to f32.
#[test]
fn erf_series_f32_last_bits() {
    let xs = grid(256, 256.0);
    let we = worst(&xs, |x| erf(x).unwrap(), |x| erf(x).unwrap());
    let wc = worst(&xs, |x| erfc(x).unwrap(), |x| erfc(x).unwrap());
    println!("erf worst {we} erfc worst {wc}");
    assert!(we <= 1, "erf f32 series: {we} units");
    assert!(wc <= 1, "erfc f32 series: {wc} units");
}

// Given a >= 1 and 0 < x < a + 1 (the power series of P), when gamma_p and gamma_q run in
// f32, then each result is within 1 unit of the f64 value rounded to f32.
#[test]
fn gamma_power_series_f32_last_bits() {
    let mut wp = 0;
    let mut wq = 0;
    for a in [1.0_f64, 1.5, 2.0, 3.25, 5.0, 10.0] {
        let xs: Vec<f64> = grid(256, 64.0).into_iter().filter(|&x| x < a + 1.0).collect();
        #[allow(clippy::cast_possible_truncation)]
        let af = a as f32;
        let a64 = f64::from(af);
        wp = wp.max(worst(&xs, |x| gamma_p(af, x).unwrap(), |x| gamma_p(a64, x).unwrap()));
        wq = wq.max(worst(&xs, |x| gamma_q(af, x).unwrap(), |x| gamma_q(a64, x).unwrap()));
    }
    println!("power series P worst {wp} Q worst {wq}");
    assert!(wp <= 1, "gamma_p f32 power series: {wp} units");
    assert!(wq <= 1, "gamma_q f32 power series: {wq} units");
}

// Given a < 1 and 0 < x < a + 1 (the small-a series), when gamma_p and gamma_q run in f32,
// then each result is within 1 unit of the f64 value rounded to f32.
#[test]
fn gamma_small_a_series_f32_last_bits() {
    let mut wp = 0;
    let mut wq = 0;
    for a in [0.125_f64, 0.25, 0.5, 0.75, 0.875] {
        let xs: Vec<f64> = grid(256, 128.0).into_iter().filter(|&x| x < a + 1.0).collect();
        #[allow(clippy::cast_possible_truncation)]
        let af = a as f32;
        let a64 = f64::from(af);
        wp = wp.max(worst(&xs, |x| gamma_p(af, x).unwrap(), |x| gamma_p(a64, x).unwrap()));
        wq = wq.max(worst(&xs, |x| gamma_q(af, x).unwrap(), |x| gamma_q(a64, x).unwrap()));
    }
    println!("small-a series P worst {wp} Q worst {wq}");
    assert!(wp <= 1, "gamma_p f32 small-a series: {wp} units");
    assert!(wq <= 1, "gamma_q f32 small-a series: {wq} units");
}
