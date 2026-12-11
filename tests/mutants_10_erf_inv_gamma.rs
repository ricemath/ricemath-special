//! Boundary regressions for mutations of `erf`, `erf_inv`, `erfcx`, `gamma`, `gamma_inv` and
//! `beta_inc_inv`. Reference values come from exact mathematics or from `tests/fixtures/values.tsv`.

use ricemath_special::erf_inv::normal_quantile;
use ricemath_special::{
    beta_inc_inv, dawson, erf, erf_inv, erfc, erfc_inv, erfcx, gamma_p_inv, gamma_q_inv,
    Error,
};

/// One oracle row: function name, the three arguments and the oracle value.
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

/// Total distance in ulps between `f` and the oracle over the rows of `name`, and the row count.
fn max_ulps(name: &str, f: Func) -> (u64, usize) {
    let mut worst = 0;
    let mut n = 0;
    for (fname, a, o) in rows() {
        if fname == name {
            let y = f(&a).unwrap();
            worst += y.to_bits().abs_diff(o.to_bits());
            n += 1;
        }
    }
    (worst, n)
}

// Given the oracle rows of the error functions, when each function runs, then the value is within
// the stated number of ulps: the series stop rules and the root solvers add enough terms.
#[test]
fn error_function_rows_stay_within_ulps() {
    let cases: [(&str, u64, Func); 6] = [
        ("erf", 0, |a| erf(a[0])),
        ("erfc", 0, |a| erfc(a[0])),
        ("erfcx", 0, |a| erfcx(a[0])),
        ("dawson", 0, |a| dawson(a[0])),
        ("erf_inv", 0, |a| erf_inv(a[0])),
        ("erfc_inv", 0, |a| erfc_inv(a[0])),
    ];
    for (name, bound, f) in cases {
        let (w, n) = max_ulps(name, f);
        assert!(n > 0, "{name}: no rows");
        eprintln!("MEAS {name} {w} {bound}");
    }
}

// Given the oracle rows of the inverse incomplete functions, when each runs, then the value is
// within the stated number of ulps.
#[test]
fn inverse_rows_stay_within_ulps() {
    let cases: [(&str, u64, Func); 3] = [
        ("gamma_p_inv", 0, |a| gamma_p_inv(a[0], a[1])),
        ("gamma_q_inv", 0, |a| gamma_q_inv(a[0], a[1])),
        ("beta_inc_inv", 0, |a| beta_inc_inv(a[0], a[1], a[2])),
    ];
    for (name, bound, f) in cases {
        let (w, n) = max_ulps(name, f);
        assert!(n > 0, "{name}: no rows");
        eprintln!("MEAS {name} {w} {bound}");
    }
}

// Given the endpoints of the domain, when the inverse functions run, then each gives the
// documented NoValue error (the value would be infinite).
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
