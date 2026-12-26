//! Checks that README.md is a crate page for Rust users, without text about the repository work.

const README: &str = include_str!("../README.md");
const FUNCTIONS: &str = include_str!("../docs/pages/functions.md");

fn heading_line(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

// Given the README, when its first line is read, then it is the crate name only.
#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-special"));
}

// Given the README, when its start is read, then the Languages line and the plain description come before Install.
#[test]
fn languages_and_description_come_before_install() {
    let install = README.find("\n## Install\n").expect("## Install");
    let languages = README.find("**Languages:** ").expect("Languages line");
    let description = README
        .find("This library calculates special functions.")
        .expect("plain description");
    assert!(languages < description && description < install);
    assert!(
        README
            .lines()
            .nth(2)
            .is_some_and(|line| line.starts_with("**Languages:**"))
    );
}

// Given the README, when the headings are scanned, then the sections are in the agreed order.
#[test]
fn required_headings_are_in_order() {
    let names = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for name in names {
        let line = heading_line(name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(line > last, "{name} is out of order");
        last = line;
    }
    assert!(README.contains("cargo add ricemath-special"));
    assert!(README.contains("ricemath-special = \"0.1\""));
    assert!(heading_line("## Other languages").is_none());
}

// Given the README, when searched, then no repository-work text and no progress table remain.
#[test]
fn no_repository_work_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "not yet published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

// Given the README, when the release notes are read, then they have dates, and the footer is present.
#[test]
fn release_notes_and_footer() {
    let notes = README
        .split_once("## Release notes\n")
        .map(|(_, rest)| rest)
        .expect("release notes");
    assert!(notes.contains("0.1.2 (2026-12-14)"));
    assert!(notes.contains("0.1.1 (2026-12-08)"));
    assert!(notes.contains("0.1.0 (2026-12-08)"));
    assert!(notes.find("0.1.2").unwrap_or(0) < notes.find("0.1.1").unwrap_or(0));
    assert!(notes.find("0.1.1").unwrap_or(0) < notes.find("0.1.0").unwrap_or(0));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

// Given the README, when its links are read, then each link is absolute or inside the page.
#[test]
fn links_are_absolute_or_inside_the_page() {
    for part in README.split("](").skip(1) {
        let (target, _) = part.split_once(')').expect("end of link");
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "link {target:?}"
        );
    }
}

// Given the README, when each function is compared with functions.md, then its section has every field.
#[test]
fn each_function_has_a_full_section() {
    let mut count = 0;
    for part in FUNCTIONS.split("\n### ").skip(1) {
        let name = part.lines().next().expect("heading");
        // The Bessel functions live in `ricemath_special::bessel`; the README indexes root exports only.
        // The Airy functions live in `ricemath_special::airy` for the same reason.
        // The Lambert W and Wright omega functions live in `ricemath_special::lambert_w` for the same reason.
        // Kummer's function M lives in `ricemath_special::hyp1f1` (f64 only), so the README does not index it.
        // The Faddeeva function, the complex error functions and the Voigt profile live in `ricemath_special::faddeeva`.
        // The polylog, Fermi-Dirac and Bose-Einstein functions live in `ricemath_special::polylog` for the same reason.
        // The complex zeta, Hardy Z, zero and Dirichlet L functions live in `ricemath_special::zeta_complex`.
        if name.contains("bessel")
            || [
                "riemann_siegel_theta",
                "hardy_z",
                "gram_point",
                "zeta_zero",
                "stieltjes_gamma",
                "dirichlet_l",
            ]
            .contains(&name)
            || name.starts_with("polylog")
            || name.starts_with("fermi_dirac")
            || name.starts_with("bose_einstein")
            || name.starts_with("airy")
            || name.starts_with("lambert")
            || name.starts_with("wright")
            || name.starts_with("faddeeva")
            || name.starts_with("expint_ei")
            || name.starts_with("log_integral")
            || name.starts_with("hyp2f1")
            || name.ends_with("_complex")
            || name.starts_with("voigt")
            || name.contains("hyp1f1")
            || name.starts_with("hyperu")
            || name.starts_with("fresnel")
            || name.contains("integral")
            // The distribution functions live in `ricemath_special::distributions`.
            || DISTRIBUTION_NAMES.contains(&name)
        {
            continue;
        }
        let paragraph = part
            .split_once("**In plain words:** ")
            .and_then(|(_, rest)| rest.split_once("\n\n"))
            .map(|(text, _)| text)
            .expect("plain words");
        let header = format!("\n### `{name}`\n");
        let (_, section) = README.split_once(&header).expect("section");
        let section = section.split("\n### ").next().unwrap_or(section);
        let section = section.split("\n## ").next().unwrap_or(section);
        assert!(
            section.contains(&format!("- **In plain words:** {paragraph}\n")),
            "{name}"
        );
        for field in [
            "- **Call:**",
            "- **Inputs:**",
            "| Name | Type | Unit | Meaning | Limits |",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(section.contains(field), "{name}: {field}");
        }
        assert!(
            section.contains(&format!("pub fn {name}<T: Float>(")),
            "{name}: call"
        );
        assert!(
            README.contains(&format!("[`{name}`](#{name})")),
            "{name}: index link"
        );
        count += 1;
    }
    assert_eq!(count, 21);
}

const DISTRIBUTION_NAMES: [&str; 16] = [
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
];
