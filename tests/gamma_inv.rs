//! Replay and route P tests for the incomplete gamma inverses.
mod common;

use ricemath_special::gamma_inv::{gamma_p_inv, gamma_q_inv};
use ricemath_special::incomplete_gamma::{gamma_p, gamma_q};
use ricemath_special::{Error, ln_gamma};

#[test]
fn replay_p_f64() {
    let r = common::replay::<f64, _>("gamma_p_inv", |a| gamma_p_inv(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (137, 23));
}
#[test]
fn replay_q_f64() {
    let r = common::replay::<f64, _>("gamma_q_inv", |a| gamma_q_inv(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (143, 23));
}
#[test]
fn replay_p_f32() {
    let r = common::replay::<f32, _>("gamma_p_inv", |a| gamma_p_inv(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (101, 23));
}
#[test]
fn replay_q_f32() {
    let r = common::replay::<f32, _>("gamma_q_inv", |a| gamma_q_inv(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows), (102, 23));
}

// The fixture header assigns prefactor rounding to the tail computed first.
fn round_trip_close(a: f64, x: f64, target: f64, lower: bool) -> bool {
    let p = gamma_p(a, x).unwrap();
    let q = gamma_q(a, x).unwrap();
    let got = if lower { p } else { q };
    let first = if x >= a + 1.0 {
        q
    } else if a >= 1.0 {
        p
    } else {
        got
    };
    let method = first.abs() * ((a * libm::log(x)).abs() + x + ln_gamma(a + 1.0).unwrap().abs());
    (got - target).abs() <= 256.0 * f64::EPSILON * (target + method)
}

#[test]
fn round_trips() {
    let mut failures = Vec::new();
    for a in [1e-3, 0.5, 4.0, 300.0] {
        for p in [1e-50, 0.01, 0.5, 0.9] {
            let x = gamma_p_inv(a, p).unwrap();
            if x == 0.0 {
                // A root below the smallest subnormal cannot round-trip in f64.
                assert!(gamma_p(a, f64::from_bits(1)).unwrap() >= p);
            } else {
                let got = gamma_p(a, x).unwrap();
                if !round_trip_close(a, x, p, true) {
                    failures.push(format!(
                        "P a={a} p={p} x={x} error={} eps",
                        (got / p - 1.0) / f64::EPSILON
                    ));
                }
            }
            let x = gamma_q_inv(a, p).unwrap();
            if x == 0.0 {
                assert!(gamma_q(a, f64::from_bits(1)).unwrap() <= p);
            } else {
                let got = gamma_q(a, x).unwrap();
                if !round_trip_close(a, x, p, false) {
                    failures.push(format!(
                        "Q a={a} q={p} x={x} error={} eps",
                        (got / p - 1.0) / f64::EPSILON
                    ));
                }
            }
        }
    }
    common::finish("round trips", &failures);
}

#[test]
fn exponential_identity() {
    for p in [1e-8_f64, 0.3, 0.9] {
        assert!(common::close(
            gamma_p_inv(1.0, p).unwrap(),
            -(-p).ln_1p(),
            256.0
        ));
    }
}

#[test]
fn endpoints_and_invalid_inputs() {
    for a in [1e-10, 0.5, 1.0, 300.0, 1e4] {
        assert_eq!(gamma_p_inv(a, 0.0), Ok(0.0));
        assert_eq!(gamma_q_inv(a, 1.0), Ok(0.0));
        assert!(matches!(gamma_p_inv(a, 1.0), Err(Error::NoValue { .. })));
        assert!(matches!(gamma_q_inv(a, 0.0), Err(Error::NoValue { .. })));
    }
    for a in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            gamma_p_inv(a, f64::NAN),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            gamma_q_inv(a, f64::NAN),
            Err(Error::InvalidInput { name: "a", .. })
        ));
    }
    for p in [-0.1, 1.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            gamma_p_inv(1.0, p),
            Err(Error::InvalidInput { name: "p", .. })
        ));
        assert!(matches!(
            gamma_q_inv(1.0, p),
            Err(Error::InvalidInput { name: "q", .. })
        ));
    }
}

#[test]
fn subnormal_limits() {
    let min = f64::from_bits(1);
    assert_eq!(gamma_p_inv(1.0, min).unwrap(), min);
    let p = gamma_p(0.5, min).unwrap() * 0.5;
    assert_eq!(gamma_p_inv(0.5, p).unwrap(), 0.0);
    assert!(gamma_p(0.5, min).unwrap() >= p);
    assert_eq!(gamma_q_inv(0.001, 0.9).unwrap(), 0.0);
    assert!(gamma_q(0.001, min).unwrap() <= 0.9);

    let min = f32::from_bits(1);
    assert_eq!(gamma_p_inv(1.0_f32, min).unwrap(), min);
    let p = gamma_p(0.5_f32, min).unwrap() * 0.75;
    assert_eq!(gamma_p_inv(0.5_f32, p).unwrap(), 0.0);
    assert!(gamma_p(0.5_f32, min).unwrap() >= p);
    assert_eq!(gamma_q_inv(0.01_f32, 0.9).unwrap(), 0.0);
    assert!(gamma_q(0.01_f32, min).unwrap() <= 0.9);
}
