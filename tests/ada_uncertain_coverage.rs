//! Coverage of the Ada uncertainty forms. The C header `capi/include/ricemath_special_uncertain.h`
//! lists each function with a `_u` or `_propagate` form (the `_f32` form counts with its f64
//! form). Each such function must have a same-name `Measured` overload in
//! `ada/ricemath_special-uncertain.ads`, or be in `NOT_POSSIBLE` with a reason. The lists are read
//! from the two files at run time; no state file exists.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// Functions that cannot have an Ada form, each with its reason. Each name has no plain Ada
/// function to wrap.
const NOT_POSSIBLE: &[(&str, &str)] = &[
    (
        "bessel_i_nu",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "bessel_i_nu_scaled",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "bessel_j_nu",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "bessel_k_nu",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "bessel_k_nu_scaled",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "bessel_y_nu",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "bose_einstein",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "fermi_dirac",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "hyp1f1",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "hyperu",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "polylog",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "lambert_w0",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "lambert_wm1",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "voigt_profile",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
    ),
    (
        "wright_omega",
        "the Ada units hold no plain function of this name, so a Measured form has no nominal value to wrap; Ada has no port of the algorithm",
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

/// Names (lower case) of the functions declared in the Ada package with a `Measured` parameter.
fn ada_functions(text: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let mut open: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("function ") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            open = Some(name.to_lowercase());
        }
        if line.contains("Measured") && !line.starts_with("--") {
            if let Some(name) = &open {
                set.insert(name.clone());
            }
        }
        if line.ends_with(';') {
            open = None;
        }
    }
    set
}

/// The functions with no Ada form that are not in the list, and the list entries with a bad reason.
fn problems(
    header: &BTreeSet<String>,
    ada: &BTreeSet<String>,
    list: &[(&str, &str)],
) -> Vec<String> {
    let mut out = Vec::new();
    for name in header {
        if !ada.contains(name) && !list.iter().any(|(n, _)| n == name) {
            out.push(format!("no Ada form for {name}"));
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
    let ada =
        fs::read_to_string(root().join("ada/ricemath_special-uncertain.ads")).expect("Ada spec");
    (header_functions(&header), ada_functions(&ada))
}

#[test]
fn every_uncertainty_function_has_an_ada_form() {
    let (header, ada) = load();
    assert!(
        header.len() >= 40,
        "header read: {} functions",
        header.len()
    );
    let found = problems(&header, &ada, NOT_POSSIBLE);
    assert!(found.is_empty(), "Ada coverage gaps: {found:?}");
}

#[test]
fn a_removed_ada_form_fails_and_is_named() {
    let (header, mut ada) = load();
    assert!(ada.remove("erfi"), "erfi has an Ada form");
    let found = problems(&header, &ada, NOT_POSSIBLE);
    assert_eq!(found, vec!["no Ada form for erfi".to_string()]);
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
    let (header, ada) = load();
    let mut bad = NOT_POSSIBLE.to_vec();
    bad.push(("x", "Not written yet"));
    assert_eq!(problems(&header, &ada, &bad).len(), 1);
    let mut empty = NOT_POSSIBLE.to_vec();
    empty.push(("x", " "));
    assert_eq!(problems(&header, &ada, &empty).len(), 1);
}
