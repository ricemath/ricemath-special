//! Observable boundaries that justify the equivalent comparison mutations.
use ricemath_special::polygamma::polygamma;
use ricemath_special::{Error, digamma, gamma_p, gamma_q, trigamma};

#[test]
fn signed_zero_is_rejected_before_polygamma_reflection() {
    for x in [0.0_f64, -0.0] {
        assert!(matches!(digamma(x), Err(Error::NoValue { .. })));
        assert!(matches!(trigamma(x), Err(Error::NoValue { .. })));
        for order in [0, 1, 2, 64] {
            assert!(matches!(polygamma(order, x), Err(Error::NoValue { .. })));
        }
    }
    for x in [0.0_f32, -0.0] {
        assert!(matches!(digamma(x), Err(Error::NoValue { .. })));
        assert!(matches!(trigamma(x), Err(Error::NoValue { .. })));
        for order in [0, 1, 2, 64] {
            assert!(matches!(polygamma(order, x), Err(Error::NoValue { .. })));
        }
    }
}

#[test]
fn incomplete_gamma_distinguishes_signed_zero() {
    for a in [0.5_f64, 1.0, 10.0] {
        assert_eq!(gamma_p(a, 0.0).unwrap().to_bits(), 0.0_f64.to_bits());
        assert_eq!(gamma_q(a, 0.0).unwrap().to_bits(), 1.0_f64.to_bits());
        for tail in [gamma_p, gamma_q] {
            assert!(matches!(
                tail(a, -0.0),
                Err(Error::InvalidInput { name: "x", .. })
            ));
        }
    }
    for a in [0.5_f32, 1.0, 10.0] {
        assert_eq!(gamma_p(a, 0.0).unwrap().to_bits(), 0.0_f32.to_bits());
        assert_eq!(gamma_q(a, 0.0).unwrap().to_bits(), 1.0_f32.to_bits());
        for tail in [gamma_p, gamma_q] {
            assert!(matches!(
                tail(a, -0.0),
                Err(Error::InvalidInput { name: "x", .. })
            ));
        }
    }
}
