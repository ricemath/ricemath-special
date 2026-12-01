//! Runnable README examples and checks of the public function index and search metadata.

use ricemath_special::Error;

// Given the README quick start, when called through the root API, then values and errors work.
#[test]
fn readme_block_1() -> Result<(), Error> {
    use ricemath_special::{Error, gamma, gamma_sign, ln_gamma};
    let value = gamma(4.5_f64)?;
    let log_magnitude = ln_gamma(4.5_f64)?;
    let sign = gamma_sign(4.5_f64)?;
    assert!(value > 0.0);
    assert!((value.ln() - log_magnitude).abs() <= 32.0 * f64::EPSILON);
    assert_eq!(sign, 1.0);
    assert!(matches!(gamma(0.0_f64), Err(Error::NoValue { .. })));
    assert!(gamma(4.5_f32)?.is_finite());
    Ok::<(), Error>(())
}

// Given root re-exports, when reading the index, then every function has one row with units.
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    let exports = root
        .lines()
        .filter_map(|line| line.strip_prefix("pub use "));
    let mut names = Vec::new();
    for export in exports {
        if export.starts_with("error::") || export.starts_with("float::") {
            continue;
        }
        let (_, functions) = export.split_once("::").unwrap_or_default();
        names.extend(
            functions
                .trim_end_matches(';')
                .trim_matches(['{', '}'])
                .split(',')
                .map(str::trim),
        );
    }
    let rows: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with("| `"))
        .collect();
    assert!(
        readme.contains(
            "| Function | Returns (dimensionless) | Main inputs (dimensionless) | Note |"
        )
    );
    assert_eq!(rows.len(), names.len());
    for name in names {
        let prefix = format!("| `{name}` |");
        let matching: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
        assert_eq!(matching.len(), 1, "index entry: {name}");
        assert!(matching.iter().all(|row| {
            row.split('|')
                .filter(|cell| !cell.trim().is_empty())
                .count()
                == 4
        }));
    }
}

// Given a README landing page, when scanned in order, then all applicable sections appear.
#[test]
fn readme_sections_and_example_stay_in_sync() {
    let readme = include_str!("../README.md");
    let headings: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## What you can compute",
            "## Install and compute the gamma function",
            "## Function index",
            "## Handle errors and choose a float type",
            "## Accuracy and validation",
            "## Citations and licence",
        ]
    );
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    for block in blocks {
        let (body, _) = block.split_once("```").unwrap_or_default();
        let mut indented = String::new();
        for line in body.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(include_str!("doc_examples.rs").contains(&indented));
        assert_eq!(body.lines().count(), 10);
    }
}

fn quoted_values<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    let prefix = format!("{key} = ");
    text.lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .unwrap_or_default()
        .split('"')
        .enumerate()
        .filter_map(|(i, part)| (i % 2 == 1).then_some(part))
        .collect()
}

// Given package and repository metadata, when inspected, then search fields meet their limits.
#[test]
fn metadata_meets_search_limits() -> Result<(), Box<dyn core::error::Error>> {
    let package = include_str!("../Cargo.toml");
    let metadata =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/metadata.toml"))?;
    for (text, limit) in [(package, 200), (metadata.as_str(), 350)] {
        let descriptions = quoted_values(text, "description");
        assert_eq!(descriptions.len(), 1);
        assert!(
            descriptions
                .iter()
                .all(|value| !value.is_empty() && value.len() <= limit)
        );
    }
    let keywords = quoted_values(package, "keywords");
    let topics = quoted_values(&metadata, "topics");
    assert!((1..=5).contains(&keywords.len()));
    assert!((1..=20).contains(&topics.len()));
    for word in keywords.iter().chain(&topics) {
        assert!(
            word.bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        );
    }
    let categories = quoted_values(package, "categories");
    assert!((1..=5).contains(&categories.len()));
    assert!(
        categories
            .iter()
            .all(|category| ["science", "mathematics", "no-std"].contains(category))
    );
    assert!((10..=20).contains(&quoted_values(&metadata, "search_phrases").len()));
    Ok(())
}

// Given the README guide links, when each page is opened, then its example is tested verbatim.
#[test]
fn guides_have_runnable_examples() -> Result<(), Box<dyn core::error::Error>> {
    let readme = include_str!("../README.md");
    let mut pages = 0;
    for link in readme.split("](docs/guide/").skip(1) {
        let (name, _) = link.split_once(')').ok_or("missing link end")?;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("docs/guide")
            .join(name);
        let page = std::fs::read_to_string(path)?;
        check_guide(&page, name);
        pages += 1;
    }
    assert!((4..=6).contains(&pages));
    Ok(())
}

