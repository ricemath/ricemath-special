//! Tests of the gamma ratio and the rising factorial: every fixture row on routes O, X and P,
//! and the route P identities.

mod common;

use ricemath_special::Error;
use ricemath_special::gamma_ratio::{gamma_ratio, pochhammer};

#[test]
fn replay_gamma_ratio_f64() {
    let r = common::replay::<f64, _>("gamma_ratio", |a| gamma_ratio(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (247, 70));
}

#[test]
fn replay_gamma_ratio_f32() {
    let r = common::replay::<f32, _>("gamma_ratio", |a| gamma_ratio(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (176, 72));
}

#[test]
fn replay_pochhammer_f64() {
    let r = common::replay::<f64, _>("pochhammer", |a| pochhammer(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (166, 43));
}

#[test]
fn replay_pochhammer_f32() {
    let r = common::replay::<f32, _>("pochhammer", |a| pochhammer(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (142, 56));
}

/// Route P: `(x)_0 = 1` and `(x)_1 = x`.
#[test]
fn pochhammer_zero_and_one() {
    for x in [0.5_f64, 3.0, 1e3] {
        assert_eq!(pochhammer(x, 0.0).unwrap(), 1.0, "x={x}");
        assert_eq!(pochhammer(x, -0.0).unwrap(), 1.0, "x={x}");
        let v = pochhammer(x, 1.0).unwrap();
        assert!(common::close(v, x, 16.0), "x={x}: {v}");
    }
}

/// Route P: `(x)_(n + 1) = (x)_n (x + n)`.
#[test]
fn pochhammer_recurrence() {
    for x in [0.25_f64, 4.5, 50.0] {
        for n in [0.5_f64, 3.0, 20.0] {
            let p = pochhammer(x, n).unwrap();
            let q = pochhammer(x, n + 1.0).unwrap();
            assert!(
                common::close(q, p * (x + n), 128.0),
                "x={x} n={n}: {q} {}",
                p * (x + n)
            );
        }
    }
}

/// Route P: `Gamma(a) / Gamma(a) = 1` and `Gamma(a + 1) / Gamma(a) = a`.
#[test]
fn gamma_ratio_identities() {
    for a in [0.5_f64, 7.0, 150.0, 1e4] {
        let same = gamma_ratio(a, a).unwrap();
        assert!(common::close(same, 1.0, 16.0), "a={a}: {same}");
        let step = gamma_ratio(a + 1.0, a).unwrap();
        assert!(common::close(step, a, 64.0), "a={a}: {step}");
    }
}

/// Route P: `(3)_4 = 3 * 4 * 5 * 6 = 360`.
#[test]
fn pochhammer_three_four() {
    let v = pochhammer(3.0_f64, 4.0).unwrap();
    assert!(common::close(v, 360.0, 16.0), "{v}");
}

/// Route P: a zero, a negative, a NaN or an infinity is `InvalidInput` named for that argument.
#[test]
fn invalid_arguments() {
    let bad_ratio = [
        (0.0, 1.5, "a"),
        (-0.0, 1.5, "a"),
        (-2.0, 3.0, "a"),
        (f64::NAN, 1.0, "a"),
        (f64::INFINITY, 1.0, "a"),
        (f64::NEG_INFINITY, 1.0, "a"),
        (1.5, 0.0, "b"),
        (1.5, -0.0, "b"),
        (4.0, -0.5, "b"),
        (2.0, f64::NAN, "b"),
        (2.0, f64::INFINITY, "b"),
        (2.0, f64::NEG_INFINITY, "b"),
        (-1.0, f64::NAN, "a"),
    ];
    for (a, b, name) in bad_ratio {
        assert!(
            matches!(
                gamma_ratio(a, b),
                Err(Error::InvalidInput { name: got, .. }) if got == name
            ),
            "gamma_ratio({a}, {b})"
        );
    }
    let bad_poch = [
        (0.0, 1.0, "x"),
        (-0.0, 1.0, "x"),
        (-3.5, 2.0, "x"),
        (f64::NAN, 0.0, "x"),
        (f64::INFINITY, 1.0, "x"),
        (f64::NEG_INFINITY, 1.0, "x"),
        (1.5, -1.0, "n"),
        (2.0, -1e-10, "n"),
        (4.0, f64::NAN, "n"),
        (4.0, f64::INFINITY, "n"),
        (4.0, f64::NEG_INFINITY, "n"),
        (f64::NAN, -1.0, "x"),
    ];
    for (x, n, name) in bad_poch {
        assert!(
            matches!(
                pochhammer(x, n),
                Err(Error::InvalidInput { name: got, .. }) if got == name
            ),
            "pochhammer({x}, {n})"
        );
    }
}
