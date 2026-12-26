//! Coverage of the XLL uncertainty forms. The C header `capi/include/ricemath_special_uncertain.h`
//! lists each function with a `_u` or `_propagate` form (the `_f32` form counts with its f64
//! form). Each such function must have a `UDFU(name, ...)` line in
//! `excel-xll/src/udf_list_u.h` (the `_U` Excel form), or be in `NOT_POSSIBLE` with a reason. The lists are read
//! from the two files at run time; no state file exists.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// Functions that cannot have an XLL form, each with its reason.
const NOT_POSSIBLE: &[(&str, &str)] = &[
    (
        "bessel_i_nu",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "bessel_i_nu_scaled",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "bessel_j_nu",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "bessel_k_nu",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "bessel_k_nu_scaled",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "bessel_y_nu",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "bose_einstein",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "cosh_integral",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "cos_integral",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "expint_ei",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "expint_ein",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "expint_ei_scaled",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "expit",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "exprel",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "fermi_dirac",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "fresnel_c",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "fresnel_s",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "hyp1f1",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "hyperu",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "lambert_w0",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "lambert_wm1",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "log1pexp",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "log_integral",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "log_integral_offset",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "logit",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "polylog",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "sinc",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "sinh_integral",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "sin_integral",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "voigt_profile",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "wright_omega",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
    (
        "xlogy",
        "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list",
    ),
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Names (lower case, no suffix) of the functions with an uncertainty form in the C header.
fn header_functions(text: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_special_") else {
            continue;
        };
        let rest = rest.strip_suffix("_f32").unwrap_or(rest);
        for suffix in ["_propagate", "_u"] {
            if let Some(name) = rest.strip_suffix(suffix) {
                if !name.is_empty() {
                    set.insert(name.to_string());
                }
            }
        }
    }
    set
}

/// Names (lower case) of the functions with a `UDFU(name, ...)` line in the XLL list.
fn xll_functions(text: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for line in text.lines() {
        if let Some(rest) = line.trim().strip_prefix("UDFU(") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            set.insert(name);
        }
    }
    set
}

/// The functions with no XLL form that are not in the list, and the list entries with a bad reason.
fn problems(
    header: &BTreeSet<String>,
    xll: &BTreeSet<String>,
    list: &[(&str, &str)],
) -> Vec<String> {
    let mut out = Vec::new();
    for name in header {
        if !xll.contains(name) && !list.iter().any(|(n, _)| n == name) {
            out.push(format!("no XLL form for {name}"));
        }
    }
    for (name, reason) in list {
        let reason = reason.trim().to_lowercase();
        if reason.is_empty() || reason.contains("not written yet") {
            out.push(format!("list entry {name} has no real reason"));
        }
    }
    out
}

fn load() -> (BTreeSet<String>, BTreeSet<String>) {
    let header = fs::read_to_string(root().join("capi/include/ricemath_special_uncertain.h"))
        .expect("C header");
    let xll = fs::read_to_string(root().join("excel-xll/src/udf_list_u.h")).expect("XLL list");
    (header_functions(&header), xll_functions(&xll))
}

#[test]
fn every_uncertainty_function_has_an_xll_form() {
    let (header, xll) = load();
    assert!(
        header.len() >= 40,
        "header read: {} functions",
        header.len()
    );
    let found = problems(&header, &xll, NOT_POSSIBLE);
    assert!(found.is_empty(), "XLL coverage gaps: {found:?}");
}

#[test]
fn a_removed_xll_form_fails_and_is_named() {
    let (header, mut xll) = load();
    assert!(xll.remove("erfi"), "erfi has an XLL form");
    let found = problems(&header, &xll, NOT_POSSIBLE);
    assert_eq!(found, vec!["no XLL form for erfi".to_string()]);
}

#[test]
fn every_list_entry_has_a_real_reason() {
    for (name, reason) in NOT_POSSIBLE {
        assert!(!reason.trim().is_empty(), "{name}: empty reason");
        assert!(
            !reason.to_lowercase().contains("not written yet"),
            "{name}: not a reason"
        );
    }
    let (header, xll) = load();
    let with = |extra: (&'static str, &'static str)| {
        let mut list = NOT_POSSIBLE.to_vec();
        list.push(extra);
        problems(&header, &xll, &list).len()
    };
    assert_eq!(with(("x", "Not written yet")), 1);
    assert_eq!(with(("x", " ")), 1);
}