fn check_guide(page: &str, name: &str) {
    for heading in [
        "## Check inputs",
        "## Handle errors",
        "## Interpret accuracy",
        "## Avoid pitfalls",
        "## Related",
    ] {
        assert!(page.contains(heading), "{name}: {heading}");
    }
    assert!(page.lines().count() <= 70, "{name}: length");
    assert!(page.contains("| Input | Unit | Valid range | Outside range |"));
    let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
    assert!(!blocks.is_empty(), "{name}: missing example");
    for (index, block) in blocks.iter().enumerate() {
        let (body, _) = block.split_once("```").expect("closed Rust block");
        let mut indented = String::new();
        for line in body.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        let test = format!(
            "fn {}_block_{}()",
            name.trim_end_matches(".md").replace('-', "_"),
            index + 1
        );
        let source = include_str!("doc_examples.rs");
        let (_, after_name) = source.split_once(&test).expect("named example test");
        assert!(
            after_name.starts_with(&format!(" -> Result<(), Error> {{\n{indented}}}")),
            "{name}: example drift"
        );
    }
}

// Given the guide inputs, when the root API runs, then values and edge behavior match.
#[test]
fn compute_beta_and_gamma_ratios_block_1() -> Result<(), Error> {
    use ricemath_special::{Error, beta, gamma_ratio, ln_beta, pochhammer};
    let (a, b) = (4.5_f64, 0.5_f64); // Both dimensionless and positive.
    println!("B({a}, {b})={}, ln B={}", beta(a, b)?, ln_beta(a, b)?);
    println!("Gamma(a)/Gamma(b)={}", gamma_ratio(a, b)?);
    let n = 0.5_f64; // Dimensionless real order, not restricted to integers.
    println!("({a})_{n}={}", pochhammer(a, n)?);
    assert_eq!(pochhammer(a, 0.0)?, 1.0);
    assert!(matches!(
        beta(0.0_f64, b),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    Ok::<(), Error>(())
}

// Given the guide inputs, when the root API runs, then values and edge behavior match.
#[test]
fn compute_error_functions_and_inverses_block_1() -> Result<(), Error> {
    use ricemath_special::{Error, dawson, erf, erf_inv, erfc, erfc_inv, erfcx};
    let x = 0.5_f64; // Dimensionless argument.
    let (p, q) = (erf(x)?, erfc(x)?);
    println!("x={x}, erf={p}, erfc={q}, erfcx={}", erfcx(x)?);
    println!(
        "Dawson={}, erf inverse={}, erfc inverse={}",
        dawson(x)?,
        erf_inv(p)?,
        erfc_inv(q)?
    );
    assert!(erf_inv(p)? > 0.0 && erfc_inv(q)? > 0.0);
    assert!(matches!(erf_inv(1.0_f64), Err(Error::NoValue { .. })));
    Ok::<(), Error>(())
}

// Given the guide inputs, when the root API runs, then values and edge behavior match.
#[test]
fn compute_gamma_and_derivatives_block_1() -> Result<(), Error> {
    use ricemath_special::{Error, digamma, gamma, gamma_sign, ln_gamma, trigamma};
    let x = -0.5_f64; // Dimensionless; not a pole.
    let value = gamma(x)?;
    let log_magnitude = ln_gamma(x)?;
    let sign = gamma_sign(x)?;
    println!("x={x}, gamma={value}, ln|gamma|={log_magnitude}, sign={sign}");
    println!("digamma={}, trigamma={}", digamma(x)?, trigamma(x)?);
    assert!(value < 0.0);
    assert_eq!(sign, -1.0);
    assert!(matches!(gamma(0.0_f64), Err(Error::NoValue { .. })));
    Ok::<(), Error>(())
}

// Given the guide inputs, when the root API runs, then values and edge behavior match.
#[test]
fn compute_incomplete_beta_and_inverse_block_1() -> Result<(), Error> {
    use ricemath_special::{Error, beta_inc, beta_inc_inv};
    let (a, b, x) = (0.5_f64, 0.5_f64, 0.5_f64); // All dimensionless.
    let p = beta_inc(a, b, x)?;
    let recovered = beta_inc_inv(a, b, p)?;
    println!("a={a}, b={b}, x={x}, I_x={p}, inverse={recovered}");
    assert!(recovered > 0.0 && recovered < 1.0);
    assert_eq!(beta_inc(a, b, 0.0)?, 0.0);
    assert_eq!(beta_inc_inv(a, b, 1.0)?, 1.0);
    assert!(matches!(
        beta_inc(a, b, -1.0),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    Ok::<(), Error>(())
}

// Given the guide inputs, when the root API runs, then values and edge behavior match.
#[test]
fn compute_incomplete_gamma_and_inverses_block_1() -> Result<(), Error> {
    use ricemath_special::{Error, gamma_p, gamma_p_inv, gamma_q, gamma_q_inv};
    let (a, x) = (0.5_f64, 1.0_f64); // Dimensionless shape and argument.
    let (p, q) = (gamma_p(a, x)?, gamma_q(a, x)?);
    println!("a={a}, x={x}, P={p}, Q={q}");
    println!(
        "x from P={}, x from Q={}",
        gamma_p_inv(a, p)?,
        gamma_q_inv(a, q)?
    );
    assert_eq!(gamma_p_inv(a, 0.0)?, 0.0);
    assert_eq!(gamma_q_inv(a, 1.0)?, 0.0);
    assert!(matches!(gamma_q_inv(a, 0.0), Err(Error::NoValue { .. })));
    Ok::<(), Error>(())
}
