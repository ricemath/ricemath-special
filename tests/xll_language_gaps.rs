//! Requested XLL functions must have exports or precise coverage exceptions.
use std::{collections::BTreeSet, fs, path::Path};

const REQUESTED: &str = "bessel_ik_nu bessel_in bessel_ine bessel_j_zeros bessel_jn bessel_jy_nu bessel_kn bessel_kne bessel_yn bose_einstein bose_einstein_propagate bose_einstein_u bulk_stats_merge call_batch call_batch_stats cos_integral cos_integral_propagate cos_integral_u cos_integral_cin cosh_integral cosh_integral_propagate cosh_integral_u dirichlet_character_info dirichlet_character_value dirichlet_l erf_complex erfc_complex erfi_complex expint_ei expint_ei_propagate expint_ei_u expint_ei_scaled expint_ei_scaled_propagate expint_ei_scaled_u expint_ein expint_ein_propagate expint_ein_u faddeeva_w";

const SPECIAL_REQUESTED: &str = "fermi_dirac fermi_dirac_propagate fermi_dirac_u fermi_dirac_half fermi_dirac_minus_half fermi_dirac_three_halves fresnel fresnel_c fresnel_c_propagate fresnel_c_u fresnel_f fresnel_g fresnel_s fresnel_s_propagate fresnel_s_u function_arity function_count function_id function_name gram_point hardy_z hurwitz_zeta_complex hyp1f1 hyp1f1_u hyp1f1_regularized hyp2f1 hyp2f1_regularized hyperu hyperu_u lambert_w0 lambert_w0_u lambert_w0_branch lambert_w0_prime lambert_w0_prime_branch lambert_wm1 lambert_wm1_u lambert_wm1_branch lambert_wm1_prime lambert_wm1_prime_branch";

// Given the task's functions, when coverage is read, then each has an export or a technical reason.
#[test]
fn requested_functions_have_exports_or_technical_reasons() {
    check_requested(REQUESTED);
}

// Given part 2's 39 functions, when coverage is read, then all are accounted for and absent from gaps.
#[test]
fn requested_special_functions_have_exports_or_technical_reasons() {
    assert_eq!(SPECIAL_REQUESTED.split_whitespace().count(), 39);
    check_requested(SPECIAL_REQUESTED);
}

fn check_requested(requested: &str) {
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
    for name in requested.split_whitespace() {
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

// Given part 3's 38 functions, when coverage is read, then each has an export or a technical reason.
#[test]
fn requested_final_functions_have_exports_or_technical_reasons() {
    let names = "ln_hyp1f1 log_integral log_integral_propagate log_integral_u log_integral_offset log_integral_offset_propagate log_integral_offset_u logsumexp logsumexp_weighted polylog polylog_propagate polylog_u riemann_siegel_theta sin_cos_integral sin_integral sin_integral_propagate sin_integral_u sin_integral_si sinh_integral sinh_integral_propagate sinh_integral_u stieltjes_gamma summary_init summary_merge summary_values_get trig_integral_f trig_integral_g version voigt_profile voigt_profile_u voigt_profile_dgamma voigt_profile_dsigma voigt_profile_dx wright_omega wright_omega_u wright_omega_prime zeta_complex zeta_zero";
    assert_eq!(names.split_whitespace().count(), 38);
    check_requested(names);
}
