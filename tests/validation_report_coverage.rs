//! Every function that has a section in `docs/pages/functions.md` is in
//! `docs/validation-report.json`, in `NOT_IN_REPORT` (with a reason) or, until the next part of
//! the work is done, in `NEXT_PART`. A name in `NEXT_PART` or `NOT_IN_REPORT` that is in the
//! report too is an error.

use std::collections::BTreeSet;

/// Functions with no reference rows, each with the reason. A function with an error outside its
/// tolerance goes here with the words "open fault" and the numbers.
const NOT_IN_REPORT: &[(&str, &str)] = &[];

/// Functions that this part of the work leaves out; the next part moves them into the report
/// or into `NOT_IN_REPORT`.
const NEXT_PART: &[&str] = &[
    "hyp1f1",
    "hyp1f1_regularized",
    "ln_hyp1f1",
    "hyperu",
    "hyp1f1_u",
    "hyperu_u",
    "hyp1f1_f32",
    "hyp1f1_regularized_f32",
    "ln_hyp1f1_f32",
    "hyperu_f32",
    "expint_ein",
    "expint_ei_scaled",
    "log_integral",
    "log_integral_offset",
    "spherical_bessel_j",
    "spherical_bessel_y",
    "bessel_j_nu_u",
    "bessel_y_nu_u",
    "bessel_i_nu_u",
    "bessel_k_nu_u",
    "bessel_i_nu_scaled_u",
    "bessel_k_nu_scaled_u",
    "lambert_w0",
    "lambert_wm1",
    "wright_omega",
    "lambert_w0_prime",
    "lambert_wm1_prime",
    "wright_omega_prime",
    "lambert_w0_branch",
    "lambert_wm1_branch",
    "lambert_w0_prime_branch",
    "lambert_wm1_prime_branch",
    "lambert_w0_u",
    "lambert_wm1_u",
    "wright_omega_u",
    "faddeeva_w",
    "voigt_profile",
    "voigt_profile_dx",
    "voigt_profile_dsigma",
    "voigt_profile_dgamma",
    "voigt_profile_u",
    "hyp2f1",
    "hyp2f1_regularized",
    "polylog",
    "fermi_dirac",
    "fermi_dirac_minus_half",
    "fermi_dirac_half",
    "fermi_dirac_three_halves",
    "fresnel_c",
    "fresnel_s",
    "fresnel",
    "fresnel_f",
    "fresnel_g",
    "sin_integral",
    "sin_integral_si",
    "sinh_integral",
    "sin_cos_integral",
    "trig_integral_f",
    "trig_integral_g",
    "chi2_cdf",
    "chi2_sf",
    "chi_square_quantile",
    "chi_square_quantile_upper",
    "gamma_dist_cdf",
    "gamma_dist_sf",
    "gamma_dist_quantile",
    "poisson_cdf",
    "poisson_sf",
    "student_t_sf",
    "student_t_ppf",
    "student_t_two_sided_quantile",
    "f_quantile",
    "f_quantile_upper",
    "binomial_sf",
    "neg_binomial_cdf",
    "zeta_complex",
    "hurwitz_zeta_complex",
    "riemann_siegel_theta",
    "hardy_z",
    "gram_point",
    "zeta_zero",
    "stieltjes_gamma",
    "dirichlet_l",
];

fn documented() -> Vec<String> {
    include_str!("../docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|l| l.trim().to_string())
        .collect()
}

fn reported() -> BTreeSet<String> {
    include_str!("../docs/validation-report.json")
        .lines()
        .filter_map(|l| l.split("\"function\": \"").nth(1))
        .filter_map(|l| l.split('"').next())
        .map(str::to_string)
        .collect()
}

#[test]
fn given_a_documented_function_when_checked_then_it_is_in_the_report_or_listed() {
    let report = reported();
    let not_in: BTreeSet<&str> = NOT_IN_REPORT.iter().map(|(n, _)| *n).collect();
    let next: BTreeSet<&str> = NEXT_PART.iter().copied().collect();
    let missing: Vec<String> = documented()
        .into_iter()
        .filter(|n| {
            !report.contains(n) && !not_in.contains(n.as_str()) && !next.contains(n.as_str())
        })
        .collect();
    assert!(
        missing.is_empty(),
        "documented, not in the report or a list: {missing:?}"
    );
}

#[test]
fn given_the_lists_when_checked_then_no_name_is_also_in_the_report() {
    let report = reported();
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !report.contains(*name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(!reason.trim().is_empty(), "{name} has no reason");
    }
    for name in NEXT_PART {
        assert!(
            !report.contains(*name),
            "{name} is in the report and in NEXT_PART"
        );
    }
}

#[test]
fn given_the_listed_functions_of_this_part_when_checked_then_each_is_in_the_report() {
    let report = reported();
    for name in [
        "airy",
        "airy_ai",
        "airy_ai_zeros",
        "airy_aie",
        "airy_aip",
        "airy_aip_zeros",
        "airy_aipe",
        "airy_bi",
        "airy_bi_zeros",
        "airy_bie",
        "airy_bip",
        "airy_bip_zeros",
        "airy_bipe",
        "airy_scaled",
        "bessel_i0",
        "bessel_i0e",
        "bessel_i1",
        "bessel_i1e",
        "bessel_i_fill",
        "bessel_ie_fill",
        "bessel_in",
        "bessel_ine",
        "bessel_j0",
        "bessel_j1",
        "bessel_j_fill",
        "bessel_jn",
        "bessel_k0",
        "bessel_k0e",
        "bessel_k1",
        "bessel_k1e",
        "bessel_k_fill",
        "bessel_ke_fill",
        "bessel_kn",
        "bessel_kne",
        "bessel_y0",
        "bessel_y1",
        "bessel_y_fill",
        "bessel_yn",
        "bessel_j_prime_zero",
        "bessel_j_zero",
        "bessel_j_zeros",
        "bessel_y_zero",
        "expint_ei",
        "erf_complex",
        "erfc_complex",
        "erfi_complex",
        "bose_einstein",
        "cosm1",
        "entr",
        "cos_integral",
        "cos_integral_cin",
        "cosh_integral",
    ] {
        assert!(report.contains(name), "{name} is not in the report");
    }
}

#[test]
fn given_the_readme_when_read_then_it_states_no_wrong_count_of_report_functions() {
    let readme = include_str!("../README.md");
    assert!(!readme.contains("covers 21 root functions"));
    assert!(reported().len() > 21);
}
