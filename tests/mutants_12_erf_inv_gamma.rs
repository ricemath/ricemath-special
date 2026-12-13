//! Boundary regressions for mutations of `erf`, `erf_inv`, `erfcx`, `gamma`, `gamma_inv` and
//! `beta_inc_inv`. Reference values come from exact mathematics or from `tests/fixtures/values.tsv`.

use ricemath_special::erf_inv::normal_quantile;
use ricemath_special::{
    Error, beta_inc_inv, dawson, erf, erf_inv, erfc, erfc_inv, erfcx, gamma, gamma_p_inv,
    gamma_q_inv, gamma_sign, ln_gamma,
};

type Row = (String, [f64; 3], f64);

fn rows() -> Vec<Row> {
    let text = include_str!("fixtures/values.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let cols: Vec<_> = lines.next().unwrap().split('\t').collect();
    let c = |n| cols.iter().position(|x| *x == n).unwrap();
    let mut out = vec![];
    for l in lines {
        let r: Vec<_> = l.split('\t').collect();
        if r[c("error")] != "-" {
            continue;
        }
        let p = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
        let args = [p(r[c("a1")]), p(r[c("a2")]), p(r[c("a3")])];
        out.push((r[c("function")].to_string(), args, p(r[c("o")])));
    }
    out
}

type Func = fn(&[f64; 3]) -> Result<f64, Error>;

/// Sum of the ulp distances between `f` and the oracle over the rows of `name`, and the row count.
fn total_ulps(name: &str, f: Func) -> (u64, usize) {
    let mut total = 0;
    let mut n = 0;
    for (fname, a, o) in rows() {
        if fname == name {
            total += f(&a).unwrap().to_bits().abs_diff(o.to_bits());
            n += 1;
        }
    }
    (total, n)
}

// Given the oracle rows, when each function runs, then the total ulp distance is exactly the
// distance of the real code: a changed stop rule or a changed solver step moves some bits.
#[test]
fn oracle_rows_total_ulps_are_pinned() {
    let cases: [(&str, u64, Func); 11] = [
        ("erf", 8, |a| erf(a[0])),
        ("erfc", 52, |a| erfc(a[0])),
        ("erfcx", 66, |a| erfcx(a[0])),
        ("dawson", 64, |a| dawson(a[0])),
        ("erf_inv", 20, |a| erf_inv(a[0])),
        ("erfc_inv", 14, |a| erfc_inv(a[0])),
        ("gamma", 61, |a| gamma(a[0])),
        ("ln_gamma", 9_223_372_036_854_775_866, |a| ln_gamma(a[0])),
        ("gamma_p_inv", 2479, |a| gamma_p_inv(a[0], a[1])),
        ("gamma_q_inv", 1482, |a| gamma_q_inv(a[0], a[1])),
        ("beta_inc_inv", 8_177_179, |a| {
            beta_inc_inv(a[0], a[1], a[2])
        }),
    ];
    let mut bad: Vec<String> = vec![];
    for (name, bound, f) in cases {
        let (w, n) = total_ulps(name, f);
        assert!(n > 0, "{name}: no rows");
        eprintln!("MEAS {name} {w} {n}");
        if w != bound {
            bad.push(format!("{name} {w} != {bound}"));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

// Given the poles and the sign changes of Gamma, when `gamma_sign` runs, then it gives the exact
// sign of Gamma(x).
#[test]
fn gamma_sign_matches_exact_signs() {
    for (x, s) in [
        (0.5, 1.0),
        (1.0, 1.0),
        (-0.5, -1.0),
        (-1.5, 1.0),
        (-2.5, -1.0),
        (-3.5, 1.0),
    ] {
        assert_eq!(gamma_sign(x).unwrap(), s, "x={x}");
    }
    assert!(gamma_sign(0.0_f64).is_err());
    assert!(gamma_sign(-2.0_f64).is_err());
}

// Given the endpoints of the domain, when the inverse functions run, then each gives NoValue.
#[test]
fn inverse_endpoints_are_no_value() {
    for r in [
        erf_inv(1.0_f64),
        erf_inv(-1.0),
        erfc_inv(0.0),
        erfc_inv(2.0),
        normal_quantile(0.0),
        normal_quantile(1.0),
    ] {
        assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
    }
    assert_eq!(erf_inv(0.0_f64).unwrap(), 0.0);
    assert_eq!(erfc_inv(1.0_f64).unwrap(), 0.0);
    assert_eq!(normal_quantile(0.5_f64).unwrap(), 0.0);
}
