//! Replay and property tests of `digamma` and `trigamma`.

mod common;

use ricemath_special::polygamma::{digamma, trigamma};
use ricemath_special::{Error, Float};

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    [
        counts(common::replay::<T, _>("digamma", |a| digamma(a[0]))),
        counts(common::replay::<T, _>("trigamma", |a| trigamma(a[0]))),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS_F32);
}

const COUNTS_F64: [(usize, usize); 2] = [(81, 8), (83, 10)];
const COUNTS_F32: [(usize, usize); 2] = [(73, 9), (75, 10)];

const XS: [f64; 6] = [0.3, 1.7, 9.5, 10.5, 33.0, -2.6];

/// Route P: `digamma(x + 1) = digamma(x) + 1/x`.
#[test]
fn digamma_recurrence() {
    for x in XS {
        let (p, p1) = (digamma(x).unwrap(), digamma(x + 1.0).unwrap());
        assert!(
            common::close(p1, p + 1.0 / x, 64.0),
            "x={x}: {p1} {}",
            p + 1.0 / x
        );
    }
}

/// Route P: `trigamma(x + 1) = trigamma(x) - 1/x^2`.
#[test]
fn trigamma_recurrence() {
    for x in XS {
        let (p, p1) = (trigamma(x).unwrap(), trigamma(x + 1.0).unwrap());
        assert!(
            common::close(p1, p - 1.0 / (x * x), 64.0),
            "x={x}: {p1} {}",
            p - 1.0 / (x * x)
        );
    }
}

/// Route P: `digamma(1) = -gamma_E` and `trigamma(1) = pi^2 / 6`.
#[test]
fn values_at_one() {
    assert!(common::close(
        digamma(1.0).unwrap(),
        -0.577_215_664_901_532_9,
        16.0
    ));
    let pi2_6 = core::f64::consts::PI * core::f64::consts::PI / 6.0;
    assert!(common::close(trigamma(1.0).unwrap(), pi2_6, 16.0));
}

/// Route P: `digamma(1 - x) - digamma(x) = pi / tan(pi x)`.
#[test]
fn digamma_reflection() {
    for x in [0.1_f64, 0.3, 0.7, 2.25] {
        let lhs = digamma(1.0 - x).unwrap() - digamma(x).unwrap();
        let rhs = core::f64::consts::PI / (core::f64::consts::PI * x).tan();
        assert!(common::close(lhs, rhs, 256.0), "x={x}: {lhs} {rhs}");
    }
}

/// The poles, and NaN or infinite input.
#[test]
fn poles_and_input_check() {
    for x in [0.0_f64, -1.0, -2.0, -1e20] {
        assert!(
            matches!(digamma(x), Err(Error::NoValue { .. })),
            "digamma {x}"
        );
        assert!(
            matches!(trigamma(x), Err(Error::NoValue { .. })),
            "trigamma {x}"
        );
    }
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            digamma(x),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            trigamma(x),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
}
