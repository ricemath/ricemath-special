//! Replay of every `erf_inv` and `erfc_inv` fixture row (routes O, X and P) and the route P identities.

mod common;

use ricemath_special::Error;
use ricemath_special::erf::{erf, erfc};
use ricemath_special::erf_inv::{erf_inv, erfc_inv};

#[test]
fn replay_erf_inv_f64() {
    let r = common::replay::<f64, _>("erf_inv", |a| erf_inv(a[0]));
    assert_eq!((r.rows, r.error_rows), (32, 7));
}

#[test]
fn replay_erf_inv_f32() {
    let r = common::replay::<f32, _>("erf_inv", |a| erf_inv(a[0]));
    assert_eq!((r.rows, r.error_rows), (26, 7));
}

#[test]
fn replay_erfc_inv_f64() {
    let r = common::replay::<f64, _>("erfc_inv", |a| erfc_inv(a[0]));
    assert_eq!((r.rows, r.error_rows), (22, 7));
}

#[test]
fn replay_erfc_inv_f32() {
    let r = common::replay::<f32, _>("erfc_inv", |a| erfc_inv(a[0]));
    assert_eq!((r.rows, r.error_rows), (19, 7));
}

/// Route P: `erf(erf_inv(p))` is `p`, and `erfc(erfc_inv(q))` is `q`, within 64 eps.
#[test]
fn round_trip() {
    for p in [-0.9_f64, -0.3, 1e-10, 0.2, 0.5, 0.99] {
        let back = erf(erf_inv(p).unwrap()).unwrap();
        assert!(common::close(back, p, 64.0), "p={p}: {back}");
    }
    for q in [1e-300_f64, 1e-20, 0.01, 0.4, 1.3, 1.999] {
        let back = erfc(erfc_inv(q).unwrap()).unwrap();
        assert!(common::close(back, q, 64.0), "q={q}: {back}");
    }
}

/// Route P: `erf_inv` is odd, exactly.
#[test]
fn erf_inv_is_odd() {
    for p in [1e-10_f64, 0.2, 0.5, 0.9, 0.99] {
        assert_eq!(erf_inv(-p).unwrap(), -erf_inv(p).unwrap(), "{p}");
    }
}

/// Route P: `erfc_inv(2 - q) = -erfc_inv(q)` within 16 eps.
#[test]
fn erfc_inv_complement() {
    for q in [0.01_f64, 0.3] {
        let left = erfc_inv(2.0 - q).unwrap();
        let right = -erfc_inv(q).unwrap();
        assert!(common::close(left, right, 16.0), "q={q}: {left} {right}");
    }
}

/// Route P: zeros, infinite endpoints, and arguments outside the domain.
#[test]
fn endpoints_and_input() {
    assert_eq!(erf_inv(0.0_f64).unwrap(), 0.0);
    assert_eq!(erfc_inv(1.0_f64).unwrap(), 0.0);
    assert!(matches!(erf_inv(1.0_f64), Err(Error::NoValue { .. })));
    assert!(matches!(erf_inv(-1.0_f64), Err(Error::NoValue { .. })));
    assert!(matches!(erfc_inv(0.0_f64), Err(Error::NoValue { .. })));
    assert!(matches!(erfc_inv(2.0_f64), Err(Error::NoValue { .. })));
    for p in [
        1.5_f64,
        -1.000_000_1,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert!(
            matches!(erf_inv(p), Err(Error::InvalidInput { name: "p", .. })),
            "{p}"
        );
    }
    for q in [-0.1_f64, 2.5, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(
            matches!(erfc_inv(q), Err(Error::InvalidInput { name: "q", .. })),
            "{q}"
        );
    }
}
