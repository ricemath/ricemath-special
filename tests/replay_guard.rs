//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds and the properties of the fixtures hold for exact data, for
//! every function of the plan.

mod common;

// Keep the shared route P helper linked in this test binary.
const _: fn(f64, f64, f64) -> bool = common::close::<f64>;

use std::collections::HashMap;

use common::{Table, args, num, opt};
use ricemath_special::gamma::{gamma, gamma_sign, ln_gamma};
use ricemath_special::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("gamma", |a| gamma(a[0]).map(|v| v * (1.0 + 1e-9)));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("ln_gamma", |a| ln_gamma(a[0]).map(|v| v * (1.0 + 1e-3)));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("gamma", |a| {
        gamma(if a[0].is_finite() { a[0] } else { 1.5 })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("gamma", |a| {
        gamma(a[0]).map_err(|e| match e {
            Error::InvalidInput { .. } => Error::InvalidInput {
                name: "y",
                reason: "test",
            },
            other => other,
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_where_there_is_none() {
    common::replay::<f32, _>("gamma", |a| match gamma(a[0]) {
        Err(Error::NoValue { .. }) => Ok(1.0),
        other => other,
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_error_where_there_is_a_value() {
    common::replay::<f64, _>("ln_gamma", |a| {
        if a[0] > 1e9 {
            Err(Error::NoConvergence { reason: "test" })
        } else {
            ln_gamma(a[0])
        }
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_sign() {
    common::replay::<f64, _>("gamma_sign", |a| {
        gamma_sign(a[0]).map(|s| if a[0] < -100.0 { -s } else { s })
    });
}

/// `ln(gamma(x))` near the zeros of `ln Gamma` and for large `x` (where `gamma` overflows) is
/// not a correct `ln_gamma`: the fixture rows reject it.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_log_of_gamma() {
    common::replay::<f64, _>("ln_gamma", |a| gamma(a[0]).map(|g| g.abs().ln()));
}

/// The oracle of one fixture file: the value or the error of each row, by the function and
/// the bits of the arguments.
struct Oracle {
    map: HashMap<(String, Vec<u64>), Result<f64, String>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, e, o) = (t.col("function"), t.col("error"), t.col("o"));
        let mut map = HashMap::new();
        for r in &t.rows {
            let key = (r[f].clone(), bits(&args::<T>(&t, r)));
            let v = if r[e] == "-" {
                Ok(num(&r[o]))
            } else {
                Err(r[e].clone())
            };
            map.insert(key, v);
        }
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, a: &[T]) -> Result<T, Error> {
        match self.map.get(&(function.to_string(), bits(a))) {
            Some(Ok(o)) => Ok(T::from_f64(*o)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some("x") => Err(invalid("x")),
                Some("a") => Err(invalid("a")),
                Some("b") => Err(invalid("b")),
                Some("n") => Err(invalid("n")),
                Some("p") => Err(invalid("p")),
                Some("q") => Err(invalid("q")),
                Some(other) => panic!("unknown argument {other}"),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("{function}: no row for {a:?}"),
        }
    }
}

fn invalid(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "fixture",
    }
}

fn bits<T: Float>(a: &[T]) -> Vec<u64> {
    a.iter().map(|v| v.to_f64().to_bits()).collect()
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut functions: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    functions.dedup();
    let (mut rows, mut error_rows) = (0, 0);
    for function in &functions {
        let r = common::replay::<T, _>(function, |a| oracle.get(function, a));
        rows += r.rows;
        error_rows += r.error_rows;
    }
    assert_eq!(functions.len(), 21);
    assert!(
        t.rows
            .iter()
            .all(|r| opt(&r[t.col("k")]).is_none_or(|k| k >= 16.0))
    );
    (rows, error_rows)
}

#[test]
fn helper_accepts_the_f64_oracle() {
    assert_eq!(helpers_accept_the_oracle::<f64>(), TOTAL_F64);
}

#[test]
fn helper_accepts_the_f32_oracle() {
    assert_eq!(helpers_accept_the_oracle::<f32>(), TOTAL_F32);
}

const TOTAL_F64: (usize, usize) = (4057, 319);
const TOTAL_F32: (usize, usize) = (3139, 350);
