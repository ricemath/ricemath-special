//! Given generated oracle rows (mpmath, scipy), when each distribution function runs, then it meets
//! the tolerance of its row; plus round trips, identities and one invalid input per limited argument.
use ricemath_special::distributions::*;
use ricemath_special::incomplete_beta::student_t_cdf;
use ricemath_special::{Error, Float};

const DATA: &str = include_str!("data/distributions/distributions.tsv");

fn call<T: Float>(f: &str, a: T, b: T, c: T) -> Result<T, Error> {
    match f {
        "chi2_cdf" => chi2_cdf(a, b),
        "chi2_sf" => chi2_sf(a, b),
        "chi_square_quantile" => chi_square_quantile(a, b),
        "chi_square_quantile_upper" => chi_square_quantile_upper(a, b),
        "gamma_dist_cdf" => gamma_dist_cdf(a, b, c),
        "gamma_dist_sf" => gamma_dist_sf(a, b, c),
        "gamma_dist_quantile" => gamma_dist_quantile(a, b, c),
        "poisson_cdf" => poisson_cdf(a, b),
        "poisson_sf" => poisson_sf(a, b),
        "student_t_sf" => student_t_sf(a, b),
        "student_t_ppf" => student_t_ppf(a, b),
        "student_t_two_sided_quantile" => student_t_two_sided_quantile(a, b),
        "f_quantile" => f_quantile(a, b, c),
        "f_quantile_upper" => f_quantile_upper(a, b, c),
        "binomial_sf" => binomial_sf(a, b, c),
        "neg_binomial_cdf" => neg_binomial_cdf(a, b, c),
        _ => panic!("unknown function {f}"),
    }
}

fn num(s: &str) -> f64 {
    if s == "-" { 0.5 } else { s.parse().unwrap() }
}

#[test]
fn rows_meet_their_tolerance_and_errors_name_the_argument() {
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    let mut worst = 0.0_f64;
    let mut fails: Vec<String> = Vec::new();
    for line in DATA
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "{line}");
        let (name, a, b, c) = (f[0], num(f[1]), num(f[2]), num(f[3]));
        let got = call::<f64>(name, a, b, c);
        if f[7] != "-" {
            let want = f[7].strip_prefix("InvalidInput_").unwrap();
            assert!(
                matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == want),
                "{line}: {got:?}"
            );
            continue;
        }
        let want: f64 = f[4].parse().unwrap();
        let tol: f64 = f[6].parse().unwrap();
        let y = match got {
            Ok(y) => y,
            Err(e) => {
                fails.push(format!("{name} {a:e} {b:e} {c:e}: error {e}"));
                continue;
            }
        };
        let err = if want == 0.0 {
            y.abs()
        } else {
            ((y - want) / want).abs()
        };
        worst = worst.max(err / tol);
        if err > tol {
            fails.push(format!(
                "{name} {a:e} {b:e} {c:e}: got {y:e} want {want:e} err {err:e} tol {tol:e}"
            ));
        }
        if f[5] != "-" && !(name == "neg_binomial_cdf" && b.fract() != 0.0) {
            let x: f64 = f[5].parse().unwrap();
            let xe = if want == 0.0 {
                (x - want).abs()
            } else {
                ((x - want) / want).abs()
            };
            assert!(
                xe <= 1e-4 || (x - want).abs() <= 1e-12,
                "route X {line}: {x:e}"
            );
        }
        *counts.entry(name.to_string()).or_default() += 1;
    }
    assert_eq!(counts.len(), 16, "{counts:?}");
    for (name, n) in &counts {
        assert!(
            *n >= 60 || name == "student_t_two_sided_quantile",
            "{name}: {n} rows"
        );
    }
    assert!(worst.is_finite());
    assert!(
        fails.is_empty(),
        "{} rows over tolerance:\n{}",
        fails.len(),
        fails.join("\n")
    );
}

