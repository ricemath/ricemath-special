#![expect(
    clippy::cast_possible_truncation,
    reason = "the data rows hold f32-exact inputs"
)]
//! Tests of the `_u` and `_f32` forms of `hyp1f1`, `hyp1f1_regularized`, `ln_hyp1f1` and `hyperu`
//! against `tests/data/hyp1f1/forms.tsv` (made by `tools/oracle/gen_kummer_forms.py`, mpmath, 50 digits).

use ricemath_special::Error;
use ricemath_special::hyp1f1::{
    hyp1f1, hyp1f1_f32, hyp1f1_regularized_f32, hyp1f1_u, hyperu, hyperu_f32, hyperu_u,
    ln_hyp1f1_f32,
};
use ricemath_special::uncertain::{Measured, UncertainError};

const DATA: &str = include_str!("data/hyp1f1/forms.tsv");

fn rows(kind: &str) -> Vec<Vec<f64>> {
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

fn rel(got: f64, want: f64) -> f64 {
    (got - want).abs() / want.abs().max(1e-300)
}

#[test]
fn forms_derivative_check_in_data() {
    // The generator wrote one row per formula; both agree, so both forms exist.
    let n = DATA
        .lines()
        .filter(|l| l.starts_with("# deriv_check "))
        .count();
    assert_eq!(n, 2);
    for l in DATA.lines().filter(|l| l.starts_with("# deriv_check ")) {
        assert!(l.ends_with(",1"), "{l}");
        let n: usize = l.split(',').nth(1).unwrap().parse().unwrap();
        assert!(n >= 20);
    }
}

#[test]
fn forms_uncertainty() {
    let (mut worst_v, mut worst_s, mut count) = (0.0_f64, 0.0_f64, 0);
    for p in rows("hyp1f1_u") {
        let (a, b, x, sx, v, d) = (p[0], p[1], p[2], p[3], p[4], p[5]);
        let r = hyp1f1_u(a, b, Measured::new(x, sx).unwrap()).unwrap();
        assert_eq!(r.value.to_bits(), hyp1f1(a, b, x).unwrap().to_bits());
        worst_v = worst_v.max(rel(r.value, v));
        worst_s = worst_s.max(rel(r.std_dev, d.abs() * sx));
        count += 1;
    }
    assert!(count >= 100);
    assert!(worst_v < 1e-13 && worst_s < 1e-12, "{worst_v} {worst_s}");

    let (mut ok, mut worst_s) = (0, 0.0_f64);
    for p in rows("hyperu_u") {
        let (a, b, x, sx, v, d) = (p[0], p[1], p[2], p[3], p[4], p[5]);
        match hyperu_u(a, b, Measured::new(x, sx).unwrap()) {
            Ok(r) => {
                assert!(rel(r.value, v) < 1e-12, "{a} {b} {x}");
                assert!(
                    rel(r.std_dev, d.abs() * sx) < 1e-11,
                    "{a} {b} {x} {} {}",
                    r.std_dev,
                    d * sx
                );
                ok += 1;
                worst_s = worst_s.max(rel(r.std_dev, d.abs() * sx));
            }
            Err(UncertainError::Unavailable(u)) => assert!(u.reason.starts_with("not supported")),
            Err(UncertainError::Plain(Error::NoValue { reason })) => {
                assert!(reason.starts_with("not supported"));
            }
            Err(e) => panic!("{e}"),
        }
    }
    assert!(ok >= 20, "only {ok} supported U points");
    // exact input: zero uncertainty
    let r = hyp1f1_u(1.0, 2.0, Measured::exact(1.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let r = hyp1f1_u(1.0, 2.0, Measured::new(1.0, 0.01).unwrap()).unwrap();
    assert!((r.std_dev - 0.01).abs() < 1e-12);
}

#[test]
fn forms_f32() {
    for p in rows("hyp1f1_f32") {
        let (a, b, x, v) = (p[0] as f32, p[1] as f32, p[2] as f32, p[4]);
        let r = f64::from(hyp1f1_f32(a, b, x).unwrap());
        assert!(rel(r, v) < 1e-6, "{a} {b} {x}: {r} {v}");
    }
    for p in rows("hyp1f1_regularized_f32") {
        let (a, b, x, v) = (p[0] as f32, p[1] as f32, p[2] as f32, p[4]);
        let r = f64::from(hyp1f1_regularized_f32(a, b, x).unwrap());
        assert!(rel(r, v) < 1e-6, "{a} {b} {x}: {r} {v}");
        let (l, s) = ln_hyp1f1_f32(a, b, x).unwrap();
        let m = f64::from(hyp1f1_f32(a, b, x).unwrap());
        assert_eq!(f64::from(s), m.signum());
        assert!((f64::from(l) - m.abs().ln()).abs() < 1e-5 * m.abs().ln().abs().max(1.0));
    }
    let mut ok = 0;
    for p in rows("hyperu_f32") {
        let (a, b, x, v) = (p[0] as f32, p[1] as f32, p[2] as f32, p[4]);
        if let Ok(r) = hyperu_f32(a, b, x) {
            assert!(rel(f64::from(r), v) < 1e-6, "{a} {b} {x}");
            ok += 1;
        }
    }
    assert!(ok >= 20);
    // f32 overflow is an error, not an infinity
    assert!(matches!(
        hyp1f1_f32(1.0, 1.0, 100.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn forms_invalid_input() {
    let m = Measured::new(1.0, 0.1).unwrap();
    assert!(matches!(
        hyp1f1_u(f64::NAN, 1.0, m),
        Err(UncertainError::Plain(Error::InvalidInput { name: "a", .. }))
    ));
    assert!(matches!(
        hyp1f1_u(1.0, 0.0, m),
        Err(UncertainError::Plain(Error::InvalidInput { name: "b", .. }))
    ));
    assert!(matches!(
        hyp1f1_u(1.0, 1.0, Measured::new(1000.0, 0.1).unwrap()),
        Err(UncertainError::Plain(Error::InvalidInput { name: "x", .. }))
    ));
    // the derivative needs a = 51: not supported, no number
    assert!(matches!(
        hyp1f1_u(50.0, 2.0, m),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        hyperu_u(1.0, 1.0, Measured::new(0.0, 0.1).unwrap()),
        Err(UncertainError::Plain(Error::InvalidInput { name: "x", .. }))
    ));
    // a + 1 = 31 is outside the region of hyperu
    let e = hyperu_u(30.0, 0.5, Measured::new(0.01, 0.001).unwrap());
    assert!(
        matches!(e, Err(UncertainError::Unavailable(u)) if u.reason.starts_with("not supported"))
    );
    assert!(hyp1f1_f32(f32::NAN, 1.0, 1.0).is_err());
    assert!(hyp1f1_f32(1.0, 0.0, 1.0).is_err());
    assert!(hyperu_f32(1.0, 1.0, -1.0).is_err());
    assert!(hyperu_f32(0.5, 0.5, f32::INFINITY).is_err());
    assert!(hyperu(0.5, 0.5, 0.0).is_err());
}
