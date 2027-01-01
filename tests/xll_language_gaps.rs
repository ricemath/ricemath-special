//! Requested XLL functions must have exports or precise coverage exceptions.
use std::{collections::BTreeSet, fs, path::Path};

const REQUESTED: &str = "bessel_ik_nu bessel_in bessel_ine bessel_j_zeros bessel_jn bessel_jy_nu bessel_kn bessel_kne bessel_yn bose_einstein bose_einstein_propagate bose_einstein_u bulk_stats_merge call_batch call_batch_stats cos_integral cos_integral_propagate cos_integral_u cos_integral_cin cosh_integral cosh_integral_propagate cosh_integral_u dirichlet_character_info dirichlet_character_value dirichlet_l erf_complex erfc_complex erfi_complex expint_ei expint_ei_propagate expint_ei_u expint_ei_scaled expint_ei_scaled_propagate expint_ei_scaled_u expint_ein expint_ein_propagate expint_ein_u faddeeva_w";

// Given the task's functions, when coverage is read, then each has an export or a technical reason.
#[test]
fn requested_functions_have_exports_or_technical_reasons() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("excel-xll").is_dir() {
        println!("XLL sources absent from packaged crate; repository coverage skipped");
        return;
    }
    let plain = fs::read_to_string(root.join("excel-xll/src/udf_list.h")).unwrap();
    let measured = fs::read_to_string(root.join("excel-xll/src/udf_list_u.h")).unwrap();
    let docs = fs::read_to_string(root.join("docs/language-coverage.md")).unwrap();
    let gaps = fs::read_to_string(root.join("tools/language_gaps/excel-xll.txt")).unwrap();
    let gaps: BTreeSet<_> = gaps
        .lines()
        .filter(|s| !s.starts_with('#'))
        .flat_map(str::split_whitespace)
        .collect();
    for name in REQUESTED.split_whitespace() {
        let exported = if let Some(base) = name.strip_suffix("_u") {
            measured.contains(&format!("UDFU({base},"))
        } else {
            plain.contains(&format!("UDF({name},"))
        };
        let excepted = docs.lines().any(|line| {
            let fields: Vec<_> = line.split('|').map(str::trim).collect();
            fields.len() == 5
                && fields[1] == "excel-xll"
                && fields[2] == name
                && fields[3].len() > 30
        });
        assert!(
            exported || excepted,
            "{name}: no export or technical reason"
        );
        assert!(!gaps.contains(name), "{name}: still in language gaps");
    }
}
