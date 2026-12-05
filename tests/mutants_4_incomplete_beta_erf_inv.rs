//! Observable boundaries for incomplete beta, inverse error functions and polygamma.

use ricemath_special::Error;
use ricemath_special::erf_inv::{erf_inv, erfc_inv, normal_quantile};
use ricemath_special::polygamma::{digamma, dilog, polygamma, trigamma};

// Given inverse endpoints, when evaluated, then infinite limits retain their error kind.
#[test]
fn inverse_endpoints_and_signed_zero() {
    for p in [-1.0_f32, 1.0] {
        assert!(matches!(erf_inv(p), Err(Error::NoValue { .. })));
    }
    for p in [0.0_f32, 1.0] {
        assert!(matches!(normal_quantile(p), Err(Error::NoValue { .. })));
    }
    assert_eq!(erf_inv(-0.0_f32).unwrap().to_bits(), 0.0_f32.to_bits());
    assert_eq!(erfc_inv(1.0_f32).unwrap().to_bits(), 0.0_f32.to_bits());
}

// Given a pole, when any polygamma order is evaluated, then it is not a domain error.
#[test]
fn polygamma_zero_is_a_pole() {
    for x in [-0.0_f64, 0.0] {
        assert!(matches!(digamma(x), Err(Error::NoValue { .. })));
        assert!(matches!(trigamma(x), Err(Error::NoValue { .. })));
        assert!(matches!(polygamma(2, x), Err(Error::NoValue { .. })));
    }
}

// Given Li_2(-1), when evaluated, then the alternating square sum is -pi²/12.
#[test]
fn dilogarithm_at_minus_one() {
    let expected = -core::f64::consts::PI * core::f64::consts::PI / 12.0;
    let got = dilog(-1.0_f64).unwrap();
    assert!((got - expected).abs() <= 2.0 * f64::EPSILON);
}

// Given independent oracle rows, when evaluated, then recurrence and summation retain ulp accuracy.
#[test]
fn polygamma_and_zeta_oracle_rounding() {
    for line in include_str!("data/polygamma_n.tsv").lines() {
        let row: Vec<_> = line.split_whitespace().collect();
        if row.first() != Some(&"polygamma") || row[7] != "-" {
            continue;
        }
        let n = row[1].parse().unwrap();
        let x: f64 = row[2].parse().unwrap();
        let expected: f64 = row[3].parse().unwrap();
        let got = polygamma(n, x).unwrap();
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= 8,
            "n={n}, x={x}: {got} vs {expected}"
        );
    }
    for line in include_str!("data/zeta.tsv").lines() {
        let row: Vec<_> = line.split_whitespace().collect();
        if row.first() != Some(&"zeta") || row[3] != "-" {
            continue;
        }
        let s: f64 = row[1].parse().unwrap();
        if s < 0.0 {
            continue;
        }
        let expected: f64 = row[4].parse().unwrap();
        let got = ricemath_special::polygamma::zeta(s).unwrap();
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= 8,
            "s={s}: {got} vs {expected}"
        );
    }
}
