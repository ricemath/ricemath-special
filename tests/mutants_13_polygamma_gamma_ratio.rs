//! Public boundary contracts for the equivalent comparison mutations in row 13.

use ricemath_special::Error;
use ricemath_special::incomplete_gamma::{gamma_p, gamma_q};
use ricemath_special::polygamma::{digamma, polygamma, trigamma};

// Given either signed zero, when a polygamma order is requested, then the pole wins over the domain check.
#[test]
fn signed_zero_is_a_pole_in_both_precisions() {
    for x in [0.0_f64, -0.0] {
        assert!(matches!(digamma(x), Err(Error::NoValue { .. })));
        assert!(matches!(trigamma(x), Err(Error::NoValue { .. })));
        for n in [0, 1, 2, 64] {
            assert!(matches!(polygamma(n, x), Err(Error::NoValue { .. })));
        }
    }
    for x in [0.0_f32, -0.0] {
        assert!(matches!(digamma(x), Err(Error::NoValue { .. })));
        assert!(matches!(trigamma(x), Err(Error::NoValue { .. })));
        for n in [0, 1, 2, 64] {
            assert!(matches!(polygamma(n, x), Err(Error::NoValue { .. })));
        }
    }
}

// Given signed zero, when the gamma tails are evaluated, then +0 has exact endpoints and -0 is invalid.
#[test]
fn gamma_tails_preserve_signed_zero_contract() {
    for a in [0.5_f64, 1.0, 10.0] {
        assert_eq!(gamma_p(a, 0.0).unwrap().to_bits(), 0.0_f64.to_bits());
        assert_eq!(gamma_q(a, 0.0).unwrap().to_bits(), 1.0_f64.to_bits());
        assert!(matches!(
            gamma_p(a, -0.0),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            gamma_q(a, -0.0),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
    for a in [0.5_f32, 1.0, 10.0] {
        assert_eq!(gamma_p(a, 0.0).unwrap().to_bits(), 0.0_f32.to_bits());
        assert_eq!(gamma_q(a, 0.0).unwrap().to_bits(), 1.0_f32.to_bits());
        assert!(matches!(
            gamma_p(a, -0.0),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            gamma_q(a, -0.0),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
}
