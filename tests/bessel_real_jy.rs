//! J and Y of real order: replay of the mpmath table, spot values, whole orders, zero, errors.
use ricemath_special::Error;
use ricemath_special::bessel::{bessel_jn, bessel_yn};
use ricemath_special::bessel_real::*;

const TABLE: &str = include_str!("data/bessel_real/jy.tsv");

type Row = (f64, f64, [Option<f64>; 2]);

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
                [p(c[3]), p(c[4])],
            )
        })
        .collect()
}

/// The region that docs/expansion/bessel-real-order-rs.md lists as supported for non-whole nu:
/// nu at least 0.25 from a whole number and x <= 1.5 sqrt(|nu| + 1) (whole nu: every x).
fn listed_supported(nu: f64, x: f64) -> bool {
    let d = (nu - nu.round()).abs();
    d < 1e-12 || (d >= 0.25 && x <= 1.5 * (nu.abs() + 1.0).sqrt())
}

/// Allowed relative error: 10 ulp in general, 1e-13 in the transition region 0.5 nu <= x <= 2 nu.
fn bound(nu: f64, x: f64) -> f64 {
    let a = nu.abs();
    if (nu - nu.round()).abs() < 1e-12 {
        // whole order: the result of the integer functions (Y at x = 0.1, n = 50 and 100 is 3e-15 off)
        1e-14
    } else if a >= 1.0 && x >= 0.5 * a && x <= 2.0 * a {
        1e-13
    } else {
        2.2e-15
    }
}

fn near(y: f64, o: f64, b: f64) -> bool {
    ((y - o) / o).abs() <= b || (y - o).abs() <= 1e-15
}

fn ulp_diff(a: f64, b: f64) -> f64 {
    ((a - b) / b).abs() / f64::EPSILON
}

#[test]
fn table_has_enough_rows() {
    assert!(rows().len() >= 1000, "{}", rows().len());
}

#[test]
fn reference_table_agrees() {
    let (mut worst, mut worst_abs, mut ok, mut refused, mut bad) =
        (0.0_f64, 0.0_f64, 0, 0, Vec::new());
    for (nu, x, o) in rows() {
        let b = bound(nu, x);
        let got = [bessel_j_nu(nu, x), bessel_y_nu(nu, x)];
        let pair = bessel_jy_nu(nu, x);
        for (k, (g, o)) in got.iter().zip(o.iter()).enumerate() {
            let Some(o) = o else { continue };
            match g {
                Ok(y) => {
                    ok += 1;
                    if near(*y, *o, b) {
                        if o.abs() >= 1e-3 {
                            worst = worst.max(((y - o) / o).abs());
                        }
                        worst_abs = worst_abs.max((y - o).abs() / o.abs().max(1.0));
                    } else {
                        bad.push(format!("col {k} nu {nu} x {x}: {y:e} vs {o:e}"));
                    }
                    if let Ok(p) = &pair {
                        let py = if k == 0 { p.0 } else { p.1 };
                        assert_eq!(py.to_bits(), y.to_bits(), "pair = single, nu {nu} x {x}");
                    }
                }
                Err(Error::NoValue { reason }) => {
                    refused += 1;
                    if !reason.starts_with("not supported") || listed_supported(nu, x) {
                        bad.push(format!(
                            "col {k} nu {nu} x {x}: refused ({reason}) in a listed region"
                        ));
                    }
                }
                Err(e) => bad.push(format!("col {k} nu {nu} x {x}: {e}")),
            }
        }
    }
    println!("ok {ok} refused {refused} worst relative {worst:e} worst absolute {worst_abs:e}");
    assert!(
        bad.is_empty(),
        "{} bad, first: {:?}",
        bad.len(),
        &bad[..bad.len().min(8)]
    );
    assert!(ok > 800, "{ok}");
}

