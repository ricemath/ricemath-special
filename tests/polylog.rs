//! Given generated oracle rows (mpmath, 50 digits), `polylog`, `fermi_dirac` and `bose_einstein`
//! agree within a relative `1e-13`, and the property and error rules hold.

use ricemath_special::Error;
use ricemath_special::polylog::{
    bose_einstein, bose_einstein_propagate, bose_einstein_u, fermi_dirac, fermi_dirac_half,
    fermi_dirac_minus_half, fermi_dirac_propagate, fermi_dirac_three_halves, fermi_dirac_u,
    polylog, polylog_propagate, polylog_u,
};
use ricemath_special::uncertain::Measured;

const DATA: &str = include_str!("data/polylog/polylog.tsv");

fn call(function: &str, s: f64, x: f64) -> Result<f64, Error> {
    match function {
        "polylog" => polylog(s, x),
        "fermi_dirac" => fermi_dirac(s, x),
        "bose_einstein" => bose_einstein(s, x),
        "fermi_dirac_minus_half" => fermi_dirac_minus_half(x),
        "fermi_dirac_half" => fermi_dirac_half(x),
        "fermi_dirac_three_halves" => fermi_dirac_three_halves(x),
        _ => panic!("unknown function {function}"),
    }
}

/// Replay every row. Returns the worst relative error and the failing rows.
fn replay() -> (f64, Vec<String>, u32) {
    let mut worst = 0.0_f64;
    let mut skipped = 0_u32;
    let mut bad = Vec::new();
    let mut lines = DATA.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next().unwrap(), "function\ts\tx\terror\to\ttol");
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let [function, s, x, error, o, tol] = f[..] else {
            panic!("bad row {line:?}");
        };
        let (s, x) = (s.parse::<f64>().unwrap(), x.parse::<f64>().unwrap());
        let got = call(function, s, x);
        let ok = match (error, got) {
            ("NoValue", Err(Error::NoValue { .. })) => true,
            ("NS-OK", Err(Error::NoValue { reason })) => {
                skipped += 1;
                reason.contains("not supported")
            }
            (e, Err(Error::InvalidInput { name, .. })) => e == format!("InvalidInput:{name}"),
            ("-" | "NS-OK", Ok(y)) => {
                let o = o.parse::<f64>().unwrap();
                let rel = if o == 0.0 {
                    y.abs()
                } else {
                    (y - o).abs() / o.abs()
                };
                worst = worst.max(rel);
                rel <= tol.parse::<f64>().unwrap()
            }
            _ => false,
        };
        if !ok {
            bad.push(format!("{line} -> {got:?}"));
        }
    }
    (worst, bad, skipped)
}

