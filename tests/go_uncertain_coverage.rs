//! Coverage test: each function of the C header that has a `_u` or `_propagate` form (the `_f32`
//! form counts with its f64 form) has a `U` or `Propagate` form in `go/`, or is in `EXEMPT` with a
//! reason. The test reads only the header and the Go sources; it keeps no state in a file.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

<<<<<<< HEAD
/// Functions that cannot have a Go form, each with its reason. "Not written yet" is not a reason.
const EXEMPT: &[(&str, &str)] = &[
    (
        "besselinuscaledu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "besselinuu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "besseljnuu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "besselknuscaledu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "besselknuu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "besselynuu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "boseeinsteinpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "boseeinsteinu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "coshintegralpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "coshintegralu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "cosintegralpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "cosintegralu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "expinteinpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "expinteinu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "expinteipropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "expinteiscaledpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "expinteiscaledu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "expinteiu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "expitpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "expitu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "exprelpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "exprelu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "fermidiracpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "fermidiracu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "fresnelcpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "fresnelcu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "fresnelspropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "fresnelsu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "hyp1f1u",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "hyperuu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "log1pexppropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "log1pexpu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "logintegraloffsetpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "logintegraloffsetu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "logintegralpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "logintegralu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "logitpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "logitu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "polylogpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "polylogu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "sincpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "sincu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "sinhintegralpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "sinhintegralu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "sinintegralpropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "sinintegralu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "xlogypropagate",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
    (
        "xlogyu",
        "the pure-Go package has no Measured form for this function; a form needs a Go port of its derivative, and the package does not link the C library",
    ),
];
=======
/// Forms outside the Go API's domain, each with its reason. "Not written yet" is not a reason.
/// The Go Bessel API accepts integer orders only (`go/bessel.go`); casting a real order would
/// change the function. `docs/go.md` and `go/README.md` document the real-order exclusion.
const EXEMPT: &[(&str, &str)] = &[
    ("bessel_j_nu_u", INTEGER_ORDER_ONLY),
    ("bessel_y_nu_u", INTEGER_ORDER_ONLY),
    ("bessel_i_nu_u", INTEGER_ORDER_ONLY),
    ("bessel_k_nu_u", INTEGER_ORDER_ONLY),
    ("bessel_i_nu_scaled_u", INTEGER_ORDER_ONLY),
    ("bessel_k_nu_scaled_u", INTEGER_ORDER_ONLY),
];

const INTEGER_ORDER_ONLY: &str =
    "Go's Bessel API takes integer orders; it cannot represent arbitrary real nu (go/bessel.go).";
>>>>>>> 63b2ba3e3133c8a6215fe4d6cf31f9f83326955f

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
