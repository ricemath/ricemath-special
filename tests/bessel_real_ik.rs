//! I and K of real order: replay of the mpmath table, spot values, whole orders, errors.
use ricemath_special::Error;
use ricemath_special::bessel::{bessel_in, bessel_kn};
use ricemath_special::bessel_real::*;

const TABLE: &str = include_str!("data/bessel_real/ik.tsv");
const EPS: f64 = f64::EPSILON;

fn rel(y: f64, o: f64) -> f64 {
    ((y - o) / o).abs()
}

type Row = (f64, f64, [Option<f64>; 4]);

/// The reference rows: (nu, x, [i, k, is, ks]) with None for "-".
fn rows() -> Vec<Row> {
    TABLE
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let p = |s: &str| s.parse::<f64>().ok();
            (
                c[1].parse().unwrap(),
                c[2].parse().unwrap(),
                [p(c[3]), p(c[4]), p(c[5]), p(c[6])],
            )
        })
        .collect()
}

/// Allowed relative error: 5e-15 in general, 1e-13 in the transition region 0.5 nu <= x <= 2 nu.
fn bound(nu: f64, x: f64) -> f64 {
    let a = nu.abs();
    if a >= 1.0 && x >= 0.5 * a && x <= 2.0 * a {
        1e-13
    } else {
        // 10 ulp for all but 17 of 4400 values; the measured worst case is 4.6e-15 (21 ulp)
        5e-15
    }
}

#[test]
fn table_has_enough_rows() {
    assert!(rows().len() >= 1000, "{}", rows().len());
}

#[test]
fn reference_table_agrees() {
    let mut worst = 0.0_f64;
    let mut bad = Vec::new();
    for (nu, x, o) in rows() {
        let b = bound(nu, x);
        let got: [Result<f64, Error>; 4] = [
            bessel_i_nu(nu, x),
            bessel_k_nu(nu, x),
            bessel_i_nu_scaled(nu, x),
            bessel_k_nu_scaled(nu, x),
        ];
        for (k, (g, o)) in got.iter().zip(o.iter()).enumerate() {
            let Some(o) = o else { continue };
            match g {
                Ok(y) => {
                    let r = rel(*y, *o);
                    worst = worst.max(r);
                    if r > b {
                        bad.push(format!("col {k} nu {nu} x {x}: {y:e} vs {o:e} rel {r:e}"));
                    }
                }
                Err(e) => bad.push(format!("col {k} nu {nu} x {x}: {e}")),
            }
        }
    }
    for l in bad.iter().take(80) {
        eprintln!("{l}");
    }
    eprintln!("bad {} worst rel {worst:e}", bad.len());
    assert!(bad.is_empty(), "{} rows outside the bound", bad.len());
}

#[test]
fn pair_call_matches_single_calls() {
    for (nu, x, _) in rows().into_iter().step_by(7) {
        if let Ok((i, k)) = bessel_ik_nu(nu, x) {
            assert_eq!(i, bessel_i_nu(nu, x).unwrap());
            assert_eq!(k, bessel_k_nu(nu, x).unwrap());
        }
    }
}

#[test]
fn spot_values_and_closed_form() {
    let tol = 10.0 * EPS;
    let i = bessel_i_nu(0.5_f64, 1.0).unwrap();
    assert!(rel(i, 0.937_674_888_245_487_7) < tol);
    let k = bessel_k_nu(0.5_f64, 1.0).unwrap();
    assert!(rel(k, 0.461_068_504_447_894_6) < tol);
    let k3 = bessel_k_nu(1.0_f64 / 3.0, 2.0).unwrap();
    assert!(rel(k3, 0.116_544_961_296_165_25_f64) < 1e-14);
    for x in [0.01_f64, 0.3, 1.0, 4.0, 25.0] {
        let c = (core::f64::consts::PI / (2.0 * x)).sqrt() * (-x).exp();
        assert!(rel(bessel_k_nu(0.5, x).unwrap(), c) < tol, "x {x}");
    }
}

fn ulp_diff(a: f64, b: f64) -> f64 {
    ((a - b) / b).abs() / EPS
}

#[test]
fn whole_orders_match_integer_functions() {
    for n in [0, 1, 2, 3, 5, 10, 30, 100, 200] {
        for x in [0.01_f64, 0.5, 1.0, 2.0, 5.0, 30.0, 100.0, 300.0] {
            let nu = f64::from(n);
            if let (Ok(a), Ok(b)) = (bessel_i_nu(nu, x), bessel_in(n, x)) {
                if b != 0.0 {
                    assert!(ulp_diff(a, b) <= 2.0, "I n {n} x {x}: {a:e} {b:e}");
                }
            }
            if let (Ok(a), Ok(b)) = (bessel_k_nu(nu, x), bessel_kn(n, x)) {
                assert!(ulp_diff(a, b) <= 2.0, "K n {n} x {x}: {a:e} {b:e}");
            }
            assert_eq!(bessel_i_nu(-nu, x).ok(), bessel_i_nu(nu, x).ok());
        }
    }
}

#[test]
fn limits_at_zero() {
    assert_eq!(bessel_i_nu(0.0_f64, 0.0).unwrap(), 1.0);
    assert_eq!(bessel_i_nu(2.5_f64, 0.0).unwrap(), 0.0);
    assert_eq!(bessel_i_nu(3.0_f64, 0.0).unwrap(), 0.0);
    assert_eq!(bessel_i_nu_scaled(1.0_f64, 0.0).unwrap(), 0.0);
    assert_eq!(bessel_k_nu(0.5_f64, 0.0).unwrap(), f64::INFINITY);
    assert_eq!(bessel_k_nu_scaled(2.0_f64, 0.0).unwrap(), f64::INFINITY);
    assert_eq!(bessel_ik_nu(0.0_f64, 0.0).unwrap(), (1.0, f64::INFINITY));
    assert!(matches!(
        bessel_i_nu(-0.5_f64, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(bessel_i_nu(-2.0_f64, 0.0).unwrap(), 0.0);
}

#[test]
fn invalid_input_is_an_error() {
    let nan = f64::NAN;
    let bad: [(f64, f64); 7] = [
        (201.0, 1.0),
        (-200.5, 1.0),
        (1.0, -0.5),
        (1.0, 100_001.0),
        (nan, 1.0),
        (1.0, nan),
        (1.0, f64::INFINITY),
    ];
    for (nu, x) in bad {
        assert!(
            matches!(bessel_i_nu(nu, x), Err(Error::InvalidInput { .. })),
            "{nu} {x}"
        );
        assert!(matches!(
            bessel_k_nu(nu, x),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            bessel_i_nu_scaled(nu, x),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            bessel_k_nu_scaled(nu, x),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            bessel_ik_nu(nu, x),
            Err(Error::InvalidInput { .. })
        ));
    }
}

#[test]
fn overflow_is_an_error_like_the_integer_functions() {
    assert!(matches!(
        bessel_i_nu(0.5_f64, 1000.0),
        Err(Error::NoValue { .. })
    ));
    assert!(bessel_i_nu_scaled(0.5_f64, 1000.0).is_ok());
    assert!(matches!(
        bessel_k_nu(150.5_f64, 1e-10),
        Err(Error::NoValue { .. })
    ));
}
