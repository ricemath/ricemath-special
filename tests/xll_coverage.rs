//! Coverage of the Excel XLL for the Airy, Bessel and stable helper families. Each such function
//! of the C header `capi/include/ricemath_special.h` (the `_f32` form counts with its f64 form)
//! must have a `UDF(name, ...)` line in `excel-xll/src/udf_list.h` or a `LIST(name, ...)` line in
//! `excel-xll/src/udf_list_array.h`, a row in `docs/excel-xll.md`, or be in `EXCEPTIONS` with a
//! reason. The files are read at run time; no state file exists.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// Names of the stable helper functions in scope (the Airy and Bessel names are found by prefix).
const STABLE: &[&str] = &[
    "cosm1",
    "entr",
    "expit",
    "exprel",
    "hypot3",
    "log1mexp",
    "log1pexp",
    "log1pmx",
    "log_expit",
    "logaddexp",
    "logit",
    "logsubexp",
    "logsumexp",
    "logsumexp_weighted",
    "powm1",
    "rel_entr",
    "sinc",
    "sinc_pi",
    "sqrt1pm1",
    "xlog1py",
    "xlogy",
];

/// Functions with no XLL row, each with its reason.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "bessel_jy_nu",
        "returns two outputs; the real-order XLL shape returns one scalar; use BESSEL_J_NU and BESSEL_Y_NU",
    ),
    (
        "bessel_ik_nu",
        "returns two outputs; the real-order XLL shape returns one scalar; use BESSEL_I_NU and BESSEL_K_NU",
    ),
    (
        "bessel_j_zeros",
        "takes an order and a buffer length; the XLL list shapes accept only one input; use BESSEL_J_ZERO for each index",
    ),
    (
        "logsumexp",
        "takes a vector of values (a pointer and a length); every XLL row takes scalar numbers, and logaddexp gives the pair form",
    ),
    (
        "logsumexp_weighted",
        "takes two vectors (values and weights) and a pointer for the sign; every XLL row takes scalar numbers",
    ),
    (
        "bessel_jn",
        "takes a signed 32-bit order; the XLL order shape is unsigned, and bessel_j_fill gives the orders 0 to len-1",
    ),
    (
        "bessel_yn",
        "takes a signed 32-bit order; the XLL order shape is unsigned, and bessel_y_fill gives the orders 0 to len-1",
    ),
    (
        "bessel_in",
        "takes a signed 32-bit order; the XLL order shape is unsigned, and bessel_i_fill gives the orders 0 to len-1",
    ),
    (
        "bessel_ine",
        "takes a signed 32-bit order; the XLL order shape is unsigned, and bessel_ie_fill gives the orders 0 to len-1",
    ),
    (
        "bessel_kn",
        "takes a signed 32-bit order; the XLL order shape is unsigned, and bessel_k_fill gives the orders 0 to len-1",
    ),
    (
        "bessel_kne",
        "takes a signed 32-bit order; the XLL order shape is unsigned, and bessel_ke_fill gives the orders 0 to len-1",
    ),
    (
        "bessel_jy_nu",
        "writes to two separate output pointers; use the scalar bessel_j_nu and bessel_y_nu XLL functions for the pair",
    ),
    (
        "bessel_ik_nu",
        "writes to two separate output pointers; use the scalar bessel_i_nu and bessel_k_nu XLL functions for the pair",
    ),
    (
        "bessel_j_zeros",
        "takes an unsigned order before the output buffer and length; the XLL fill shape takes a real argument before that buffer",
    ),
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn in_scope(name: &str) -> bool {
    name.starts_with("airy") || name.starts_with("bessel_") || STABLE.contains(&name)
}

/// Names (no prefix, no `_f32`) of the in-scope functions that the C header declares.
fn header_functions(text: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_special_") else {
            continue;
        };
        let name = rest.strip_suffix("_f32").unwrap_or(rest);
        // The forms of this language come with its own task.
        if in_scope(name) && !line.contains("rm_ratio") && !line.contains("int64_t") {
            set.insert(name.to_string());
        }
    }
    set
}

/// Names that a list file declares with the macro `macro_name(`.
fn declared(text: &str, macro_name: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for line in text.lines() {
        if let Some(rest) = line.trim().strip_prefix(macro_name) {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            set.insert(name);
        }
    }
    set
}

/// The functions that are neither declared nor excepted, and the exceptions without a reason.
fn problems(
    header: &BTreeSet<String>,
    xll: &BTreeSet<String>,
    docs: &str,
    exceptions: &[(&str, &str)],
) -> Vec<String> {
    let mut out = Vec::new();
    for name in header {
        let excepted = exceptions.iter().any(|(n, _)| n == name);
        if !xll.contains(name) && !excepted {
            out.push(format!("rm_special_{name} has no XLL row and no exception"));
        }
        if xll.contains(name) && !docs.contains(&format!("| `SPECIAL.{}` |", name.to_uppercase())) {
            out.push(format!("rm_special_{name} has no row in docs/excel-xll.md"));
        }
    }
    for (name, reason) in exceptions {
        if reason.len() < 20 || reason.contains("not written yet") {
            out.push(format!("exception {name} has no real reason"));
        }
        if xll.contains(*name) {
            out.push(format!(
                "exception {name} is in the XLL: remove it from EXCEPTIONS"
            ));
        }
    }
    out
}

/// The crates.io package has none of the files that these tests read; the gate runs them from the repository.
fn in_repository() -> bool {
    root().join("capi/include/ricemath_special.h").exists()
}

fn xll_names() -> BTreeSet<String> {
    let mut xll = declared(&read("excel-xll/src/udf_list.h"), "UDF(");
    xll.extend(declared(&read("excel-xll/src/udf_list_array.h"), "LIST("));
    xll
}

// Given the C header, when the XLL lists are read, then every Airy, Bessel and stable function has a row or an exception.
#[test]
fn every_family_function_is_in_the_xll() {
    if !in_repository() {
        return;
    }
    let header = header_functions(&read("capi/include/ricemath_special.h"));
    assert!(header.len() >= 56, "header names found: {}", header.len());
    let found = problems(
        &header,
        &xll_names(),
        &read("docs/excel-xll.md"),
        EXCEPTIONS,
    );
    assert!(
        found.is_empty(),
        "XLL coverage problems:\n{}",
        found.join("\n")
    );
}

// Given a copy of the lists without one function, when the check runs, then it fails and names the function.
#[test]
fn a_missing_function_is_named() {
    if !in_repository() {
        return;
    }
    let header = header_functions(&read("capi/include/ricemath_special.h"));
    let mut xll = xll_names();
    assert!(xll.remove("airy_ai_zeros"));
    let found = problems(&header, &xll, &read("docs/excel-xll.md"), EXCEPTIONS);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("airy_ai_zeros"), "{found:?}");
}

// Given an exception without a reason, when the check runs, then it fails.
#[test]
fn an_exception_needs_a_reason() {
    let header = BTreeSet::new();
    let found = problems(
        &header,
        &BTreeSet::new(),
        "",
        &[("bessel_jn", "not written yet")],
    );
    assert_eq!(found.len(), 1, "{found:?}");
}
