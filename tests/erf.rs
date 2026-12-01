//! Replay of every `erf` and `erfc` fixture row (routes O, X and P) and the route P identities.

mod common;

use ricemath_special::erf::{erf, erfc};
use ricemath_special::Error;

#[test]
fn replay_erf_f64() {
    let r = common::replay::<f64, _>("erf", |a| erf(a[0]));
    assert_eq!((r.rows, r.error_rows), (74, 3));
}

#[test]
fn replay_erf_f32() {
    let r = common::replay::<f32, _>("erf", |a| erf(a[0]));
    assert_eq!((r.rows, r.error_rows), (68, 3));
}

#[test]
fn replay_erfc_f64() {
    let r = common::replay::<f64, _>("erfc", |a| erfc(a[0]));
    assert_eq!((r.rows, r.error_rows), (67, 3));
}

#[test]
fn replay_erfc_f32() {
    let r = common::replay::<f32, _>("erfc", |a| erfc(a[0]));
    assert_eq!((r.rows, r.error_rows), (58, 3));
}

/// Route P: `erf` is odd, and `erfc(-x) = 2 - erfc(x)`.
#[test]
fn oddness() {
    for x in [1e-10_f64, 0.3, 1.0, 2.5, 5.0] {
        assert_eq!(erf(-x).unwrap(), -erf(x).unwrap(), "{x}");
        let left = erfc(-x).unwrap();
        let right = 2.0 - erfc(x).unwrap();
        assert!(common::close(left, right, 16.0), "x={x}: {left} {right}");
    }
}

/// Route P: `erf(x) + erfc(x) = 1`.
#[test]
fn erf_plus_erfc_is_one() {
    for x in [-3.0_f64, -0.5, 0.0, 0.5, 1.0, 1.5, 3.0] {
        let s = erf(x).unwrap() + erfc(x).unwrap();
        assert!(common::close(s, 1.0, 16.0), "x={x}: {s}");
    }
}

/// Route P: the values at 0, the underflow of `erfc`, and the input check.
#[test]
fn zero_underflow_and_input() {
    assert_eq!(erf(0.0_f64).unwrap(), 0.0);
    assert_eq!(erfc(0.0_f64).unwrap(), 1.0);
    assert_eq!(erfc(30.0_f64), Ok(0.0));
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(
            matches!(erf(x), Err(Error::InvalidInput { name: "x", .. })),
            "{x}"
        );
        assert!(
            matches!(erfc(x), Err(Error::InvalidInput { name: "x", .. })),
            "{x}"
        );
    }
}