#[test]
fn quantile_round_trips() {
    for k in [0.5_f64, 3.0, 50.0, 1e4] {
        for x in [0.3 * k, k, 2.0 * k] {
            let p = chi2_cdf(x, k).unwrap();
            if (1e-10..1.0 - 1e-10).contains(&p) {
                let back = chi_square_quantile(p, k).unwrap();
                assert!(((back - x) / x).abs() < 1e-12, "{k} {x}: {back}");
            }
            let q = chi2_sf(x, k).unwrap();
            if (1e-10..1.0 - 1e-10).contains(&q) {
                let back = chi_square_quantile_upper(q, k).unwrap();
                assert!(((back - x) / x).abs() < 1e-11, "{k} {x}: {back}");
            }
        }
    }
    for df in [0.5_f64, 1.0, 2.0, 4.0, 30.0, 1e5] {
        for t in [-6.0_f64, -1.0, 0.7, 3.0, 9.0] {
            let p = student_t_cdf(df, t).unwrap();
            // p near 1 holds t only to 1e-16 / (1 - p): the window keeps the round trip well posed.
            if (1e-8..1.0 - 1e-6).contains(&p) {
                let back = student_t_ppf(p, df).unwrap();
                assert!(((back - t) / t).abs() < 1e-11, "{df} {t}: {back}");
            }
        }
    }
    for (d1, d2) in [(2.0_f64, 12.0), (9.0, 90.0), (0.7, 3.0)] {
        for x in [0.2_f64, 1.0, 4.0] {
            let p = ricemath_special::incomplete_beta::f_cdf(d1, d2, x).unwrap();
            let q = ricemath_special::incomplete_beta::f_sf(d1, d2, x).unwrap();
            assert!(((f_quantile(p, d1, d2).unwrap() - x) / x).abs() < 1e-12);
            assert!(((f_quantile_upper(q, d1, d2).unwrap() - x) / x).abs() < 1e-12);
        }
    }
    for (p, shape, scale) in [(0.3_f64, 2.0, 3.0), (0.9, 0.4, 10.0)] {
        let x = gamma_dist_quantile(p, shape, scale).unwrap();
        assert!((gamma_dist_cdf(x, shape, scale).unwrap() - p).abs() < 1e-14);
    }
}

#[test]
fn identities_between_functions() {
    // cdf + sf = 1, closed forms of df = 1, 2 and of the chi-square with k = 2.
    for x in [0.1_f64, 1.0, 7.0] {
        assert!((chi2_cdf(x, 2.0).unwrap() - (1.0 - (-x / 2.0).exp())).abs() < 1e-15);
        assert!((chi2_cdf(x, 4.0).unwrap() + chi2_sf(x, 4.0).unwrap() - 1.0).abs() < 1e-15);
        assert!((poisson_cdf(3.0, x).unwrap() + poisson_sf(3.0, x).unwrap() - 1.0).abs() < 1e-15);
        assert!(
            (student_t_sf(x, 5.0).unwrap() + student_t_cdf(5.0, x).unwrap() - 1.0).abs() < 1e-15
        );
    }
    let t = student_t_ppf(0.975_f64, 1.0).unwrap();
    assert!((t - (0.475 * core::f64::consts::PI).tan()).abs() < 1e-12);
    assert_eq!(student_t_ppf(0.5_f64, 7.0).unwrap(), 0.0);
    let (lo, hi) = (
        student_t_ppf(0.2_f64, 7.0).unwrap(),
        student_t_ppf(0.8_f64, 7.0).unwrap(),
    );
    assert!(((lo + hi) / hi).abs() < 1e-15, "{lo} {hi}");
    let c = student_t_two_sided_quantile(0.95_f64, 9.0).unwrap();
    assert_eq!(c, student_t_ppf(0.975_f64, 9.0).unwrap());
    assert_eq!(poisson_cdf(0.0_f64, 0.0).unwrap(), 1.0);
    assert_eq!(binomial_sf(10.0_f64, 10.0, 0.5).unwrap(), 0.0);
    assert_eq!(binomial_sf(-1.0_f64, 10.0, 0.5).unwrap(), 1.0);
    assert_eq!(chi_square_quantile(0.0_f64, 3.0).unwrap(), 0.0);
}

#[test]
fn f32_agrees_with_f64() {
    let a = chi2_sf(9.0_f32, 4.0).unwrap();
    let b = chi2_sf(9.0_f64, 4.0).unwrap();
    assert!(((f64::from(a) - b) / b).abs() < 1e-5);
    let a = student_t_ppf(0.975_f32, 10.0).unwrap();
    let b = student_t_ppf(0.975_f64, 10.0).unwrap();
    assert!(((f64::from(a) - b) / b).abs() < 1e-5);
}
