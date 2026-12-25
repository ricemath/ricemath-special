//! Gauss hypergeometric function, stage 1 (direct series): oracle replay (mpmath), the polynomial
//! case, special cases, spot values and errors. Scenarios: `tests/features/hyp2f1_core.feature`.
use ricemath_special::Error;
use ricemath_special::hyp2f1::{hyp2f1, hyp2f1_regularized};

const DATA: &str = include_str!("data/hyp2f1/hyp2f1_core.tsv");
const TOL: f64 = 1e-13;

struct Row {
    name: &'static str,
    args: [f64; 4],
    value: f64,
    poly: bool,
}

fn rows() -> Vec<Row> {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 7, "{line}");
            let n = |i: usize| f[i].parse::<f64>().unwrap();
            Row {
                name: if f[0] == "hyp2f1" {
                    "hyp2f1"
                } else {
                    "hyp2f1_regularized"
                },
                args: [n(1), n(2), n(3), n(4)],
                value: n(5),
                poly: f[6] == "poly",
            }
        })
        .collect()
}

fn call(name: &str, a: [f64; 4]) -> Result<f64, Error> {
    if name == "hyp2f1" {
        hyp2f1(a[0], a[1], a[2], a[3])
    } else {
        hyp2f1_regularized(a[0], a[1], a[2], a[3])
    }
}

fn rel(got: f64, want: f64) -> f64 {
    (got - want).abs() / want.abs()
}

/// Replays the rows; returns (agree, refused, worst relative error).
fn replay(only_poly: Option<bool>) -> (usize, usize, f64, Vec<String>) {
    let (mut agree, mut refused, mut worst, mut bad) = (0, 0, 0.0_f64, Vec::new());
    for r in rows() {
        if only_poly.is_some_and(|p| p != r.poly) {
            continue;
        }
        match call(r.name, r.args) {
            Ok(v) => {
                let e = rel(v, r.value);
                worst = worst.max(e);
                if e > TOL {
                    bad.push(format!(
                        "{} {:?}: {v:e} vs {:e} (rel {e:e})",
                        r.name, r.args, r.value
                    ));
                }
                agree += 1;
            }
            Err(Error::NoValue {
                reason: "not supported",
            }) => refused += 1,
            Err(e) => bad.push(format!("{} {:?}: {e:?}", r.name, r.args)),
        }
    }
    (agree, refused, worst, bad)
}

#[test]
fn reference_data_covers_the_region() {
    let rows = rows();
    let region: Vec<&Row> = rows
        .iter()
        .filter(|r| !r.poly && r.name == "hyp2f1")
        .collect();
    assert!(region.len() >= 3000, "{} points", region.len());
    let reg = |f: &dyn Fn(&[f64; 4]) -> f64, lo: f64, hi: f64| {
        region.iter().any(|r| f(&r.args) < lo) && region.iter().any(|r| f(&r.args) > hi)
    };
    for r in &region {
        let [a, b, c, x] = r.args;
        assert!(a.abs() <= 30.0 && b.abs() <= 30.0, "{:?}", r.args);
        assert!((1e-3..=60.0).contains(&c.abs()), "{:?}", r.args);
        assert!((-1.0..=0.9).contains(&x), "{:?}", r.args);
    }
    assert!(reg(&|v| v[0], -25.0, 25.0) && reg(&|v| v[3], -0.95, 0.85));
    assert!(reg(&|v| v[2], -50.0, 50.0));
    assert!(DATA.contains("precision 60 digits"));
}

#[test]
fn series_results_agree_or_are_refused() {
    let (agree, refused, worst, bad) = replay(Some(false));
    println!(
        "region rows: {agree} within tolerance, {refused} not supported, worst relative error {worst:e}"
    );
    assert!(
        bad.is_empty(),
        "{} bad, first: {:?}",
        bad.len(),
        &bad[..bad.len().min(5)]
    );
    assert!(agree >= 3000, "only {agree} rows agree ({refused} refused)");
}

#[test]
fn polynomial_case_for_every_x() {
    let (agree, refused, worst, bad) = replay(Some(true));
    println!(
        "poly rows: {agree} within tolerance, {refused} not supported, worst relative error {worst:e}"
    );
    assert!(bad.is_empty(), "{:?}", &bad[..bad.len().min(5)]);
    assert!(agree > refused, "{agree} agree, {refused} refused");
    // Outside -1 <= x <= 0.9 the finite sum still works.
    let v = hyp2f1(-2.0, 3.0, 4.0, 10.0).unwrap();
    // 1 + (-2)(3)/4 * 10 + (-2)(-1)(3)(4)/(4*5*2) * 100 = 1 - 15 + 60
    assert!(rel(v, 46.0) < TOL, "{v}");
    let w = hyp2f1(3.0, -1.0, 2.0, -7.0).unwrap();
    assert!(rel(w, 1.0 + 3.0 * 7.0 / 2.0) < TOL, "{w}"); // 1 + (3)(-1)/2 * (-7)
}

#[test]
fn special_cases_and_spot_values() {
    let x = 0.37_f64;
    assert_eq!(hyp2f1(1.3, 2.1, 0.7, 0.0).unwrap(), 1.0);
    assert!(rel(hyp2f1(1.3, 2.1, 2.1, x).unwrap(), (1.0 - x).powf(-1.3)) < TOL);
    assert!(rel(hyp2f1(1.0, 1.0, 2.0, x).unwrap(), -(1.0 - x).ln() / x) < TOL);
    let t = 0.6_f64;
    assert!(rel(hyp2f1(0.5, 0.5, 1.5, t * t).unwrap(), t.asin() / t) < TOL);
    assert!(rel(hyp2f1(1.0, 1.0, 2.0, 0.5).unwrap(), 1.386_294_361_119_890_6) < TOL);
    assert!(
        rel(
            hyp2f1(0.5, 0.5, 1.5, 0.25).unwrap(),
            1.047_197_551_196_597_7
        ) < TOL
    );
    // Gamma(2) = 1 and Gamma(3/2) = sqrt(pi)/2
    assert!(
        rel(
            hyp2f1_regularized(1.0, 1.0, 2.0, 0.5).unwrap(),
            1.386_294_361_119_890_6
        ) < TOL
    );
    let g = core::f64::consts::PI.sqrt() / 2.0;
    assert!(
        rel(
            hyp2f1_regularized(0.5, 0.5, 1.5, 0.25).unwrap(),
            1.047_197_551_196_597_7 / g
        ) < TOL
    );
}

#[test]
fn invalid_arguments_give_an_error() {
    for f in [hyp2f1::<f64>, hyp2f1_regularized::<f64>] {
        let bad = [
            (f(f64::NAN, 1.0, 2.0, 0.5), "a"),
            (f(1.0, f64::INFINITY, 2.0, 0.5), "b"),
            (f(1.0, 1.0, f64::NAN, 0.5), "c"),
            (f(1.0, 1.0, -2.0 + 1e-10, 0.5), "c"),
            (f(1.0, 1.0, 0.0, 0.5), "c"),
            (f(1.0, 1.0, 2.0, f64::NEG_INFINITY), "x"),
        ];
        for (got, name) in bad {
            match got {
                Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, name),
                other => panic!("expected invalid {name}, got {other:?}"),
            }
        }
        // A valid argument set outside the series region is "not supported", not a number.
        assert_eq!(
            f(1.0, 1.0, 2.0, 1.5),
            Err(Error::NoValue {
                reason: "not supported"
            })
        );
        assert_eq!(
            f(1.0, 1.0, 2.0, -1.5),
            Err(Error::NoValue {
                reason: "not supported"
            })
        );
    }
}
