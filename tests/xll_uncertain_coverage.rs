//! Coverage of the XLL uncertainty forms. The C header `capi/include/ricemath_special_uncertain.h`
//! lists each function with a `_u` or `_propagate` form (the `_f32` form counts with its f64
//! form). Each such function must have a `UDFU(name, ...)` line in
//! `excel-xll/src/udf_list_u.h` (the `_U` Excel form), or be in `NOT_POSSIBLE` with a reason. The lists are read
//! from the two files at run time; no state file exists.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

const NO_GENERATED_XLL_FORM: &str = "the XLL holds no plain Excel function of this name, so a _U form has no plain function to extend; the XLL list is generated from the plain list";

/// Functions that cannot have an XLL form, each with its reason.
const NOT_POSSIBLE: &[(&str, &str)] = &[
    ("bessel_i_nu", NO_GENERATED_XLL_FORM),
    ("bessel_i_nu_scaled", NO_GENERATED_XLL_FORM),
    ("bessel_j_nu", NO_GENERATED_XLL_FORM),
    ("bessel_k_nu", NO_GENERATED_XLL_FORM),
    ("bessel_k_nu_scaled", NO_GENERATED_XLL_FORM),
    ("bessel_y_nu", NO_GENERATED_XLL_FORM),
    ("expit", NO_GENERATED_XLL_FORM),
    ("exprel", NO_GENERATED_XLL_FORM),
    ("log1pexp", NO_GENERATED_XLL_FORM),
    ("log_integral", NO_GENERATED_XLL_FORM),
    ("log_integral_offset", NO_GENERATED_XLL_FORM),
    ("logit", NO_GENERATED_XLL_FORM),
    ("polylog", NO_GENERATED_XLL_FORM),
    ("sinc", NO_GENERATED_XLL_FORM),
    ("sinh_integral", NO_GENERATED_XLL_FORM),
    ("sin_integral", NO_GENERATED_XLL_FORM),
    ("voigt_profile", NO_GENERATED_XLL_FORM),
    ("wright_omega", NO_GENERATED_XLL_FORM),
    ("xlogy", NO_GENERATED_XLL_FORM),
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
    if !root().join("excel-xll").is_dir() {
        println!("XLL coverage skipped in packaged crate");
        return;
    }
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
    if !root().join("excel-xll").is_dir() {
        println!("XLL coverage skipped in packaged crate");
        return;
    }
    let (header, mut xll) = load();
    assert!(xll.remove("erfi"), "erfi has an XLL form");
    let found = problems(&header, &xll, NOT_POSSIBLE);
    assert_eq!(found, vec!["no XLL form for erfi".to_string()]);
}

#[test]
fn every_list_entry_has_a_real_reason() {
    if !root().join("excel-xll").is_dir() {
        println!("XLL coverage skipped in packaged crate");
        return;
    }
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

#[test]
fn assigned_special_functions_have_scalar_and_measured_exports() {
    // Given the source checkout, every supported special call has exactly one export.
    let path = root().join("excel-xll/src/udf_list.h");
    if !path.exists() {
        println!("XLL source inventory skipped in packaged crate");
        return;
    }
    let text = fs::read_to_string(path).expect("XLL scalar list");
    let names = [
        "fermi_dirac",
        "fermi_dirac_half",
        "fermi_dirac_minus_half",
        "fermi_dirac_three_halves",
        "fresnel_c",
        "fresnel_s",
        "fresnel_f",
        "fresnel_g",
        "gram_point",
        "hardy_z",
        "hyp1f1",
        "hyp1f1_regularized",
        "hyp2f1",
        "hyp2f1_regularized",
        "hyperu",
        "lambert_w0",
        "lambert_w0_branch",
        "lambert_w0_prime",
        "lambert_w0_prime_branch",
        "lambert_wm1",
        "lambert_wm1_branch",
        "lambert_wm1_prime",
        "lambert_wm1_prime_branch",
    ];
    for name in names {
        assert_eq!(text.matches(&format!("UDF({name},")).count(), 1, "{name}");
    }
    let text =
        fs::read_to_string(root().join("excel-xll/src/udf_list_u.h")).expect("XLL measured list");
    for name in [
        "fermi_dirac",
        "fresnel_c",
        "fresnel_s",
        "hyp1f1",
        "hyperu",
        "lambert_w0",
        "lambert_wm1",
    ] {
        assert_eq!(
            text.matches(&format!("UDFU({name},")).count(),
            1,
            "{name}_u"
        );
    }
}

#[test]
fn final_special_functions_have_scalar_and_measured_exports() {
    // Given the checkout, when the final scalar and measured lists are read, each supported name occurs once.
    let path = root().join("excel-xll/src/udf_list.h");
    if !path.exists() {
        println!("XLL source inventory skipped in packaged crate");
        return;
    }
    let text = fs::read_to_string(path).expect("XLL scalar list");
    for name in ["ln_hyp1f1", "log_integral", "log_integral_offset", "polylog",
        "riemann_siegel_theta", "sin_integral", "sin_integral_si", "sinh_integral",
        "stieltjes_gamma", "trig_integral_f", "trig_integral_g", "voigt_profile",
        "voigt_profile_dgamma", "voigt_profile_dsigma", "voigt_profile_dx",
        "wright_omega", "wright_omega_prime", "zeta_zero"] {
        assert_eq!(text.matches(&format!("UDF({name},")).count(), 1, "{name}");
    }
    let text = fs::read_to_string(root().join("excel-xll/src/udf_list_u.h")).expect("XLL measured list");
    for name in ["log_integral", "log_integral_offset", "polylog", "sin_integral",
        "sinh_integral", "voigt_profile", "wright_omega"] {
        assert_eq!(text.matches(&format!("UDFU({name},")).count(), 1, "{name}_u");
    }
}
