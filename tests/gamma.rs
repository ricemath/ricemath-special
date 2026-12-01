//! Tests of the gamma family of the seed: the replay of every fixture row with the routes O,
//! X and P, and properties of Gamma.

mod common;

use ricemath_special::gamma::{gamma, gamma_sign, ln_gamma};
use ricemath_special::{Error, Float};

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    [
        counts(common::replay::<T, _>("gamma", |a| gamma(a[0]))),
        counts(common::replay::<T, _>("ln_gamma", |a| ln_gamma(a[0]))),
        counts(common::replay::<T, _>("gamma_sign", |a| gamma_sign(a[0]))),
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

const COUNTS_F64: [(usize, usize); 3] = [(78, 18), (87, 9), (87, 8)];
const COUNTS_F32: [(usize, usize); 3] = [(69, 25), (76, 11), (78, 11)];

const XS: [f64; 14] = [
    1e-8, 0.1, 0.3, 0.5, 0.9, 1.3, 2.7, 4.4, 9.5, 10.5, 25.25, 60.75, -0.3, -7.6,
];

/// Route P: the recurrence Gamma(x + 1) = x Gamma(x).
#[test]
fn recurrence() {
    for x in XS {
        let (g, g1) = (gamma(x).unwrap(), gamma(x + 1.0).unwrap());
        assert!(common::close(g1, x * g, 64.0), "x={x}: {g1} {g}");
    }
}

/// Route P: the reflection Gamma(x) Gamma(1 - x) = pi / sin(pi x).
#[test]
fn reflection() {
    for x in [0.1_f64, 0.25, 0.3, 0.5, 0.75, 1.5, -2.25, 3.7] {
        let lhs = gamma(x).unwrap() * gamma(1.0 - x).unwrap();
        let rhs = core::f64::consts::PI / (core::f64::consts::PI * x).sin();
        assert!(common::close(lhs, rhs, 128.0), "x={x}: {lhs} {rhs}");
    }
}

/// Route P: the duplication formula Gamma(x) Gamma(x + 1/2) = 2^(1 - 2x) sqrt(pi) Gamma(2x).
#[test]
fn duplication() {
    for x in [0.3_f64, 1.0, 2.6, 7.25, 30.5] {
        let lhs = gamma(x).unwrap() * gamma(x + 0.5).unwrap();
        let rhs =
            2.0_f64.powf(1.0 - 2.0 * x) * core::f64::consts::PI.sqrt() * gamma(2.0 * x).unwrap();
        assert!(common::close(lhs, rhs, 256.0), "x={x}: {lhs} {rhs}");
    }
}

/// Route P: `exp(ln_gamma(x))` * `gamma_sign(x)` = gamma(x), and Gamma(n) = (n - 1)!.
#[test]
fn ln_gamma_and_sign_give_gamma() {
    for x in XS {
        let g = gamma(x).unwrap();
        let e = ln_gamma(x).unwrap().exp() * gamma_sign(x).unwrap();
        assert!(common::close(e, g, 512.0), "x={x}: {e} {g}");
    }
    let mut f = 1.0_f64;
    for n in 1..=25 {
        assert!(
            common::close(gamma(f64::from(n)).unwrap(), f, 16.0),
            "n={n}"
        );
        f *= f64::from(n);
    }
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for x in [0.25_f32, 1.5, 3.0, 7.7, 12.0, 30.0, -0.5, -3.3] {
        let x64 = f64::from(x);
        let pairs = [
            (gamma(x).unwrap(), gamma(x64).unwrap()),
            (ln_gamma(x).unwrap(), ln_gamma(x64).unwrap()),
        ];
        for (a, b) in pairs {
            let rel = (f64::from(a) - b).abs() / b.abs().max(1.0);
            assert!(rel < 64.0 * f64::from(f32::EPSILON), "x={x}: {a} {b}");
        }
    }
}

/// The poles, the input check and the overflow.
#[test]
fn poles_overflow_and_input_check() {
    for x in [0.0_f64, -0.0, -1.0, -2.0, -1e20] {
        assert!(matches!(gamma(x), Err(Error::NoValue { .. })), "x={x}");
        assert!(matches!(ln_gamma(x), Err(Error::NoValue { .. })), "x={x}");
        assert!(matches!(gamma_sign(x), Err(Error::NoValue { .. })), "x={x}");
    }
    assert!(matches!(gamma(171.7_f64), Err(Error::NoValue { .. })));
    assert!(matches!(gamma(35.1_f32), Err(Error::NoValue { .. })));
    assert!(ln_gamma(1e300_f64).is_ok());
    assert!(matches!(
        gamma(f64::NAN),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        ln_gamma(f32::INFINITY),
        Err(Error::InvalidInput { name: "x", .. })
    ));
}
