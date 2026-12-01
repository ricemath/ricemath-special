//! Replay routes O and X and route P identities for the regularized incomplete beta.

mod common;

use ricemath_special::Error;
use ricemath_special::incomplete_beta::beta_inc;

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("beta_inc", |a| beta_inc(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (1112, 15));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("beta_inc", |a| beta_inc(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows), (756, 15));
}

#[test]
fn symmetry() {
    for a in [0.5_f64, 2.0, 30.0] {
        for b in [0.5, 2.0, 30.0] {
            for x in [0.25, 0.5, 0.75] {
                let sum = beta_inc(a, b, x).unwrap() + beta_inc(b, a, 1.0 - x).unwrap();
                assert!(common::close(sum, 1.0, 64.0), "a={a} b={b} x={x}: {sum}");
            }
        }
    }
}

#[test]
fn uniform_and_power_distribution() {
    for x in [0.0_f64, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
        assert!(common::close(beta_inc(1.0, 1.0, x).unwrap(), x, 16.0));
    }
    for a in [0.5_f64, 3.0] {
        for x in [0.1_f64, 0.9] {
            let v = beta_inc(a, 1.0, x).unwrap();
            assert!(common::close(v, x.powf(a), 64.0), "a={a} x={x}: {v}");
        }
    }
}

#[test]
fn exact_endpoints() {
    for a in [1e-10_f64, 0.5, 2.0, 30.0, 1e4] {
        for b in [1e-10, 0.5, 2.0, 30.0, 1e4] {
            assert_eq!(beta_inc(a, b, 0.0), Ok(0.0));
            assert_eq!(beta_inc(a, b, -0.0), Ok(0.0));
            assert_eq!(beta_inc(a, b, 1.0), Ok(1.0));
        }
    }
}

#[test]
fn exact_symmetric_midpoint() {
    for a in [1e-10_f64, 0.5, 2.0, 30.0, 1e4] {
        assert_eq!(beta_inc(a, a, 0.5), Ok(0.5));
    }
    for a in [1e-10_f32, 0.5, 2.0, 30.0, 1e4] {
        assert_eq!(beta_inc(a, a, 0.5), Ok(0.5));
    }
}

#[test]
fn invalid_inputs_in_signature_order() {
    for v in [
        0.0_f64,
        -0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert!(matches!(
            beta_inc(v, 1.0, 0.5),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            beta_inc(1.0, v, 0.5),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        assert!(matches!(
            beta_inc(v, v, f64::NAN),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            beta_inc(1.0, v, f64::NAN),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        // Input checks also precede the endpoint returns.
        assert!(matches!(
            beta_inc(v, 1.0, 0.0),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            beta_inc(1.0, v, 1.0),
            Err(Error::InvalidInput { name: "b", .. })
        ));
    }
    for x in [-0.1, 1.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            beta_inc(1.0, 1.0, x),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
}
