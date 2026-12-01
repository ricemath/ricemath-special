//! Replay and identity checks for the regularized incomplete gamma functions.
mod common;

use ricemath_special::Error;
use ricemath_special::incomplete_gamma::{gamma_p, gamma_q};

#[test]
fn gamma_p_f64() {
    let r = common::replay::<f64, _>("gamma_p", |a| gamma_p(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (256, 10));
}

#[test]
fn gamma_q_f64() {
    let r = common::replay::<f64, _>("gamma_q", |a| gamma_q(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (261, 10));
}

#[test]
fn gamma_p_f32() {
    let r = common::replay::<f32, _>("gamma_p", |a| gamma_p(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (216, 10));
}

#[test]
fn gamma_q_f32() {
    let r = common::replay::<f32, _>("gamma_q", |a| gamma_q(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (215, 10));
}

#[test]
fn complementary_tails_sum_to_one() {
    for a in [1e-3, 0.5, 2.5, 30.0] {
        for x in [0.1, 1.0, 3.0, 50.0] {
            assert!(common::close(
                gamma_p(a, x).unwrap() + gamma_q(a, x).unwrap(),
                1.0,
                32.0
            ));
        }
    }
}

#[test]
fn exponential_and_error_function_identities() {
    for x in [1e-5_f64, 0.5, 4.0] {
        assert!(common::close(
            gamma_p(1.0, x).unwrap(),
            -(-x).exp_m1(),
            64.0
        ));
    }
    for x in [0.01_f64, 0.7, 2.0] {
        assert!(common::close(
            gamma_p(0.5, x).unwrap(),
            libm::erf(x.sqrt()),
            64.0
        ));
    }
}

#[test]
fn zero_argument_and_input_checks() {
    for f in [gamma_p::<f64>, gamma_q::<f64>] {
        for a in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(
                f(a, f64::NAN),
                Err(Error::InvalidInput { name: "a", .. })
            ));
        }
        for x in [-1.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(
                f(1.0, x),
                Err(Error::InvalidInput { name: "x", .. })
            ));
        }
    }
    for a in [1e-10, 0.5, 1.0, 30.0, 1e6] {
        assert_eq!(gamma_p(a, 0.0), Ok(0.0));
        assert_eq!(gamma_q(a, 0.0), Ok(1.0));
    }
}

#[test]
fn f32_zero_and_negative_domain_boundary() {
    for a in [1e-10_f32, 0.5, 2.5, 30.0, 1e6] {
        assert_eq!(gamma_p(a, 0.0), Ok(0.0));
        assert_eq!(gamma_q(a, 0.0), Ok(1.0));
        let negative = -f32::from_bits(1);
        for f in [gamma_p::<f32>, gamma_q::<f32>] {
            assert!(matches!(
                f(a, negative),
                Err(Error::InvalidInput { name: "x", .. })
            ));
            assert!(matches!(
                f(a, -0.0),
                Err(Error::InvalidInput { name: "x", .. })
            ));
        }
    }
}
