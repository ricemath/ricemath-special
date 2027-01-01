//! Checks the Perl measured-input layer from its sources: the plain path comes first, every Perl
//! function with measured inputs has a `_propagate` export in the C header, and the page has the required structure.
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file readable")
}

fn repository_sources_available() -> bool {
    if std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("perl")
        .is_dir()
    {
        true
    } else {
        eprintln!("Perl source checks require the repository checkout");
        false
    }
}

fn perl_functions(module: &str) -> Vec<String> {
    module
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("[ '"))
        .filter_map(|l| l.split('\'').next())
        .map(str::to_owned)
        .collect()
}

/// These plain-only functions have no propagation wrapper (see `%no_propagate` in the module).
fn has_no_uncertain_form(name: &str) -> bool {
    matches!(
        name,
        "cos_integral_cin"
            | "riemann_siegel_theta"
            | "sin_integral_si"
            | "stieltjes_gamma"
            | "trig_integral_f"
            | "trig_integral_g"
            | "voigt_profile"
            | "voigt_profile_dx"
            | "voigt_profile_dsigma"
            | "voigt_profile_dgamma"
            | "wright_omega"
            | "wright_omega_prime"
            | "zeta_zero"
            | "fresnel_f"
            | "fresnel_g"
            | "hardy_z"
            | "gram_point"
            | "lambert_w0"
            | "lambert_wm1"
            | "lambert_w0_prime"
            | "lambert_wm1_prime"
            | "lambert_w0_branch"
            | "lambert_wm1_branch"
            | "lambert_w0_prime_branch"
            | "lambert_wm1_prime_branch"
    ) || name.starts_with("airy")
        || name.starts_with("bessel")
        || name.starts_with("spherical_bessel")
}

// Given the Perl function table, when the C header is read, then every in-scope function has f64 and f32 propagate exports.
#[test]
fn every_perl_function_has_a_propagate_export() {
    if !repository_sources_available() {
        return;
    }
    let module = read("perl/lib/Math/RiceMath/Special.pm");
    let header = read("capi/include/ricemath_special_uncertain.h");
    let names = perl_functions(&module);
    assert!(names.len() >= 48, "table rows found: {}", names.len());
    // The hypergeometric and polylogarithm functions have no measured form; the Perl page says so.
    let plain_only = [
        "gamma_sign",
        "hyp1f1",
        "hyp1f1_regularized",
        "hyperu",
        "hyp2f1",
        "hyp2f1_regularized",
        "polylog",
        "fermi_dirac",
        "fermi_dirac_minus_half",
        "fermi_dirac_half",
        "fermi_dirac_three_halves",
        "bose_einstein",
    ];
    // The distribution functions have no measured form yet (docs/expansion/distribution-functions-rs.md).
    let plain_prefixes = [
        "chi2_",
        "chi_square_quantile",
        "poisson_",
        "student_t_",
        "gamma_dist_",
        "f_quantile",
        "binomial_sf",
        "neg_binomial_",
    ];
    // Plain-only entries must also agree with the header: a new wrapper needs measured coverage.
    for name in names.iter().filter(|n| has_no_uncertain_form(n)) {
        for suffix in ["", "_f32"] {
            let symbol = format!("rm_special_{name}_propagate{suffix}(");
            assert!(
                !header.contains(&symbol),
                "plain-only function has {symbol}"
            );
        }
    }
    for name in names.iter().filter(|n| {
        !plain_only.contains(&n.as_str())
            && !has_no_uncertain_form(n)
            && !plain_prefixes.iter().any(|p| n.starts_with(p))
    }) {
        for suffix in ["", "_f32"] {
            let symbol = format!("rm_special_{name}_propagate{suffix}(");
            assert!(header.contains(&symbol), "header lacks {symbol}");
        }
    }
}

// Given the public Perl sub, when its source is read, then the reference check precedes the record code.
#[test]
fn plain_path_is_checked_first() {
    if !repository_sources_available() {
        return;
    }
    let module = read("perl/lib/Math/RiceMath/Special.pm");
    let reference = module
        .find("if ( ref $argument )")
        .expect("reference check");
    let plain = module
        .find("$function //= Math::RiceMath::Special::FFI::instance()")
        .expect("plain call");
    assert!(
        reference < plain,
        "the reference check must come before the plain call"
    );
    assert!(module.contains("carp \"near_limit:"));
    assert!(module.contains("would lose its correlations"));
}

// Given docs/perl.md, when its structure is checked, then the plain call comes first and the notice sits by the section.
#[test]
fn perl_page_structure() {
    if !repository_sources_available() {
        return;
    }
    let page = read("docs/perl.md");
    let quick = page.find("## Quick start").expect("quick start");
    let measured = page.find("## Measured inputs").expect("measured section");
    assert!(quick < measured);
    let functions = page.find("## Functions").expect("functions section");
    let before = &page[..functions].to_lowercase();
    assert!(!before.contains("uncertain") && !before.contains("std_dev"));
    let section = &page[measured..];
    assert!(section.contains("| Plain call | Measured call |"));
    assert!(section.contains("does not change"));
    let notice = section
        .find("Notice: the library treats each measured input as independent")
        .expect("notice");
    let gradient = section.find("`g' C g`").expect("gradient usage");
    assert!(gradient > notice && gradient - notice < 400);
}
