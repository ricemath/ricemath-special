//! Replay tests for beta and `ln_beta` with routes O, X and P, and beta identities.

mod common;

use ricemath_special::Error;
use ricemath_special::beta::{beta, ln_beta};

#[test]
fn beta_replay_f64() {
    let r = common::replay::<f64, _>("beta", |a| beta(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (269, 12));
}

#[test]
fn beta_replay_f32() {
    let r = common::replay::<f32, _>("beta", |a| beta(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (203, 12));
}

#[test]
fn ln_beta_replay_f64() {
    let r = common::replay::<f64, _>("ln_beta", |a| ln_beta(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (306, 12));
}

#[test]
fn ln_beta_replay_f32() {
    let r = common::replay::<f32, _>("ln_beta", |a| ln_beta(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (241, 12));
}

#[test]
fn symmetry() {
    for a in [1e-3_f64, 0.5, 2.5, 30.0, 1e5] {
        for b in [1e-3_f64, 0.5, 2.5, 30.0, 1e5] {
            assert_eq!(beta(a, b).unwrap(), beta(b, a).unwrap());
            assert_eq!(ln_beta(a, b).unwrap(), ln_beta(b, a).unwrap());
        }
    }
}

#[test]
fn unit_argument() {
    for a in [0.5_f64, 3.0, 17.5, 200.0] {
        assert!(common::close(beta(a, 1.0).unwrap(), 1.0 / a, 32.0));
    }
}

#[test]
fn recurrence() {
    for a in [0.7_f64, 2.5, 12.0] {
        for b in [0.7_f64, 2.5, 12.0] {
            let lhs = beta(a, b).unwrap();
            let rhs = beta(a + 1.0, b).unwrap() + beta(a, b + 1.0).unwrap();
            assert!(common::close(lhs, rhs, 128.0), "a={a}, b={b}");
        }
    }
}

#[test]
fn logarithm_gives_beta() {
    for a in [1e-3_f64, 0.5, 2.5, 30.0, 1e5] {
        for b in [1e-3_f64, 0.5, 2.5, 30.0, 1e5] {
            let v = beta(a, b).unwrap();
            if v > 1e-300 {
                assert!(common::close(ln_beta(a, b).unwrap().exp(), v, 256.0));
            }
        }
    }
}

#[test]
fn invalid_inputs_in_signature_order() {
    for f in [beta::<f64>, ln_beta::<f64>] {
        for bad in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for b in [1.0, bad] {
                assert!(matches!(
                    f(bad, b),
                    Err(Error::InvalidInput { name: "a", .. })
                ));
            }
            assert!(matches!(
                f(1.0, bad),
                Err(Error::InvalidInput { name: "b", .. })
            ));
        }
    }
}
