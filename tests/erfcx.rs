//! Replay of the fixture rows of `erfcx` and `dawson`, and the route P properties.

mod common;

// Keep the shared route P helper linked in this test binary.
const _: fn(f64, f64, f64) -> bool = common::close::<f64>;

use ricemath_special::Error;
use ricemath_special::erfcx::{dawson, erfcx};

#[test]
fn replay_erfcx_f64() {
    let r = common::replay::<f64, _>("erfcx", |a| erfcx(a[0]));
    assert_eq!((r.rows, r.error_rows), (72, 10));
}

#[test]
fn replay_erfcx_f32() {
    let r = common::replay::<f32, _>("erfcx", |a| erfcx(a[0]));
    assert_eq!((r.rows, r.error_rows), (68, 13));
}

#[test]
fn replay_dawson_f64() {
    let r = common::replay::<f64, _>("dawson", |a| dawson(a[0]));
    assert_eq!((r.rows, r.error_rows), (74, 3));
}

#[test]
fn replay_dawson_f32() {
    let r = common::replay::<f32, _>("dawson", |a| dawson(a[0]));
    assert_eq!((r.rows, r.error_rows), (68, 3));
}

/// Route P: `dawson` is odd.
#[test]
fn dawson_is_odd() {
    for x in [1e-10_f64, 0.5, 3.0, 7.0, 1e4] {
        assert_eq!(dawson(-x).unwrap(), -dawson(x).unwrap(), "x={x}");
    }
}

/// Route P: `x * erfcx(x) * sqrt(pi)` tends to 1.
#[test]
fn erfcx_tail() {
    let x = 1e4_f64;
    let v = x * erfcx(x).unwrap() * core::f64::consts::PI.sqrt();
    assert!((v - 1.0).abs() < 1e-8, "{v}");
}

/// Route P: `2 x dawson(x)` tends to 1.
#[test]
fn dawson_tail() {
    let x = 1e4_f64;
    let v = 2.0 * x * dawson(x).unwrap();
    assert!((v - 1.0).abs() < 1e-7, "{v}");
}

/// Route P: `dawson'(x) = 1 - 2 x dawson(x)` by a central difference.
#[test]
fn dawson_derivative() {
    let h = 1e-6_f64;
    for x in [0.5_f64, 2.0, 6.0] {
        let d = (dawson(x + h).unwrap() - dawson(x - h).unwrap()) / (2.0 * h);
        let want = 1.0 - 2.0 * x * dawson(x).unwrap();
        assert!((d - want).abs() < 1e-8, "x={x}: {d} {want}");
    }
}

/// Route P: the exact values, the overflow of `erfcx` and the input check.
#[test]
fn exact_overflow_and_input() {
    assert_eq!(erfcx(0.0_f64).unwrap(), 1.0);
    assert_eq!(dawson(0.0_f64).unwrap(), 0.0);
    assert!(matches!(erfcx(-30.0_f64), Err(Error::NoValue { .. })));
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            erfcx(x),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            dawson(x),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
}
