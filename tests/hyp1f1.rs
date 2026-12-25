//! Tests of `hyp1f1`, `hyp1f1_regularized` and `ln_hyp1f1` against `tests/data/hyp1f1/hyp1f1.tsv`
//! (mpmath `hyp1f1`, made by `tools/oracle/gen_hyp1f1.py`) and the algebra of DLMF 13.2.2.

use ricemath_special::Error;
use ricemath_special::hyp1f1::{hyp1f1, hyp1f1_regularized, ln_hyp1f1};

const DATA: &str = include_str!("data/hyp1f1/hyp1f1.tsv");

/// The rows of one kind: each point is the list of its fields.
fn points(kind: &str) -> Vec<Vec<f64>> {
    let mut out = Vec::new();
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let (k, rest) = line.split_once('\t').unwrap();
        if k == kind {
            for p in rest.split(';') {
                out.push(p.split(',').map(|f| f.parse().unwrap()).collect());
            }
        }
    }
    out
}

fn is_unsupported(e: &Error) -> bool {
    matches!(e, Error::NoValue { reason } if reason.starts_with("not supported"))
}

/// The documented unsupported sub-regions (`docs/expansion/kummer-hypergeometric-rs.md`).
fn documented_unsupported(a: f64, b: f64, x: f64) -> bool {
    let _ = b;
    // U1: a <= -25 and 5 <= x <= 400. U2: a >= 20 and -400 <= x <= -5.
    (a <= -25.0 && (5.0..=400.0).contains(&x)) || (a >= 20.0 && (-400.0..=-5.0).contains(&x))
}

#[test]
fn m_reference() {
    let pts = points("hyp1f1");
    assert!(pts.len() >= 2000, "{} points", pts.len());
    let (mut worst, mut unsupported, mut checked) = (0.0_f64, 0, 0);
    for p in &pts {
        let (a, b, x, want, near_zero) = (p[0], p[1], p[2], p[3], p[4] > 0.5);
        match hyp1f1(a, b, x) {
            Ok(got) => {
                if !near_zero {
                    let err = ((got - want) / want).abs();
                    assert!(
                        err <= 1e-13,
                        "M({a},{b},{x}) = {got:e}, want {want:e}, err {err:e}"
                    );
                    worst = worst.max(err);
                    checked += 1;
                }
            }
            Err(e) if is_unsupported(&e) => {
                assert!(
                    documented_unsupported(a, b, x),
                    "undocumented unsupported M({a},{b},{x})"
                );
                unsupported += 1;
            }
            Err(Error::NoValue { reason }) if reason.starts_with("overflow") => {
                assert!(
                    want.abs() > 1e300 || want.is_infinite(),
                    "M({a},{b},{x}) overflow"
                );
            }
            Err(e) => panic!("M({a},{b},{x}): {e}"),
        }
    }
    eprintln!(
        "m_reference: {checked} checked, {unsupported} unsupported, worst relative error {worst:e}"
    );
}

fn close(got: f64, want: f64) -> bool {
    ((got - want) / want).abs() <= 1e-13
}

#[test]
fn m_special_cases() {
    for &x in &[-30.0, -2.5, -0.1, 0.3, 1.0, 7.0, 60.0, 300.0, -300.0] {
        for &a in &[-3.0, 0.0, 0.5, 2.0] {
            // M(0, b, x) = 1 and M(a, b, 0) = 1.
            assert!(close(hyp1f1(0.0, 2.5, x).unwrap(), 1.0));
            assert!(close(hyp1f1(a, 2.5, 0.0).unwrap(), 1.0));
        }
        for &a in &[0.5, 1.0, 3.7, 20.0, -2.5] {
            assert!(close(hyp1f1(a, a, x).unwrap(), x.exp()), "M(a,a,{x})");
        }
        assert!(
            close(hyp1f1(1.0, 2.0, x).unwrap(), x.exp_m1() / x),
            "M(1,2,{x})"
        );
    }
    assert!(close(
        hyp1f1(1.0, 2.0, 1.0).unwrap(),
        core::f64::consts::E - 1.0
    ));
    assert!(close(
        hyp1f1(0.5, 1.5, -1.0).unwrap(),
        0.746_824_132_812_427
    ));
}

