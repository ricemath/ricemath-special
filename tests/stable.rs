//! Oracle replay, properties and input edges of the stable helper functions (`src/stable.rs`).

use ricemath_special::stable::{
    cosm1, entr, expit, exprel, hypot3, log_expit, log1mexp, log1pexp, log1pmx, logaddexp, logit,
    logsubexp, logsumexp, logsumexp_weighted, powm1, rel_entr, sinc, sinc_pi, sqrt1pm1, xlog1py,
    xlogy,
};
use ricemath_special::{Error, Float};

/// Per-function relative tolerance in units of the machine epsilon (2 ulp of the stated rule).
fn tol_eps(_function: &str) -> f64 {
    2.0
}

fn parse(s: &str) -> f64 {
    s.parse::<f64>().unwrap()
}

fn call<T: Float>(function: &str, a: &[T]) -> Result<T, Error> {
    Ok(match function {
        "log1pexp" => log1pexp(a[0]),
        "log1mexp" => log1mexp(a[0])?,
        "logaddexp" => logaddexp(a[0], a[1]),
        "logsubexp" => logsubexp(a[0], a[1])?,
        "logsumexp" => logsumexp(a),
        "logit" => logit(a[0])?,
        "expit" => expit(a[0]),
        "log_expit" => log_expit(a[0]),
        "xlogy" => xlogy(a[0], a[1]),
        "xlog1py" => xlog1py(a[0], a[1]),
        "entr" => entr(a[0]),
        "rel_entr" => rel_entr(a[0], a[1]),
        "sinc" => sinc(a[0]),
        "sinc_pi" => sinc_pi(a[0]),
        "cosm1" => cosm1(a[0]),
        "exprel" => exprel(a[0]),
        "powm1" => powm1(a[0], a[1])?,
        "sqrt1pm1" => sqrt1pm1(a[0])?,
        "log1pmx" => log1pmx(a[0])?,
        "hypot3" => hypot3(a[0], a[1], a[2]),
        _ => panic!("unknown function {function}"),
    })
}

fn replay<T: Float>(data: &str) -> usize {
    let mut counts = 0;
    let mut worst = 0.0_f64;
    let mut failed = 0;
    let mut per: std::collections::BTreeMap<String, f64> = std::collections::BTreeMap::new();
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let args: Vec<T> = f[1].split(',').map(|s| T::from_f64(parse(s))).collect();
        let got = call::<T>(f[0], &args);
        counts += 1;
        if f[2] == "ERR" {
            assert!(
                matches!(got, Err(Error::InvalidInput { .. })),
                "want error: {line}"
            );
            continue;
        }
        let want = parse(f[2]);
        let y = got
            .unwrap_or_else(|e| panic!("error {e} at {line}"))
            .to_f64();
        if want.is_nan() {
            assert!(y.is_nan(), "want NaN: {line} got {y}");
        } else if !want.is_finite() || y.is_infinite() {
            assert_eq!(y, want, "{line}");
        } else {
            let eps = T::EPSILON.to_f64();
            let floor = T::MIN_POSITIVE.to_f64() * eps;
            let err = (y - want).abs();
            // The sums m + ln(...) carry the rounding of their largest term: absolute floor.
            let scale = match f[0] {
                "logsumexp" | "logaddexp" | "logsubexp" => args
                    .iter()
                    .map(|v| v.to_f64().abs())
                    .fold(0.0_f64, f64::max),
                _ => 0.0,
            };
            let bound = tol_eps(f[0]) * eps * want.abs() + floor + eps * scale;
            if want != 0.0 {
                let r = err / (eps * want.abs());
                worst = worst.max(r);
                let e = per.entry(f[0].to_string()).or_insert(0.0);
                *e = e.max(r);
            }
            if err > bound {
                failed += 1;
                if failed < 40 {
                    println!(
                        "{line}: got {y:e}, error {:.2} eps",
                        err / (eps * want.abs())
                    );
                }
            }
        }
    }
    println!("worst error {worst:.3} eps; per function (before the absolute floor): {per:?}");
    assert_eq!(failed, 0, "rows out of tolerance");
    counts
}

#[test]
fn oracle_rows_f64() {
    assert!(replay::<f64>(include_str!("data/stable.dat")) >= 3000);
}

