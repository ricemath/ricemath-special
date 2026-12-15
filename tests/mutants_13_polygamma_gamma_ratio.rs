//! Boundary tests for polygamma, `gamma_ratio` and incomplete gamma inputs.

use ricemath_special::polygamma::polygamma;
use ricemath_special::{digamma, gamma_p, gamma_q, gamma_ratio, trigamma};

#[test]
fn zero_and_negative_zero_are_poles_for_every_order() {
    for z in [0.0_f64, -0.0] {
        assert!(digamma(z).is_err());
        assert!(trigamma(z).is_err());
        assert!(polygamma(2, z).is_err());
        assert!(polygamma(5, z).is_err());
    }
}

#[test]
fn gamma_ratio_at_the_stirling_threshold() {
    // Gamma(11) / Gamma(10) = 10 and its inverse, exact mathematics (factorials).
    let r = gamma_ratio(11.0_f64, 10.0).unwrap();
    assert!((r - 10.0).abs() <= 1e-13 * 10.0);
    let r = gamma_ratio(10.0_f64, 11.0).unwrap();
    assert!((r - 0.1).abs() <= 1e-13 * 0.1);
    // A large argument sends the call to the logarithm path with the other at the threshold.
    let r = gamma_ratio(175.0_f64, 174.0).unwrap();
    assert!((r - 174.0).abs() <= 1e-12 * 174.0);
}

#[test]
fn incomplete_gamma_rejects_negative_x_and_accepts_zero() {
    assert_eq!(gamma_p(2.0_f64, 0.0).unwrap(), 0.0);
    assert_eq!(gamma_q(2.0_f64, 0.0).unwrap(), 1.0);
    assert!(gamma_p(2.0_f64, -1.0).is_err());
    assert!(gamma_p(2.0_f32, -1e-30).is_err());
}
