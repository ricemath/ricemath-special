//! Writes the validation report (JSON) of every public function to the path in the first argument.
//!
//! Each function is replayed over its fixture rows for `f64` and `f32` with the helper of the
//! tests, which panics on a failed row: a written report means that every row passed. `worst`
//! is the largest route O error in units of `eps * scale`. The output is deterministic.

#[path = "../tests/common/mod.rs"]
#[expect(
    clippy::panic,
    clippy::indexing_slicing,
    clippy::print_stderr,
    reason = "shared test helper reused by the validation report example"
)]
mod common;

use ricemath_special::{
    Float, beta, beta_inc, beta_inc_inv, dawson, digamma, erf, erf_inv, erfc, erfc_inv, erfcx,
    gamma, gamma_p, gamma_p_inv, gamma_q, gamma_q_inv, gamma_ratio, gamma_sign, ln_beta, ln_gamma,
    pochhammer, trigamma,
};

// The report does not compare two values: this names the one helper that it does not call, so
// that the unchanged test module gives no dead-code warning here.
const _: fn(f64, f64, f64) -> bool = common::close::<f64>;

/// Argument `i` of a fixture row. A missing argument is NaN, which fails a value row.
fn arg<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or_else(|| T::from_f64(f64::NAN))
}

/// One line of the report.
fn line(function: &str, kind: &str, r: common::Report) -> String {
    format!(
        "  {{\"function\": \"{function}\", \"type\": \"{kind}\", \"rows\": {}, \
         \"error_rows\": {}, \"worst\": {:.3e}}}",
        r.rows, r.error_rows, r.worst
    )
}

/// Replays one function of the given argument positions for `f64`, then for `f32`.
macro_rules! entry {
    ($lines:ident, $function:ident($($i:literal),+)) => {
        let name = stringify!($function);
        let r = common::replay::<f64, _>(name, |a| $function($(arg(a, $i)),+));
        $lines.push(line(name, "f64", r));
        let r = common::replay::<f32, _>(name, |a| $function($(arg(a, $i)),+));
        $lines.push(line(name, "f32", r));
    };
}

/// All entries, in the order of the modules in `src/lib.rs`.
fn entries() -> Vec<String> {
    let mut l = Vec::new();
    entry!(l, beta(0, 1));
    entry!(l, ln_beta(0, 1));
    entry!(l, beta_inc_inv(0, 1, 2));
    entry!(l, erf(0));
    entry!(l, erfc(0));
    entry!(l, erf_inv(0));
    entry!(l, erfc_inv(0));
    entry!(l, erfcx(0));
    entry!(l, dawson(0));
    entry!(l, gamma(0));
    entry!(l, ln_gamma(0));
    entry!(l, gamma_sign(0));
    entry!(l, gamma_p_inv(0, 1));
    entry!(l, gamma_q_inv(0, 1));
    entry!(l, gamma_ratio(0, 1));
    entry!(l, pochhammer(0, 1));
    entry!(l, beta_inc(0, 1, 2));
    entry!(l, gamma_p(0, 1));
    entry!(l, gamma_q(0, 1));
    entry!(l, digamma(0));
    entry!(l, trigamma(0));
    l
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: validation_report <output.json>")?;
    let report = format!("[\n{}\n]\n", entries().join(",\n"));
    std::fs::write(path, report)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn report_covers_every_function_and_matches_committed_bytes() {
        // Given all public functions, replay both types and check the committed report.
        let functions = [
            "beta",
            "ln_beta",
            "beta_inc_inv",
            "erf",
            "erfc",
            "erf_inv",
            "erfc_inv",
            "erfcx",
            "dawson",
            "gamma",
            "ln_gamma",
            "gamma_sign",
            "gamma_p_inv",
            "gamma_q_inv",
            "gamma_ratio",
            "pochhammer",
            "beta_inc",
            "gamma_p",
            "gamma_q",
            "digamma",
            "trigamma",
        ];
        let lines = super::entries();
        assert_eq!(lines.len(), 42);
        for (line, (function, kind)) in lines.iter().zip(
            functions
                .iter()
                .flat_map(|name| [(name, "f64"), (name, "f32")]),
        ) {
            assert!(line.starts_with(&format!(
                "  {{\"function\": \"{function}\", \"type\": \"{kind}\","
            )));
        }
        assert_eq!(
            format!("[\n{}\n]\n", lines.join(",\n")),
            include_str!("../docs/validation-report.json")
        );
    }
}