#[test]
fn spot_values_and_closed_form() {
    // spot values of the task text (mpmath)
    assert!(near(
        bessel_j_nu(0.5, 1.0).unwrap(),
        0.671_396_707_141_803_1,
        2.2e-15
    ));
    assert!(near(
        bessel_y_nu(0.5, 1.0).unwrap(),
        -0.431_098_868_018_376_1,
        2.2e-15
    ));
    assert!(near(
        bessel_j_nu(1.0 / 3.0, 2.0).unwrap(),
        0.442_939_818_148_576_2,
        2.2e-15
    ));
    // J_1/2(x) = sqrt(2/(pi x)) sin x
    for x in [0.1, 0.7, 1.3, 2.0, 2.7] {
        let c = (2.0 / (core::f64::consts::PI * x)).sqrt();
        assert!(
            near(bessel_j_nu(0.5, x).unwrap(), c * x.sin(), 2.2e-15),
            "x {x}"
        );
        assert!(
            near(bessel_y_nu(0.5, x).unwrap(), -c * x.cos(), 2.2e-15),
            "x {x}"
        );
    }
}

#[test]
fn whole_order_matches_integer_functions() {
    for n in [-5, -2, -1, 0, 1, 2, 3, 10, 50, 200] {
        for x in [0.5, 1.0, 3.0, 20.0, 250.0, 1e4] {
            let nu = f64::from(n);
            let (j, jn) = (bessel_j_nu(nu, x).unwrap(), bessel_jn(n, x).unwrap());
            assert!(
                ulp_diff(j, jn) <= 2.0 || j.to_bits() == jn.to_bits(),
                "J n {n} x {x}"
            );
            match (bessel_y_nu(nu, x), bessel_yn(n, x)) {
                (Ok(y), Ok(yn)) => assert!(
                    ulp_diff(y, yn) <= 2.0 || y.to_bits() == yn.to_bits(),
                    "Y n {n} x {x}"
                ),
                (Err(_), Err(_)) => {}
                (a, b) => panic!("n {n} x {x}: {a:?} vs {b:?}"),
            }
        }
    }
}

#[test]
fn limits_at_zero() {
    assert_eq!(bessel_j_nu(0.0, 0.0).unwrap(), 1.0);
    for nu in [0.5, 1.0, 2.5, 7.0, -3.0] {
        assert_eq!(bessel_j_nu(nu, 0.0).unwrap(), 0.0, "nu {nu}");
    }
    for nu in [0.0, 0.5, 1.0, 2.0, 2.5] {
        assert_eq!(bessel_y_nu(nu, 0.0).unwrap(), f64::NEG_INFINITY, "nu {nu}");
    }
    // Y_{-n} = (-1)^n Y_n
    assert_eq!(bessel_y_nu(-1.0, 0.0).unwrap(), f64::INFINITY);
    assert_eq!(bessel_y_nu(-2.0, 0.0).unwrap(), f64::NEG_INFINITY);
    let (j, y) = bessel_jy_nu(0.0, 0.0).unwrap();
    assert_eq!((j, y), (1.0, f64::NEG_INFINITY));
    // no limit given: negative non-whole order
    for nu in [-0.5, -2.5] {
        assert!(
            matches!(bessel_j_nu(nu, 0.0), Err(Error::NoValue { reason }) if reason.starts_with("not supported"))
        );
        assert!(
            matches!(bessel_y_nu(nu, 0.0), Err(Error::NoValue { reason }) if reason.starts_with("not supported"))
        );
        assert!(bessel_jy_nu(nu, 0.0).is_err());
    }
}

#[test]
fn invalid_input_is_refused() {
    let bad: [(f64, f64); 8] = [
        (201.0, 1.0),
        (-200.5, 1.0),
        (1.5, -1.0),
        (1.5, 1.0e5 + 1.0),
        (f64::NAN, 1.0),
        (1.5, f64::NAN),
        (f64::INFINITY, 1.0),
        (1.5, f64::INFINITY),
    ];
    for (nu, x) in bad {
        assert!(
            matches!(bessel_j_nu(nu, x), Err(Error::InvalidInput { .. })),
            "J {nu} {x}"
        );
        assert!(
            matches!(bessel_y_nu(nu, x), Err(Error::InvalidInput { .. })),
            "Y {nu} {x}"
        );
        assert!(
            matches!(bessel_jy_nu(nu, x), Err(Error::InvalidInput { .. })),
            "JY {nu} {x}"
        );
    }
}

#[test]
fn unsupported_region_is_an_error_not_a_guess() {
    // non-whole nu with large x, and nu within 1e-8 of a whole number (Y only)
    assert!(matches!(
        bessel_j_nu(0.5, 1.0e4),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        bessel_y_nu(2.0 + 1e-8, 1.0),
        Err(Error::NoValue { .. })
    ));
}