#[test]
fn oracle_rows() {
    let (worst, bad, skipped) = replay();
    assert!(skipped < 120, "{skipped} rows answered not supported");
    assert!(
        bad.is_empty(),
        "{} failed rows (worst relative error {worst:e}):\n{}",
        bad.len(),
        bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
    assert!(worst < 1e-13, "worst relative error {worst:e}");
}

#[test]
fn row_count() {
    let rows = DATA.lines().filter(|l| !l.starts_with('#')).count();
    assert!(rows > 1500, "{rows} rows");
}

/// The values of the task text, computed with mpmath.
#[test]
fn spot_values() {
    let near = |a: f64, b: f64| assert!((a - b).abs() <= 1e-13 * b.abs(), "{a} vs {b}");
    near(polylog(2.0, 0.5).unwrap(), 0.582_240_526_465_012_5);
    near(polylog(3.0, 0.5).unwrap(), 0.537_213_193_608_040_2);
    near(polylog(1.5, -1.0).unwrap(), -0.765_147_024_625_408);
    near(fermi_dirac_half(0.0).unwrap(), 0.765_147_024_625_408);
    near(fermi_dirac_half(5.0).unwrap(), 8.844_208_895_242_954);
    near(bose_einstein(0.5, -1.0).unwrap(), 0.428_440_734_599_838);
    near(
        fermi_dirac_minus_half(0.0).unwrap(),
        fermi_dirac(-0.5, 0.0).unwrap(),
    );
    near(
        fermi_dirac_three_halves(0.0).unwrap(),
        fermi_dirac(1.5, 0.0).unwrap(),
    );
}

// F_s(x) -> e^x for x -> -infinity, with a difference below e^x.
#[test]
fn fermi_dirac_small_limit() {
    for s in [-0.5, 0.0, 0.5, 2.0] {
        for x in [-20.0_f64, -40.0, -100.0] {
            let y = fermi_dirac(s, x).unwrap();
            assert!((y - x.exp()).abs() < x.exp(), "s {s} x {x}");
            assert!((y / x.exp() - 1.0).abs() < 2.0 * x.exp() + 1e-15);
        }
    }
}

// dF_s/dx = F_{s-1}(x) against a central difference, s > 0.
#[test]
fn fermi_dirac_derivative() {
    let h = 1e-4;
    for s in [0.5, 1.0, 1.5, 3.0] {
        for x in [-2.0_f64, -0.3, 0.0, 1.0, 4.0, 12.0] {
            let d = (fermi_dirac(s, x + h).unwrap() - fermi_dirac(s, x - h).unwrap()) / (2.0 * h);
            let g = fermi_dirac(s - 1.0, x).unwrap();
            assert!((d - g).abs() <= 1e-6 * g.abs(), "s {s} x {x}: {d} vs {g}");
        }
    }
}

// dG_s/dx = G_{s-1}(x) and x dLi_s/dx = Li_{s-1}(x).
#[test]
fn bose_and_polylog_derivative() {
    let h = 1e-5;
    for s in [0.5, 1.5, 2.5] {
        for x in [-3.0_f64, -1.0, -0.4] {
            let d =
                (bose_einstein(s, x + h).unwrap() - bose_einstein(s, x - h).unwrap()) / (2.0 * h);
            let g = bose_einstein(s - 1.0, x).unwrap();
            assert!((d - g).abs() <= 1e-6 * g.abs(), "G s {s} x {x}");
        }
    }
    for s in [-0.5, 0.5, 2.5, 3.0] {
        for x in [-0.8_f64, -0.2, 0.3, 0.7] {
            let d = x * (polylog(s, x + h).unwrap() - polylog(s, x - h).unwrap()) / (2.0 * h);
            let g = polylog(s - 1.0, x).unwrap();
            assert!(
                (d - g).abs() <= 1e-6 * g.abs().max(1e-3),
                "Li s {s} x {x}: {d} vs {g}"
            );
        }
    }
}

// Connections: Li_{s+1}(-e^x) = -F_s(x), Li_s(1) = zeta(s), the duplication formula.
#[test]
fn identities() {
    for (s, x) in [(0.5, 1.0_f64), (2.0, -0.2), (1.5, 6.0)] {
        let a = polylog(s + 1.0, -x.exp()).unwrap();
        let b = -fermi_dirac(s, x).unwrap();
        assert!((a - b).abs() <= 1e-12 * b.abs());
    }
    let z = ricemath_special::polygamma::zeta(3.5_f64).unwrap();
    assert!((polylog(3.5, 1.0).unwrap() - z).abs() <= 1e-15 * z);
    for s in [0.5, 1.5, 3.0, 6.5] {
        for x in [0.3_f64, 0.7, 0.95] {
            let lhs = polylog(s, x).unwrap() + polylog(s, -x).unwrap();
            let rhs = 2.0_f64.powf(1.0 - s) * polylog(s, x * x).unwrap();
            assert!(
                (lhs - rhs).abs() <= 1e-12 * (rhs.abs() + 1.0),
                "s {s} x {x}"
            );
        }
    }
    assert_eq!(
        polylog(2.0, 0.5).unwrap(),
        ricemath_special::polygamma::dilog(0.5).unwrap()
    );
    assert!((polylog(0.0_f64, 0.5).unwrap() - 1.0).abs() < 1e-15);
    assert!((polylog(1.0_f64, 0.5).unwrap() - 2.0_f64.ln()).abs() < 1e-15);
}

/// One invalid input for each argument that has a limit.
#[test]
fn input_edges() {
    let invalid = |r: Result<f64, Error>, want: &str| match r {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, want),
        other => panic!("expected InvalidInput {want}, got {other:?}"),
    };
    invalid(polylog(2.5, 1.01), "x");
    invalid(polylog(1.0, 1.0), "s");
    invalid(polylog(f64::NAN, 0.5), "s");
    invalid(polylog(2.5, f64::INFINITY), "x");
    invalid(fermi_dirac(-1.0, 0.0), "s");
    invalid(fermi_dirac(0.5, f64::NAN), "x");
    invalid(bose_einstein(0.5, 0.1), "x");
    invalid(bose_einstein(-1.0, -1.0), "s");
    invalid(bose_einstein(0.0, 0.0), "s");
    assert!(matches!(polylog(-0.5, -2.0), Err(Error::NoValue { .. })));
}

#[test]
fn single_precision() {
    let near = |a: f32, b: f64| assert!((f64::from(a) - b).abs() <= 2e-5 * b.abs(), "{a} vs {b}");
    near(polylog(3.0_f32, 0.5).unwrap(), 0.537_213_193_608_040_2);
    near(fermi_dirac_half(5.0_f32).unwrap(), 8.844_208_895_242_954);
    near(bose_einstein(0.5_f32, -1.0).unwrap(), 0.428_440_734_599_838);
}

#[test]
fn uncertainty() {
    let exact = |v: f64| Measured::new(v, 0.0).unwrap();
    let err = |v: f64, e: f64| Measured::new(v, e).unwrap();
    let r = polylog_u(exact(3.0), err(0.5, 0.01)).unwrap();
    assert_eq!(r.value.to_bits(), polylog(3.0_f64, 0.5).unwrap().to_bits());
    let slope = polylog(2.0, 0.5).unwrap() / 0.5;
    assert!((r.std_dev - 0.01 * slope).abs() <= 1e-12);
    let r = fermi_dirac_u(exact(0.5), err(1.0, 0.1)).unwrap();
    assert!((r.std_dev - 0.1 * fermi_dirac(-0.5, 1.0).unwrap()).abs() <= 1e-12);
    let r = bose_einstein_u(exact(1.5), err(-1.0, 0.1)).unwrap();
    assert!((r.std_dev - 0.1 * bose_einstein(0.5, -1.0).unwrap()).abs() <= 1e-12);
    assert!(fermi_dirac_u(exact(-0.5), err(1.0, 0.1)).is_err());
    assert!(polylog_u(err(3.0, 0.1), err(0.5, 0.01)).is_err());
    let p = polylog_propagate([3.0_f64, 0.5], [0.0, 0.01], None).unwrap();
    assert!(p.gradient[1].is_finite());
    assert!(fermi_dirac_propagate([0.5_f64, 1.0], [0.0, 0.1], None).is_ok());
    assert!(bose_einstein_propagate([1.5_f64, -1.0], [0.0, 0.1], None).is_ok());
}
