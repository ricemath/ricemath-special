//! Builds `capi/tests/measured.c` with `cc -std=c99` against the static library and runs it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../../tests/tool_present/mod.rs"]
mod tool_present;

type TestResult = Result<(), Box<dyn core::error::Error>>;

// Bessel and Airy have no uncertainty forms yet (docs/expansion/bessel-functions-rs.md).
// The hypergeometric and polylogarithm functions have no measured forms either.
// Lambert W, Wright omega, Faddeeva and Voigt: the C measured forms are a later task.
// The Fresnel, trig integral and Ei functions have plain C forms only for now.
const LATER: [&str; 27] = [
    "bessel_",
    "spherical_bessel_",
    "airy",
    "hyp1f1",
    "hyperu",
    "hyp2f1",
    "ln_hyp1f1",
    "polylog",
    "fermi_dirac",
    "bose_einstein",
    "lambert_",
    "wright_omega",
    "faddeeva_w",
    "erf_complex",
    "erfc_complex",
    "erfi_complex",
    "voigt_profile",
    "fresnel",
    "sin_integral",
    "cos_integral",
    "sinh_integral",
    "cosh_integral",
    "trig_integral_",
    "sin_cos_integral",
    "expint_ein",
    "expint_ei",
    "log_integral",
];
// The stable helpers (docs/expansion/stable-elementary-helpers-rs.md) have no uncertainty forms.
const STABLE: [&str; 21] = [
    "log1pexp",
    "log1mexp",
    "logaddexp",
    "logsubexp",
    "logit",
    "expit",
    "log_expit",
    "xlogy",
    "xlog1py",
    "entr",
    "rel_entr",
    "sinc",
    "sinc_pi",
    "cosm1",
    "exprel",
    "powm1",
    "sqrt1pm1",
    "log1pmx",
    "hypot3",
    "logsumexp",
    "logsumexp_weighted",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

// Given the reference rows, when the C99 program replays the measured calls in both precisions,
// then nominal bits, deviations, notes, errors, unchanged outputs and four threads all hold.
#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c99_measured_program_passes() -> TestResult {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-special-capi",
        ])
        .status()?;
    assert!(built.success(), "build of the static library");
    let root = root();
    let dir = std::env::temp_dir().join(format!("ricemath-measured-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let exe = dir.join("measured");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(root.join("capi/tests/measured.c"))
        .arg(root.join("target/debug/libricemath_special_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()?;
    assert!(status.success(), "compile of measured.c");
    let out = Command::new(&exe)
        .arg(root.join("tests/data/uncertain_reference.tsv"))
        .output()?;
    let text = String::from_utf8(out.stdout)?;
    let _ = fs::remove_dir_all(&dir);
    assert!(
        out.status.success() && text.trim_end() == "measured ok",
        "{text}"
    );
    Ok(())
}

const LATER: &[&str] = &[
    "bessel_",
    "spherical_bessel_",
    "airy",
    "lambert_",
    "wright_omega",
    "faddeeva_w",
    "erf_complex",
    "erfc_complex",
    "erfi_complex",
    "voigt_profile",
    "fresnel",
    "sin_integral",
    "cos_integral",
    "sinh_integral",
    "cosh_integral",
    "trig_integral_",
    "sin_cos_integral",
    "expint_ein",
    "expint_ei",
    "log_integral",
];

const STABLE: &[&str] = &[
    "log1pexp",
    "log1mexp",
    "logaddexp",
    "logsubexp",
    "logit",
    "expit",
    "log_expit",
    "xlogy",
    "xlog1py",
    "entr",
    "rel_entr",
    "sinc",
    "sinc_pi",
    "cosm1",
    "exprel",
    "powm1",
    "sqrt1pm1",
    "log1pmx",
    "hypot3",
    "logsumexp",
    "logsumexp_weighted",
];

const DISTRIBUTIONS: &[&str] = &[
    "chi2_",
    "chi_square_",
    "gamma_dist_",
    "poisson_",
    "student_t_sf",
    "student_t_ppf",
    "student_t_two_sided_quantile",
    "f_quantile",
    "binomial_sf",
    "neg_binomial_cdf",
];

// Given the header, when every scoped plain function is looked up, then both measured forms exist
// with the plain parameter order and the error detail last.
#[test]
fn every_scoped_function_has_both_measured_forms() -> TestResult {
    let root = root();
    let plain = fs::read_to_string(root.join("capi/include/ricemath_special.h"))?;
    let header = fs::read_to_string(root.join("capi/include/ricemath_special_uncertain.h"))?;
    let mut count = 0;
    for line in plain
        .lines()
        .filter(|l| l.starts_with("int32_t rm_special_") && l.contains("*out,"))
    {
        let name = line["int32_t rm_special_".len()..]
            .split('(')
            .next()
            .unwrap_or("");
        // The distribution functions (docs/expansion/distribution-functions-rs.md) have no uncertainty forms yet.
        if name.ends_with("_f32")
            || STABLE.contains(&name)
            || DISTRIBUTIONS.iter().any(|p| name.starts_with(p))
            || name == "gamma_sign"
            || LATER.iter().any(|p| name.starts_with(p))
        {
            continue;
        }
        for suffix in ["_u(", "_u_f32("] {
            let want = format!("int32_t rm_special_{name}{suffix}");
            let found = header
                .lines()
                .find(|l| l.starts_with(&want))
                .unwrap_or_else(|| panic!("missing {want}"));
            assert!(
                found.ends_with("rm_special_error_detail *detail);"),
                "{found}"
            );
            assert!(found.contains("_out"), "{found}");
        }
        count += 1;
    }
    assert_eq!(count, 47);
    Ok(())
}
