//! Writes the validation report (JSON) of every public function to the path in the first argument.
//!
//! Each function is replayed over its fixture rows for `f64` and `f32`, using the same route
//! calculations as the test helper with checked fields and error returns. A written report
//! means every row passed. `worst` is the largest route O error in units of `eps * scale`.
//! The output is deterministic.

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

use ricemath_special::{
    Float, beta, beta_inc, beta_inc_inv, dawson, digamma, erf, erf_inv, erfc, erfc_inv, erfcx,
    gamma, gamma_p, gamma_p_inv, gamma_q, gamma_q_inv, gamma_ratio, gamma_sign, ln_beta, ln_gamma,
    pochhammer, trigamma,
};

// The report does not compare two values: this names the one helper that it does not call, so
// that the unchanged test module gives no dead-code warning here.
#[cfg(test)]
const _: fn(f64, f64, f64) -> bool = common::close::<f64>;

/// Argument `i` of a fixture row. A missing argument is NaN, which fails a value row.
fn arg<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or_else(|| T::from_f64(f64::NAN))
}

/// One line of the report.
fn line(function: &str, kind: &str, r: replay::Report) -> String {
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
        let r = replay::run::<f64, _>(name, |a| $function($(arg(a, $i)),+))?;
        #[cfg(test)]
        compare_reference(r, common::replay::<f64, _>(name, |a| $function($(arg(a, $i)),+)));
        $lines.push(line(name, "f64", r));
        let r = replay::run::<f32, _>(name, |a| $function($(arg(a, $i)),+))?;
        #[cfg(test)]
        compare_reference(r, common::replay::<f32, _>(name, |a| $function($(arg(a, $i)),+)));
        $lines.push(line(name, "f32", r));
    };
}

#[cfg(test)]
fn compare_reference(got: replay::Report, reference: common::Report) {
    assert_eq!(
        (got.rows, got.error_rows, got.x_rows, got.mono_steps),
        (
            reference.rows,
            reference.error_rows,
            reference.x_rows,
            reference.mono_steps
        )
    );
    assert_eq!(got.worst.to_bits(), reference.worst.to_bits());
}