#[test]
fn oracle_rows_f32() {
    assert!(replay::<f32>(include_str!("data/stable_f32.dat")) >= 2000);
}

#[test]
fn at_least_200_rows_per_function_f64() {
    let data = include_str!("data/stable.dat");
    for f in [
        "log1pexp",
        "log1mexp",
        "logaddexp",
        "logsubexp",
        "logsumexp",
        "logit",
        "expit",
        "log_expit",
        "xlogy",
        "xlog1py",
        "entr",
        "rel_entr",
        "sinc",
        "sinc_pi",
        "cosm1",
        "exprel",
        "powm1",
        "sqrt1pm1",
        "log1pmx",
        "hypot3",
    ] {
        let n = data
            .lines()
            .filter(|l| l.split('\t').next() == Some(f))
            .count();
        assert!(n >= 200, "{f}: {n} rows");
    }
}

fn ulp_gap(a: f64, b: f64) -> f64 {
    (a - b).abs() / (f64::EPSILON * a.abs().max(b.abs()).max(f64::MIN_POSITIVE))
}

#[test]
fn properties() {
    for a in [-700.0_f64, -3.5, 0.0, 1e-9, 2.0, 700.0] {
        let want = a + core::f64::consts::LN_2;
        assert!((logaddexp(a, a) - want).abs() <= 2.0 * f64::EPSILON * want.abs().max(1.0));
    }
    for i in -299..300 {
        let x = f64::from(i) / 10.0;
        // expit(-x) = 1 - expit(x) within 1 ulp of 1 (the right side is rounded at 1).
        assert!(
            (expit(-x) - (1.0 - expit(x))).abs() <= f64::EPSILON,
            "x = {x}"
        );
        let back = logit(expit(x)).unwrap();
        // The condition of logit at p is 1 / (1 - p): expit rounds near 1 for x > 0, so the bound
        // there is 4 eps / (1 - p); for x <= 0 it is 4 ulp of max(|x|, 1).
        let slack = if x > 0.0 { 1.0 / (1.0 - expit(x)) } else { 1.0 };
        assert!(
            (back - x).abs() <= 4.0 * f64::EPSILON * x.abs().max(1.0) * slack,
            "x = {x}: {back}"
        );
    }
    assert_eq!(ulp_gap(1.0, 1.0), 0.0);
}

#[test]
fn spot_values() {
    let near = |a: f64, b: f64| assert!(((a - b) / b).abs() < 4.5e-16, "{a} vs {b}");
    near(log1pexp(-40.0), 4.248_354_255_291_589e-18);
    near(log1mexp(-1e-10).unwrap(), -23.025_850_929_990_457);
    near(exprel(1e-10), 1.000_000_000_05);
    near(cosm1(1e-5), -4.999_999_999_958_333e-11);
    near(log1pmx(1e-4).unwrap(), -4.999_666_691_664_667e-9);
}

#[test]
fn special_values() {
    assert_eq!(log1mexp(0.0_f64).unwrap(), f64::NEG_INFINITY);
    assert_eq!(logsumexp::<f64>(&[]), f64::NEG_INFINITY);
    assert_eq!(logsumexp(&[1.0, f64::INFINITY]), f64::INFINITY);
    assert!(logsumexp(&[1.0, f64::NAN]).is_nan());
    assert_eq!(logit(0.0_f64).unwrap(), f64::NEG_INFINITY);
    assert_eq!(logit(1.0_f64).unwrap(), f64::INFINITY);
    assert_eq!(xlogy(0.0_f64, 0.0), 0.0);
    assert_eq!(xlog1py(0.0_f64, -1.0), 0.0);
    assert_eq!(entr(-1.0_f64), f64::NEG_INFINITY);
    assert_eq!(rel_entr(0.0_f64, 0.0), 0.0);
    assert_eq!(rel_entr(1.0_f64, 0.0), f64::INFINITY);
    assert_eq!(sinc(0.0_f64), 1.0);
    for n in [-5.0_f64, -1.0, 1.0, 2.0, 7.0, 1e17] {
        assert_eq!(sinc_pi(n), 0.0, "n = {n}");
    }
    assert_eq!(exprel(0.0_f64), 1.0);
    assert_eq!(hypot3(0.0_f64, 0.0, 0.0), 0.0);
    assert_eq!(logsubexp(1.0_f64, 1.0).unwrap(), f64::NEG_INFINITY);
}

