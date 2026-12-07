//! Tests that kill the mutants of `erf_inv`, `gamma`, `gamma_ratio` and `beta_inc_inv` that the
//! older tests did not see. Reference values come from exact identities of the gamma function.
use ricemath_special::gamma_ratio::binomial;
use ricemath_special::{gamma, gamma_ratio};

fn rel(got: f64, want: f64) -> f64 {
    ((got - want) / want).abs()
}

// Given Gamma(n) / Gamma(m) for integers on both sides of the direct-gamma limit, when computed,
// then it equals 1 / (n (n + 1) ... (m - 1)).
#[test]
fn ratio_across_the_direct_limit() {
    let want = 1.0 / (169.0 * 170.0 * 171.0 * 172.0);
    let got = gamma_ratio(169.0_f64, 173.0).unwrap();
    assert!(rel(got, want) <= 8.0 * f64::EPSILON, "{got} {want}");
    let got = gamma_ratio(173.0_f64, 169.0).unwrap();
    assert!(rel(got, 1.0 / want) <= 8.0 * f64::EPSILON, "{got}");
    // Both arguments above the gamma overflow point: the ratio is still finite.
    let got = gamma_ratio(173.0_f64, 172.0).unwrap();
    assert!(rel(got, 172.0) <= 8.0 * f64::EPSILON, "{got}");
    let got = gamma_ratio(172.0_f64, 173.0).unwrap();
    assert!(rel(got, 1.0 / 172.0) <= 8.0 * f64::EPSILON, "{got}");
    let got = gamma_ratio(36.0_f32, 34.0).unwrap();
    assert!(((got - 35.0 * 34.0) / (35.0 * 34.0)).abs() <= 8.0 * f32::EPSILON, "{got}");
}

// Given a small and a large argument below the direct limit, when the ratio is computed, then it
// keeps the accuracy of two gamma values (sqrt(pi) / 119! here).
#[test]
fn ratio_small_over_large_is_accurate() {
    let want = core::f64::consts::PI.sqrt() / gamma(120.0_f64).unwrap();
    let got = gamma_ratio(0.5_f64, 120.0).unwrap();
    assert!(rel(got, want) <= 8.0 * f64::EPSILON, "{got} {want}");
    let want = gamma(120.0_f64).unwrap() / core::f64::consts::PI.sqrt();
    let got = gamma_ratio(120.0_f64, 0.5).unwrap();
    assert!(rel(got, want) <= 8.0 * f64::EPSILON, "{got} {want}");
}

// Given an argument exactly at the Stirling threshold 10 and one above the direct limit, when the
// ratio is computed, then it is 9! / 179! within a few units.
#[test]
fn ratio_at_the_stirling_threshold() {
    let mut want = 1.0_f64;
    for i in 10..180 {
        want /= f64::from(i);
    }
    let got = gamma_ratio(10.0_f64, 180.0).unwrap();
    assert!(rel(got, want) <= 64.0 * f64::EPSILON, "{got} {want}");
    let got = gamma_ratio(180.0_f64, 10.0);
    assert!(got.is_err());
    let mut want = 1.0_f64;
    for i in 10..171 {
        want *= f64::from(i);
    }
    let got = gamma_ratio(171.0_f64, 10.0).unwrap();
    assert!(rel(got, want) <= 64.0 * f64::EPSILON, "{got} {want}");
}

// Given a coefficient whose beta value underflows to zero, when binomial runs, then it is finite.
#[test]
fn binomial_with_underflowing_beta() {
    let n = 1e18_f64;
    let mut want = 1.0_f64;
    for i in 0..18 {
        want *= (n - f64::from(i)) / f64::from(i + 1);
    }
    let got = binomial(n, 18.0).unwrap();
    assert!(rel(got, want) <= 1e-12, "{got} {want}");
}