/// All entries, in the order of the modules in `src/lib.rs`.
fn entries() -> Result<Vec<String>, Box<dyn core::error::Error>> {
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
    Ok(l)
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: validation_report <output.json>")?;
    let report = format!("[\n{}\n]\n", entries()?.join(",\n"));
    std::fs::write(path, report)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn checked_replay_rejects_wrong_values_and_missing_functions() {
        // Given broken results, when checked replay runs, then it returns the failed rows.
        let wrong =
            super::replay::run::<f64, _>("gamma", |a| super::gamma(a[0]).map(|v| v * (1.0 + 1e-9)));
        assert!(wrong.unwrap_err().to_string().contains("failed rows"));
        let nan = super::replay::run::<f64, _>("gamma", |_| Ok(f64::NAN));
        assert!(nan.unwrap_err().to_string().contains("failed rows"));
        let missing = super::replay::run::<f64, _>("missing", |_| Ok(0.0));
        assert!(
            missing
                .unwrap_err()
                .to_string()
                .contains("no rows of missing")
        );
    }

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
        let lines = super::entries().unwrap();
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

/// Checked fixture replay for the command-line report. The test helper remains the
/// reference for identical route calculations, but deliberately panics on malformed data.
mod replay {
    use std::collections::HashMap;
    use std::io::Write;

    use ricemath_special::{Error, Float};

    type Failure = Box<dyn core::error::Error>;

    #[derive(Clone, Copy, Debug, Default)]
    pub(super) struct Report {
        pub rows: usize,
        pub error_rows: usize,
        pub x_rows: usize,
        pub mono_steps: usize,
        pub worst: f64,
    }

    struct Table {
        name: &'static str,
        columns: Vec<String>,
        rows: Vec<Vec<String>>,
    }

    impl Table {
        fn read<T: Float>() -> Result<Self, Failure> {
            let name = if T::MANTISSA_DIGITS == 53 {
                "values.tsv"
            } else {
                "values_f32.tsv"
            };
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name);
            let text = std::fs::read_to_string(path)?;
            let mut lines = text.lines().filter(|l| !l.starts_with('#'));
            let columns: Vec<String> = lines
                .next()
                .ok_or("no column line")?
                .split('\t')
                .map(str::to_string)
                .collect();
            let rows: Vec<Vec<String>> = lines
                .map(|l| l.split('\t').map(str::to_string).collect())
                .collect();
            if rows.iter().any(|r| r.len() != columns.len()) {
                return Err(format!("{name}: bad row length").into());
            }
            Ok(Self {
                name,
                columns,
                rows,
            })
        }

        fn field<'a>(&self, row: &'a [String], column: &str) -> Result<&'a str, Failure> {
            let index = self
                .columns
                .iter()
                .position(|c| c == column)
                .ok_or_else(|| format!("{}: no column {column}", self.name))?;
            row.get(index)
                .map(String::as_str)
                .ok_or_else(|| format!("{}: missing field {column}", self.name).into())
        }
    }

    fn within(error: f64, bound: f64) -> bool {
        error <= bound
    }

    fn number(field: &str) -> Result<f64, Failure> {
        Ok(field.parse()?)
    }

    fn optional(field: &str) -> Result<Option<f64>, Failure> {
        if field == "-" {
            Ok(None)
        } else {
            number(field).map(Some)
        }
    }

    fn arguments<T: Float>(t: &Table, row: &[String]) -> Result<Vec<T>, Failure> {
        let mut args = Vec::new();
        for column in ["a1", "a2", "a3"] {
            if let Some(value) = optional(t.field(row, column)?)? {
                args.push(T::from_f64(value));
            }
        }
        Ok(args)
    }

    struct Values {
        value: f64,
        bound: f64,
    }

    fn check_value<T: Float>(
        t: &Table,
        row: &[String],
        value: f64,
        at: &str,
        report: &mut Report,
        failures: &mut Vec<String>,
    ) -> Result<Values, Failure> {
        let o = number(t.field(row, "o")?)?;
        let y = value;
        let unit = T::EPSILON.to_f64() * number(t.field(row, "scale")?)?;
        let bound = number(t.field(row, "k")?)? * unit;
        if unit > 0.0 {
            report.worst = report.worst.max((y - o).abs() / unit);
        }
        if !within((y - o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
                (y - o).abs()
            ));
        }
        if let Some(x) = optional(t.field(row, "x")?)? {
            report.x_rows += 1;
            if !within((y - x).abs(), bound + (x - o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, scipy {x:e}"));
            }
        }
        Ok(Values { value: y, bound })
    }

    fn check_monotonic(
        t: &Table,
        row: &[String],
        values: &Values,
        at: &str,
        report: &mut Report,
        last: &mut HashMap<String, (f64, f64)>,
        failures: &mut Vec<String>,
    ) -> Result<(), Failure> {
        let direction = t.field(row, "mono")?;
        let group = t.field(row, "group")?;
        let (y, bound) = (values.value, values.bound);
        if direction != "-" {
            if let Some(&(py, pb)) = last.get(group) {
                report.mono_steps += 1;
                let step = if direction == "up" { y - py } else { py - y };
                if !within(-step, 2.0 * bound.max(pb)) {
                    failures.push(format!("{at}: route P: not {direction}: {py:e} then {y:e}"));
                }
            }
            last.insert(group.to_string(), (y, bound));
        }
        Ok(())
    }

    pub(super) fn run<T: Float, F: Fn(&[T]) -> Result<T, Error>>(
        function: &str,
        f: F,
    ) -> Result<Report, Failure> {
        let t = Table::read::<T>()?;
        let mut report = Report::default();
        let mut failures = Vec::new();
        let mut last = HashMap::new();
        for row in &t.rows {
            if t.field(row, "function")? != function {
                continue;
            }
            report.rows += 1;
            let at = format!(
                "{} {function}({}, {}, {})",
                t.name,
                t.field(row, "a1")?,
                t.field(row, "a2")?,
                t.field(row, "a3")?
            );
            let got = f(&arguments::<T>(&t, row)?);
            let error = t.field(row, "error")?;
            if error != "-" {
                report.error_rows += 1;
                let ok = match error.strip_prefix("InvalidInput:") {
                    Some(want) => {
                        matches!(got, Err(Error::InvalidInput { name, .. }) if name == want)
                    }
                    None => matches!(got, Err(Error::NoValue { .. })),
                };
                if !ok {
                    failures.push(format!("{at}: expected {error}, got {got:?}"));
                }
                continue;
            }
            let y = match got {
                Ok(y) => y.to_f64(),
                Err(err) => {
                    let o = number(t.field(row, "o")?)?;
                    failures.push(format!("{at}: expected {o:e}, got the error {err:?}"));
                    continue;
                }
            };
            let values = check_value::<T>(&t, row, y, &at, &mut report, &mut failures)?;
            check_monotonic(&t, row, &values, &at, &mut report, &mut last, &mut failures)?;
        }
        if report.rows == 0 {
            return Err(format!("{}: no rows of {function}", t.name).into());
        }
        if !failures.is_empty() {
            return Err(format!(
                "{}: {} failed rows:\n{}",
                t.name,
                failures.len(),
                failures.join("\n")
            )
            .into());
        }
        writeln!(std::io::stderr(), "{} {function}: {report:?}", t.name)?;
        Ok(report)
    }

    #[cfg(test)]
    mod tests {
        use super::{Table, number, optional, within};

        #[test]
        fn malformed_fields_return_errors_and_nan_fails_bounds() {
            // Given malformed fields, when they are read, then checked access returns errors.
            let table = Table {
                name: "malformed",
                columns: vec!["a1".to_string()],
                rows: Vec::new(),
            };
            assert!(table.field(&[], "a1").is_err());
            assert!(table.field(&[], "missing").is_err());
            assert!(number("invalid").is_err());
            assert!(optional("invalid").is_err());
            assert_eq!(optional("-").unwrap(), None);
            assert!(!within(f64::NAN, 1.0));
            assert!(!within(1.0, f64::NAN));
            assert!(within(1.0, 1.0));
        }
    }
}
