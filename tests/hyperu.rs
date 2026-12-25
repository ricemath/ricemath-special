//! Tests of `hyperu` against `tests/data/hyperu/hyperu.tsv` (mpmath `hyperu`, made by
//! `tools/oracle/gen_hyperu.py`) and the relations of DLMF 13.2.7 and 13.2.40.

use ricemath_special::Error;
use ricemath_special::hyp1f1::{hyp1f1, hyperu};

const DATA: &str = include_str!("data/hyperu/hyperu.tsv");

fn points() -> Vec<Vec<f64>> {
    let mut out = Vec::new();
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let (_, rest) = line.split_once('\t').unwrap();
        for p in rest.split(';') {
            out.push(p.split(',').map(|f| f.parse().unwrap()).collect());
        }
    }
    out
}

fn is_unsupported(e: &Error) -> bool {
    matches!(e, Error::NoValue { reason } if reason.starts_with("not supported"))
}

fn whole(v: f64) -> bool {
    (v - v.round()).abs() == 0.0
}

/// The documented unsupported sub-regions (`docs/expansion/kummer-hypergeometric-rs.md`).
/// Polynomial cases (`a` or `a - b + 1` a whole number <= 0) are supported, except P3.
fn documented_unsupported(a: f64, b: f64, x: f64) -> bool {
    let c = a - b + 1.0;
    if (a <= 0.0 && whole(a)) || (c <= 0.0 && whole(c)) {
        // P3: a polynomial of degree 25 or more at x >= 20 loses more than 1e14 in size.
        // P4: a - b + 1 within 1e-13 of such a number but not equal (decimal input): refused for x >= 100.
        return (-a.min(c) >= 25.0 && x >= 20.0) || x >= 100.0;
    }
    // N1: b a whole number. N2: b within 0.05 of a whole number. N3: x above the cancellation limit.
    (b - b.round()).abs() < 0.05 || x >= N3_X || a > 1.0 && x > 0.01
}

const N3_X: f64 = 1.0;

#[test]
fn u_reference() {
    let pts = points();
    assert!(pts.len() >= 1000, "{} points", pts.len());
    let (mut worst, mut worst_at, mut unsupported, mut checked) = (0.0_f64, (0.0, 0.0, 0.0), 0, 0);
    let mut bad = Vec::new();
    for p in &pts {
        let (a, b, x, want, near_zero) = (p[0], p[1], p[2], p[3], p[4] > 0.5);
        match hyperu(a, b, x) {
            Ok(got) => {
                if !near_zero {
                    let err = ((got - want) / want).abs();
                    if err > worst {
                        worst = err;
                        worst_at = (a, b, x);
                    }
                    if err > 1e-13 {
                        bad.push(format!(
                            "U({a},{b},{x}) = {got:e}, want {want:e}, err {err:e}"
                        ));
                    }
                    checked += 1;
                }
            }
            Err(e) if is_unsupported(&e) => {
                if !documented_unsupported(a, b, x) {
                    bad.push(format!("undocumented unsupported U({a},{b},{x})"));
                }
                unsupported += 1;
            }
            Err(e) => panic!("U({a},{b},{x}): {e:?}"),
        }
    }
    eprintln!("U: worst {worst:e} at {worst_at:?}; checked {checked}; unsupported {unsupported}");
    let acc: Vec<_> = bad.iter().filter(|s| s.contains("err")).collect();
    eprintln!("ACC {} {:?}", acc.len(), &acc[..acc.len().min(12)]);
    assert!(
        bad.is_empty(),
        "{} bad, first: {:?}",
        bad.len(),
        &bad[..bad.len().min(40)]
    );
    assert!(checked >= 500);
}

#[test]
fn u_spot_values() {
    let u = hyperu(0.5, 0.5, 1.0).unwrap();
    assert!(((u - 0.757_872_156_141_312_1) / 0.757_872_156_141_312_1).abs() <= 1e-13);
    // b = 1 is a whole number and a = 1 is not a polynomial case: no confirmed method.
    let e = hyperu(1.0, 1.0, 1.0).unwrap_err();
    assert!(is_unsupported(&e), "{e:?}");
}

#[test]
fn u_polynomial() {
    for b in [-2.5, 0.0, 0.3, 1.0, 7.0] {
        for x in [0.01, 1.0, 20.0] {
            assert_eq!(hyperu(0.0, b, x).unwrap(), 1.0);
        }
    }
    // U(-m, b, x) = (-1)^m (b)_m M(-m, b, x), DLMF 13.2.7, against hyp1f1.
    for m in [1_u32, 2, 5] {
        for (b, x) in [(0.3, 1.0), (2.5, 3.0), (7.0, 0.5), (1.5, 10.0)] {
            let mut rf = 1.0;
            for j in 0..m {
                rf *= b + f64::from(j);
            }
            let want = if m % 2 == 0 { rf } else { -rf } * hyp1f1(-f64::from(m), b, x).unwrap();
            let got = hyperu(-f64::from(m), b, x).unwrap();
            assert!(
                ((got - want) / want).abs() <= 1e-13,
                "m={m} b={b} x={x}: {got} {want}"
            );
        }
    }
    // U(-1, b, x) = x - b exactly (the case m = 1).
    assert!((hyperu(-1.0, 3.0, 5.0).unwrap() - 2.0).abs() < 1e-14);
    // U(-2, b, x) = x^2 - 2 (b + 1) x + b (b + 1).
    let v = hyperu(-2.0, 2.0, 4.0).unwrap();
    assert!((v - (16.0 - 24.0 + 6.0)).abs() < 1e-13);
}

#[test]
fn u_near_integer_b() {
    let mut n_checked = 0;
    for p in points() {
        let (a, b, x, want, near_zero) = (p[0], p[1], p[2], p[3], p[4] > 0.5);
        let d = (b - b.round()).abs();
        if d > 1.1e-4 || near_zero {
            continue;
        }
        match hyperu(a, b, x) {
            Ok(got) => {
                assert!(
                    ((got - want) / want).abs() <= 1e-13,
                    "U({a},{b},{x}) = {got:e}, want {want:e}"
                );
                n_checked += 1;
            }
            Err(e) => assert!(is_unsupported(&e), "{e:?}"),
        }
    }
    assert!(n_checked > 0);
}

#[test]
fn u_invalid_input() {
    let bad_x = [0.0, -1.0, 700.5, f64::NAN, f64::INFINITY];
    for x in bad_x {
        assert!(
            matches!(
                hyperu(1.5, 2.5, x),
                Err(Error::InvalidInput { name: "x", .. })
            ),
            "x={x}"
        );
    }
    assert!(matches!(
        hyperu(30.5, 2.5, 1.0),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        hyperu(-31.0, 2.5, 1.0),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        hyperu(1.5, 30.5, 1.0),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        hyperu(1.5, -30.5, 1.0),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        hyperu(f64::NAN, 2.5, 1.0),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}
