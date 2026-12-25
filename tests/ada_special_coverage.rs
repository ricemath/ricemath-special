//! Coverage of the Ada folder for the Airy and Bessel functions. The C header
//! `capi/include/ricemath_special.h` declares each function. Each name of `REQUIRED` must be a
//! declared function (a name that starts with `Bessel_`, `Airy`, or `Spherical_Bessel_`) in a
//! `ada/ricemath_special-*.ads` file, or be in `OPEN` (the names that the Ada port does not have
//! yet; the list must get shorter, and a name that is in the folder must leave it). No state file
//! exists: the lists are read from the files at run time.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// The 33 C names (without the prefix `rm_special_`) that the Ada folder must have.
const REQUIRED: &[&str] = &[
    "airy", "airy_ai", "airy_ai_zeros", "airy_aie", "airy_aip", "airy_aip_zeros", "airy_aipe",
    "airy_bi", "airy_bi_zeros", "airy_bie", "airy_bip", "airy_bip_zeros", "airy_bipe",
    "bessel_i0", "bessel_i0e", "bessel_i1", "bessel_i1e", "bessel_i_fill", "bessel_ie_fill",
    "bessel_j0", "bessel_j1", "bessel_j_fill", "bessel_k0", "bessel_k0e", "bessel_k1",
    "bessel_k1e", "bessel_k_fill", "bessel_ke_fill", "bessel_y0", "bessel_y1", "bessel_y_fill",
    "spherical_bessel_j", "spherical_bessel_y",
];

/// Names of `REQUIRED` that are open: the Airy functions, the fill functions and the spherical
/// functions. Each needs the recurrence or the Airy kernels of `src/airy.rs` and `src/bessel.rs`
/// in Ada code.
const OPEN: &[&str] = &[
    "airy", "airy_ai", "airy_ai_zeros", "airy_aie", "airy_aip", "airy_aip_zeros", "airy_aipe",
    "airy_bi", "airy_bi_zeros", "airy_bie", "airy_bip", "airy_bip_zeros", "airy_bipe",
    "bessel_i_fill", "bessel_ie_fill", "bessel_j_fill", "bessel_k_fill", "bessel_ke_fill",
    "bessel_y_fill", "spherical_bessel_j", "spherical_bessel_y",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn header_names(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter_map(|w| w.strip_prefix("rm_special_"))
        .map(str::to_string)
        .collect()
}

/// Lower-case names of the functions declared in the Ada package specs.
fn ada_names() -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let dir = root().join("ada");
    for entry in fs::read_dir(dir).expect("ada folder") {
        let path = entry.expect("entry").path();
        let is_spec = path.extension().is_some_and(|e| e == "ads");
        if !is_spec {
            continue;
        }
        for line in fs::read_to_string(&path).expect("read spec").lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("function ").or_else(|| line.strip_prefix("procedure ")) {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                set.insert(name.to_lowercase());
            }
        }
    }
    set
}

/// The Ada names that a failing run lists: required, not open, not declared.
fn missing(header: &BTreeSet<String>, ada: &BTreeSet<String>, open: &[&str]) -> Vec<String> {
    REQUIRED
        .iter()
        .filter(|n| !header.contains(**n) || (!ada.contains(**n) && !open.contains(*n)))
        .map(|n| (*n).to_string())
        .collect()
}

#[test]
fn every_required_function_is_in_ada_or_open() {
    let header = header_names(
        &fs::read_to_string(root().join("capi/include/ricemath_special.h")).expect("header"),
    );
    let gone = missing(&header, &ada_names(), OPEN);
    assert!(gone.is_empty(), "not in the Ada folder and not open: {gone:?}");
}

#[test]
fn open_list_has_no_name_that_the_folder_has() {
    let ada = ada_names();
    let done: Vec<&&str> = OPEN.iter().filter(|n| ada.contains(**n)).collect();
    assert!(done.is_empty(), "remove from OPEN: {done:?}");
    for n in OPEN {
        assert!(REQUIRED.contains(n), "{n} is not in REQUIRED");
    }
}

#[test]
fn copy_without_a_function_fails_and_names_it() {
    let header = header_names(
        &fs::read_to_string(root().join("capi/include/ricemath_special.h")).expect("header"),
    );
    let mut ada = ada_names();
    assert!(ada.remove("bessel_j0"), "bessel_j0 is in the folder");
    let gone = missing(&header, &ada, OPEN);
    assert_eq!(gone, vec!["bessel_j0".to_string()]);
}
