//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! value rows have a bound and the error rows have none, and the hard cases of `PLAN.md` have
//! rows.


mod common;

use common::{Table, num, opt};
use ricemath_special::Float;

// This binary checks fixture structure; retain the shared replay and route P helpers.
type FixtureFunction = fn(&[f64]) -> Result<f64, ricemath_special::Error>;
const _: fn(&str, FixtureFunction) -> common::Report = common::replay::<f64, FixtureFunction>;
const _: fn(f64, f64, f64) -> bool = common::close::<f64>;

const PLAN: [&str; 21] = [
    "beta",
    "beta_inc",
    "beta_inc_inv",
    "dawson",
    "digamma",
    "erf",
    "erf_inv",
    "erfc",
    "erfc_inv",
    "erfcx",
    "gamma",
    "gamma_p",
    "gamma_p_inv",
    "gamma_q",
    "gamma_q_inv",
    "gamma_ratio",
    "gamma_sign",
    "ln_beta",
    "ln_gamma",
    "pochhammer",
    "trigamma",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                assert!(num(&r[s]) >= num(&r[o]).abs(), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// The hard cases of `PLAN.md` have rows in both files: the poles and the points next to
/// them, a large argument and its overflow, a tiny argument, the zeros of `ln_gamma`, the far
/// tail of `erfc`, a tiny and a large `a` in the incomplete gamma functions, and `x` near the
/// switch points of the methods.
#[test]
fn the_hard_cases_have_rows() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        check_gamma_hard_cases(&t);
        check_other_hard_cases(&t);
    }
}

fn has_value(t: &Table, function: &str, x: f64, y: Option<f64>) -> bool {
    let (f, a1, a2, e) = (t.col("function"), t.col("a1"), t.col("a2"), t.col("error"));
    t.rows.iter().any(|r| {
        r[f] == function
            && r[e] == "-"
            && opt(&r[a1]).is_some_and(|v| (v - x).abs() <= 1e-6 * x.abs())
            && y.is_none_or(|y| opt(&r[a2]).is_some_and(|v| (v - y).abs() <= 1e-6 * y))
    })
}

fn has_error(t: &Table, function: &str, x: f64, what: &str) -> bool {
    let (f, a1, e) = (t.col("function"), t.col("a1"), t.col("error"));
    t.rows.iter().any(|r| {
        r[f] == function
            && r[e] == what
            // Preserve numeric equality, including either zero sign, without a tolerance.
            && opt(&r[a1]).is_some_and(|v| v.partial_cmp(&x) == Some(core::cmp::Ordering::Equal))
    })
}

fn check_gamma_hard_cases(t: &Table) {
    let value = |function, x, y| has_value(t, function, x, y);
    let error = |function, x, what| has_error(t, function, x, what);
        let name = &t.name;
        for function in ["gamma", "ln_gamma", "gamma_sign", "digamma", "trigamma"] {
            for pole in [0.0, -1.0, -2.0] {
                assert!(
                    error(function, pole, "NoValue"),
                    "{name}: {function} pole {pole}"
                );
            }
            // -1 + 2^-30 is -1 in f32: the near-pole row is in the f64 file only
            if !name.contains("f32") {
                assert!(
                    value(function, -1.0 + 2f64.powi(-30), None),
                    "{name}: {function}"
                );
            }
            assert!(value(function, -1.5, None), "{name}: {function}");
            // trigamma(1e-20) = 1e40 is above the f32 range: 1e-10 there
            let tiny = if name.contains("f32") && function == "trigamma" {
                1e-10
            } else {
                1e-20
            };
            assert!(value(function, tiny, None), "{name}: {function}");
        }
}

fn check_other_hard_cases(t: &Table) {
    let value = |function, x, y| has_value(t, function, x, y);
    let name = &t.name;
        assert!(value("ln_gamma", 1.0, None) && value("ln_gamma", 2.0, None));
        assert!(value("ln_gamma", 1e15, None), "{name}");
        assert!(
            value("erfc", 9.0, None) && value("erfcx", 1e10, None),
            "{name}"
        );
        for x in [1.0, 6.5] {
            assert!(value("erf", x, None) && value("dawson", x, None), "{name}");
        }
        // the f32 rows of a large a near x = a are too wide to check (PLAN.md, C9)
        let large = if name.contains("f32") { 100.0 } else { 1e4 };
        for a in [1e-10, large] {
            assert!(value("gamma_q", a, Some(a + 1.0)), "{name}: a={a}");
        }
        assert!(value("gamma_q", 1e-10, Some(0.5)), "{name}");
        assert!(value("pochhammer", 1e5, Some(1e-10)), "{name}");
        assert!(value("beta_inc", 1e-3, Some(1e4)), "{name}");
}
