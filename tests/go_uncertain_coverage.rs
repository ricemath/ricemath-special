//! Coverage test: each function of the C header that has a `_u` or `_propagate` form (the `_f32`
//! form counts with its f64 form) has a `U` or `Propagate` form in `go/`, or is in `EXEMPT` with a
//! reason. The test reads only the header and the Go sources; it keeps no state in a file.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Functions that cannot have a Go form, each with its reason. "Not written yet" is not a reason.
const REASON_0: &str =
    "Go\'s Bessel API takes integer orders; it cannot represent arbitrary real nu (go/bessel.go).";
const REASON_1: &str = "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library";

const EXEMPT: &[(&str, &str)] = &[
    ("besselinuscaledu", REASON_0),
    ("besselinuu", REASON_0),
    ("besseljnuu", REASON_0),
    ("besselknuscaledu", REASON_0),
    ("besselknuu", REASON_0),
    ("besselynuu", REASON_0),
    ("boseeinsteinpropagate", REASON_1),
    ("boseeinsteinu", REASON_1),
    ("coshintegralpropagate", REASON_1),
    ("coshintegralu", REASON_1),
    ("cosintegralpropagate", REASON_1),
    ("cosintegralu", REASON_1),
    ("expinteinpropagate", REASON_1),
    ("expinteinu", REASON_1),
    ("expinteipropagate", REASON_1),
    ("expinteiscaledpropagate", REASON_1),
    ("expinteiscaledu", REASON_1),
    ("expinteiu", REASON_1),
    ("expitpropagate", REASON_1),
    ("expitu", REASON_1),
    ("exprelpropagate", REASON_1),
    ("exprelu", REASON_1),
    ("fermidiracpropagate", REASON_1),
    ("fermidiracu", REASON_1),
    ("fresnelcpropagate", REASON_1),
    ("fresnelcu", REASON_1),
    ("fresnelspropagate", REASON_1),
    ("fresnelsu", REASON_1),
    ("hyp1f1u", REASON_1),
    ("hyperuu", REASON_1),
    ("log1pexppropagate", REASON_1),
    ("log1pexpu", REASON_1),
    ("logintegraloffsetpropagate", REASON_1),
    ("logintegraloffsetu", REASON_1),
    ("logintegralpropagate", REASON_1),
    ("logintegralu", REASON_1),
    ("logitpropagate", REASON_1),
    ("logitu", REASON_1),
    ("polylogpropagate", REASON_1),
    ("polylogu", REASON_1),
    ("sincpropagate", REASON_1),
    ("sincu", REASON_1),
    ("sinhintegralpropagate", REASON_1),
    ("sinhintegralu", REASON_1),
    ("sinintegralpropagate", REASON_1),
    ("sinintegralu", REASON_1),
    ("xlogypropagate", REASON_1),
    ("xlogyu", REASON_1),
];

/// Key of a form: lower case, no underscore, so `gamma_p_u` and `GammaPU` agree.
fn key(name: &str) -> String {
    name.chars()
        .filter(|c| *c != '_')
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Forms named in the C header, as keys such as `gammapu` and `gammappropagate`.
fn header_forms(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_special_") else {
            continue;
        };
        let Some(name) = rest.split('(').next() else {
            continue;
        };
        let name = name.strip_suffix("_f32").unwrap_or(name);
        if name.ends_with("_u") || name.ends_with("_propagate") {
            out.insert(key(name));
        }
    }
    out
}

/// Forms found in the Go sources: exported `func NameU(` and `func NamePropagate(`.
fn go_forms(dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for entry in fs::read_dir(dir).expect("read go/") {
        let path = entry.expect("entry").path();
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        if path.extension().is_none_or(|e| e != "go") || file.ends_with("_test.go") {
            continue;
        }
        for line in fs::read_to_string(&path).expect("read go file").lines() {
            let Some(rest) = line.strip_prefix("func ") else {
                continue;
            };
            let Some(name) = rest.split('(').next() else {
                continue;
            };
            if name.starts_with(|c: char| c.is_ascii_uppercase())
                && (name.ends_with('U') || name.ends_with("Propagate"))
            {
                out.insert(key(name));
            }
        }
    }
    out
}

/// Header forms with no Go form and no exemption, sorted.
fn missing(header: &BTreeSet<String>, go: &BTreeSet<String>) -> Vec<String> {
    let exempt: BTreeSet<String> = EXEMPT.iter().map(|(n, _)| key(n)).collect();
    header
        .iter()
        .filter(|f| !go.contains(*f) && !exempt.contains(*f))
        .cloned()
        .collect()
}

fn load() -> (BTreeSet<String>, BTreeSet<String>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join("capi/include/ricemath_special_uncertain.h"))
        .expect("read header");
    (header_forms(&text), go_forms(&root.join("go")))
}

#[test]
fn every_uncertainty_form_has_a_go_form_or_a_reason() {
    let (header, go) = load();
    assert!(
        header.len() >= 90,
        "header scan found too few forms: {}",
        header.len()
    );
    let miss = missing(&header, &go);
    assert!(miss.is_empty(), "no Go U or Propagate form for: {miss:?}");
}

#[test]
fn removing_one_form_fails_and_names_the_function() {
    let (header, mut go) = load();
    assert!(go.remove("gammapu"), "gammapu is a Go form");
    assert_eq!(missing(&header, &go), vec!["gammapu".to_string()]);
    let (_, mut go) = load();
    assert!(go.remove("erfpropagate"), "erfpropagate is a Go form");
    assert_eq!(missing(&header, &go), vec!["erfpropagate".to_string()]);
}

#[test]
fn every_exemption_has_a_real_reason() {
    let (header, go) = load();
    let mut seen = BTreeSet::new();
    for (name, reason) in EXEMPT {
        let form = key(name);
        assert!(header.contains(&form), "{name}: not a C uncertainty form");
        assert!(
            !go.contains(&form),
            "{name}: Go form makes exemption obsolete"
        );
        assert!(seen.insert(form), "{name}: duplicate exemption");
        let r = reason.trim().to_ascii_lowercase();
        assert!(!r.is_empty(), "{name}: empty reason");
        assert!(!r.contains("not written yet"), "{name}: not a reason");
    }
}

/// Given real-order C forms, when Go coverage runs, then only the six scalar U forms are exempt.
#[test]
fn real_order_exemptions_do_not_hide_other_bessel_forms() {
    let header = header_forms(
        "int32_t rm_special_bessel_j_nu_u(rm_measured nu);\n\
         int32_t rm_special_bessel_j_nu_u_f32(rm_measured_f32 nu);\n\
         int32_t rm_special_bessel_y_nu_u(rm_measured nu);\n\
         int32_t rm_special_bessel_i_nu_u(rm_measured nu);\n\
         int32_t rm_special_bessel_k_nu_u(rm_measured nu);\n\
         int32_t rm_special_bessel_i_nu_scaled_u(rm_measured nu);\n\
         int32_t rm_special_bessel_k_nu_scaled_u(rm_measured nu);\n\
         int32_t rm_special_bessel_j_nu_propagate(void);\n\
         int32_t rm_special_bessel_j0_u(rm_measured x);\n\
         int32_t rm_special_gamma_p_u(rm_measured a);",
    );
    assert_eq!(header.len(), 9, "f32 shares the f64 form");
    assert_eq!(
        missing(&header, &BTreeSet::new()),
        vec!["besselj0u", "besseljnupropagate", "gammapu"]
    );
}
