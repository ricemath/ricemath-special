//! Writes the validation report (JSON) of every public function to the path in the first argument.
//!
//! Each function is replayed over its fixture rows for `f64` and `f32` with the helper of the
//! tests, which panics on a failed row: a written report means that every row passed. `worst`
//! is the largest route O error in units of `eps * scale`. The output is deterministic.

#[path = "../tests/common/mod.rs"]
mod common;

use std::fmt::Write as _;

use ricemath_special::{
    beta, beta_inc, beta_inc_inv, dawson, digamma, erf, erf_inv, erfc, erfc_inv, erfcx, gamma,
    gamma_p, gamma_p_inv, gamma_q, gamma_q_inv, gamma_ratio, gamma_sign, ln_beta, ln_gamma,
    pochhammer, trigamma,
};

// The report does not compare two values: this names the one helper that it does not call, so
// that the unchanged test module gives no dead-code warning here.
const _: fn(f64, f64, f64) -> bool = common::close::<f64>;

/// One line of the report.
fn line(function: &str, kind: &str, r: common::Report) -> String {
    let mut s = String::new();
    write!(
        s,
        "  {{\"function\": \"{function}\", \"type\": \"{kind}\", \"rows\": {}, \
         \"error_rows\": {}, \"worst\": {:.3e}}}",
        r.rows, r.error_rows, r.worst
    )
    .expect("writing to a String cannot fail");
    s
}

/// Replays one function for `f64`, then for `f32`.
macro_rules! entry {
    ($lines:ident, $function:ident, |$a:ident| $call:expr) => {
        let name = stringify!($function);
        let r = common::replay::<f64, _>(name, |$a| $call);
        $lines.push(line(name, "f64", r));
        let r = common::replay::<f32, _>(name, |$a| $call);
        $lines.push(line(name, "f32", r));
    };
}

/// All entries, in the order of the modules in `src/lib.rs`.
fn entries() -> Vec<String> {
    let mut l = Vec::new();
    entry!(l, beta, |a| beta(a[0], a[1]));
    entry!(l, ln_beta, |a| ln_beta(a[0], a[1]));
    entry!(l, beta_inc_inv, |a| beta_inc_inv(a[0], a[1], a[2]));
    entry!(l, erf, |a| erf(a[0]));
    entry!(l, erfc, |a| erfc(a[0]));
    entry!(l, erf_inv, |a| erf_inv(a[0]));
    entry!(l, erfc_inv, |a| erfc_inv(a[0]));
    entry!(l, erfcx, |a| erfcx(a[0]));
    entry!(l, dawson, |a| dawson(a[0]));
    entry!(l, gamma, |a| gamma(a[0]));
    entry!(l, ln_gamma, |a| ln_gamma(a[0]));
    entry!(l, gamma_sign, |a| gamma_sign(a[0]));
    entry!(l, gamma_p_inv, |a| gamma_p_inv(a[0], a[1]));
    entry!(l, gamma_q_inv, |a| gamma_q_inv(a[0], a[1]));
    entry!(l, gamma_ratio, |a| gamma_ratio(a[0], a[1]));
    entry!(l, pochhammer, |a| pochhammer(a[0], a[1]));
    entry!(l, beta_inc, |a| beta_inc(a[0], a[1], a[2]));
    entry!(l, gamma_p, |a| gamma_p(a[0], a[1]));
    entry!(l, gamma_q, |a| gamma_q(a[0], a[1]));
    entry!(l, digamma, |a| digamma(a[0]));
    entry!(l, trigamma, |a| trigamma(a[0]));
    l
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: validation_report <output.json>")?;
    let report = format!("[\n{}\n]\n", entries().join(",\n"));
    std::fs::write(path, report)?;
    Ok(())
}
