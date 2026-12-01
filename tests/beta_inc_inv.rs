//! Replay and route P tests of the inverse regularized incomplete beta function.
mod common;

use ricemath_special::Error;
use ricemath_special::beta_inc_inv::beta_inc_inv;
use ricemath_special::incomplete_beta::beta_inc;

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("beta_inc_inv", |a| beta_inc_inv(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (403, 15));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("beta_inc_inv", |a| beta_inc_inv(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (309, 15));
}

// Given positive shapes and probabilities, inversion followed by evaluation recovers p.
#[test]
fn round_trip() {
    for a in [0.5, 3.0, 40.0] {
        for b in [0.5, 3.0, 40.0] {
            for p in [1e-30, 0.05, 0.5, 0.95] {
                let x = beta_inc_inv(a, b, p).unwrap();
                let q = beta_inc(a, b, x).unwrap();
                assert!(common::close(q, p, 256.0), "{a} {b} {p}: x={x}, q={q}");
            }
        }
    }
}

// Given a uniform distribution, its quantile is the probability itself.
#[test]
fn uniform() {
    for p in [1e-100, 1e-30, 0.05, 0.25, 0.5, 0.95, 1.0 - 1e-6] {
        assert!(common::close(beta_inc_inv(1.0, 1.0, p).unwrap(), p, 64.0));
    }
}

// Given exchanged shapes and complementary probabilities, quantiles sum to one.
#[test]
fn symmetry() {
    for a in [2.0, 5.0] {
        for b in [2.0, 5.0] {
            for p in [0.25, 0.75] {
                let x = beta_inc_inv(a, b, p).unwrap();
                let y = 1.0 - beta_inc_inv(b, a, 1.0 - p).unwrap();
                assert!(common::close(x, y, 256.0));
            }
        }
    }
}

// Given valid shapes, endpoint probabilities give exact endpoint quantiles.
#[test]
fn endpoints() {
    for (a, b) in [(0.001, 1000.0), (1000.0, 0.001), (3.0, 5.0)] {
        assert_eq!(beta_inc_inv(a, b, 0.0).unwrap(), 0.0);
        assert_eq!(beta_inc_inv(a, b, 1.0).unwrap(), 1.0);
    }
}

// Given invalid inputs, validation reports the first invalid argument by name.
#[test]
fn invalid_inputs() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            beta_inc_inv(bad, 2.0, 0.5),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            beta_inc_inv(2.0, bad, 0.5),
            Err(Error::InvalidInput { name: "b", .. })
        ));
    }
    for bad in [-0.1, 1.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            beta_inc_inv(2.0, 3.0, bad),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    assert!(matches!(
        beta_inc_inv(0.0, 0.0, f64::NAN),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        beta_inc_inv(1.0, 0.0, f64::NAN),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        beta_inc_inv(0.0, 2.0, 0.0),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}