#[test]
fn m_regularized() {
    let pts = points("hyp1f1_regularized");
    assert!(
        pts.iter().any(|p| p[1] == 0.0)
            && pts.iter().any(|p| p[1] + 1.0 == 0.0)
            && pts.iter().any(|p| p[1] + 2.0 == 0.0)
    );
    let mut worst = 0.0_f64;
    for p in &pts {
        let (a, b, x, want) = (p[0], p[1], p[2], p[3]);
        match hyp1f1_regularized(a, b, x) {
            Ok(got) => {
                assert!(got.is_finite());
                let err = ((got - want) / want).abs();
                assert!(
                    err <= 1e-13 || want == 0.0 && got == 0.0,
                    "R({a},{b},{x}) = {got:e}, want {want:e}"
                );
                worst = worst.max(err);
            }
            // U3: exact zeros of M, where the loss is infinite (for example M(0.5, -0.5, 0.5) = 0).
            Err(e) if is_unsupported(&e) => {
                assert!(
                    documented_unsupported(a, b, x) || want.abs() < 1e-12,
                    "R({a},{b},{x})"
                );
            }
            Err(e) => panic!("R({a},{b},{x}): {e}"),
        }
    }
    eprintln!("m_regularized: worst relative error {worst:e}");
}

#[test]
fn m_ln() {
    let pts = points("ln_hyp1f1");
    assert!(pts.iter().any(|p| p[4] > 0.0) && pts.iter().any(|p| p[4] < 0.0));
    let mut worst = 0.0_f64;
    for p in &pts {
        let (a, b, x, want, sign) = (p[0], p[1], p[2], p[3], p[4]);
        match ln_hyp1f1(a, b, x) {
            Ok((ln, s)) => {
                assert_eq!(s, sign, "sign of M({a},{b},{x})");
                let err = (ln - want).abs() / want.abs().max(1.0);
                assert!(err <= 1e-13, "ln M({a},{b},{x}) = {ln}, want {want}");
                worst = worst.max(err);
            }
            Err(e) if is_unsupported(&e) => {
                assert!(documented_unsupported(a, b, x), "ln M({a},{b},{x})");
            }
            Err(e) => panic!("{e}"),
        }
    }
    eprintln!("m_ln: worst error {worst:e}");
}

#[test]
fn m_invalid_input() {
    let bad = |r: Result<f64, Error>, who: &str| {
        assert!(
            matches!(r, Err(Error::InvalidInput { name, .. }) if name == who),
            "{who}: {r:?}"
        );
    };
    for f in [hyp1f1, |a, b, x| ln_hyp1f1(a, b, x).map(|v| v.0)] {
        bad(f(1.0, -1.0, 1.0), "b");
        bad(f(1.0, -3.0 + 1e-10, 1.0), "b");
        bad(f(1.0, 0.0, 1.0), "b");
        bad(f(1.0, 1e-4, 1.0), "b");
        bad(f(1.0, 101.0, 1.0), "b");
        bad(f(51.0, 2.0, 1.0), "a");
        bad(f(-50.5, 2.0, 1.0), "a");
        bad(f(1.0, 2.0, 700.5), "x");
        bad(f(1.0, 2.0, -701.0), "x");
        bad(f(f64::NAN, 2.0, 1.0), "a");
        bad(f(1.0, f64::INFINITY, 1.0), "b");
        bad(f(1.0, 2.0, f64::NAN), "x");
    }
    bad(hyp1f1_regularized(51.0, 2.0, 1.0), "a");
    bad(hyp1f1_regularized(1.0, 2.0, 701.0), "x");
    bad(hyp1f1_regularized(1.0, -100.5, 1.0), "b");
    assert!(hyp1f1_regularized(1.0, -1.0, 1.0).unwrap().is_finite());
}