#[test]
fn weighted_sum() {
    let (l, s) = logsumexp_weighted(&[0.0_f64, 0.0], &[1.0, -3.0]).unwrap();
    assert!((l - 2.0_f64.ln()).abs() < 1e-15 && s.to_bits() == (-1.0_f64).to_bits());
    let (l, s) = logsumexp_weighted(&[1000.0_f64, 1000.0], &[1.0, 1.0]).unwrap();
    assert!((l - (1000.0 + 2.0_f64.ln())).abs() < 1e-12 && s.to_bits() == 1.0_f64.to_bits());
    assert_eq!(
        logsumexp_weighted(&[2.0_f64, 2.0], &[1.0, -1.0]).unwrap(),
        (f64::NEG_INFINITY, 0.0)
    );
    assert_eq!(
        logsumexp_weighted::<f64>(&[], &[]).unwrap(),
        (f64::NEG_INFINITY, 0.0)
    );
    assert!(logsumexp_weighted(&[1.0_f64], &[1.0, 2.0]).is_err());
    assert!(logsumexp_weighted(&[f64::NAN], &[1.0]).is_err());
}

#[test]
fn invalid_inputs() {
    let name = |e: Error| match e {
        Error::InvalidInput { name, .. } => name,
        _ => "other",
    };
    assert_eq!(name(log1mexp(0.5_f64).unwrap_err()), "x");
    assert_eq!(name(log1mexp(f64::NAN).unwrap_err()), "x");
    assert_eq!(name(logsubexp(0.0_f64, 1.0).unwrap_err()), "b");
    assert_eq!(name(logsubexp(f64::NAN, 1.0).unwrap_err()), "a");
    assert_eq!(name(logit(-0.1_f64).unwrap_err()), "p");
    assert_eq!(name(logit(1.1_f64).unwrap_err()), "p");
    assert_eq!(name(logit(f32::NAN).unwrap_err()), "p");
    assert_eq!(name(powm1(-2.0_f64, 0.5).unwrap_err()), "x");
    assert_eq!(name(sqrt1pm1(-1.5_f64).unwrap_err()), "x");
    assert_eq!(name(log1pmx(-1.0_f64).unwrap_err()), "x");
    assert_eq!(name(log1pmx(-2.0_f32).unwrap_err()), "x");
}

#[test]
fn f32_forms_and_no_overflow() {
    assert_eq!(log1pexp(1000.0_f32), 1000.0);
    assert_eq!(expit(-1000.0_f32), 0.0);
    assert!(hypot3(1e30_f32, 1e30, 1e30).is_finite());
    assert!(hypot3(1e-30_f32, 1e-30, 1e-30) > 0.0);
    assert!(hypot3(1e300_f64, 1e300, 1e300).is_finite());
    assert!(hypot3(1e-300_f64, 1e-300, 1e-300) > 0.0);
    assert!((logaddexp(80.0_f32, 80.0) - (80.0 + core::f32::consts::LN_2)).abs() < 1e-5);
}

#[test]
fn uncertain_forms() {
    use ricemath_special::stable::{expit_u, exprel_u, log1pexp_u, logit_u, sinc_u, xlogy_u};
    use ricemath_special::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    assert!((log1pexp_u(m(0.0, 0.1)).unwrap().std_dev - 0.05).abs() < 1e-15);
    assert!((logit_u(m(0.5, 0.01)).unwrap().std_dev - 0.04).abs() < 1e-14);
    assert!((expit_u(m(0.0, 0.4)).unwrap().std_dev - 0.1).abs() < 1e-15);
    assert_eq!(sinc_u(m(0.0, 0.1)).unwrap().std_dev, 0.0);
    assert!((exprel_u(m(0.0, 0.2)).unwrap().std_dev - 0.1).abs() < 1e-15);
    assert!((xlogy_u(m(2.0, 0.0), m(1.0, 0.1)).unwrap().std_dev - 0.2).abs() < 1e-15);
    assert!(logit_u(m(1.5, 0.1)).is_err());
}
