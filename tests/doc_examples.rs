//! Runnable README examples and checks of the public function index and search metadata.

use core::fmt::Write;
use ricemath_special::Error;

const README: &str = include_str!("../README.md");
const GUIDE_PREFIX: &str = "](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/";

// Given the README, when each complete Rust example runs, then its printed output matches the next block.
#[test]
fn readme_examples_print_the_documented_output() -> Result<(), Box<dyn core::error::Error>> {
    let mut source = String::new();
    let mut expected = String::new();
    let mut calls = String::new();
    let mut count = 0;
    for (index, block) in README.split("```rust\n").skip(1).enumerate() {
        let (body, after) = block.split_once("```").ok_or("unclosed Rust example")?;
        let output = after
            .strip_prefix("\n\n```output\n")
            .ok_or("missing output block")?;
        let (output, _) = output.split_once("```").ok_or("unclosed output block")?;
        assert!(
            body.contains("fn main()"),
            "example {index} must be a complete program"
        );
        writeln!(
            source,
            "mod example_{index} {{\n{}\n}}",
            body.replace("fn main()", "pub fn main()")
        )?;
        writeln!(
            calls,
            "println!(\"Example {index}\"); example_{index}::main().expect(\"example succeeds\");"
        )?;
        writeln!(expected, "Example {index}")?;
        expected.push_str(output);
        count += 1;
    }
    assert!(count >= 23, "quick starts and all function examples");
    writeln!(source, "fn main() {{\n{calls}}}")?;
    let executable = std::env::current_exe()?;
    let profile = executable
        .ancestors()
        .find(|p| p.join("build").is_dir())
        .ok_or("cannot find Cargo profile directory")?;
    let mut libraries = Vec::new();
    collect_libraries(profile, &mut libraries)?;
    let library = libraries
        .iter()
        .filter(|p| {
            p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                n.starts_with("libricemath_special-") || n == "libricemath_special.rlib"
            })
        })
        .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
        .ok_or("cannot find the compiled crate")?;
    let directory = std::env::temp_dir().join(format!("ricemath-readme-{}", std::process::id()));
    std::fs::create_dir_all(&directory)?;
    let input = directory.join("examples.rs");
    let binary = directory.join(format!("examples{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&input, source)?;
    let mut command = std::process::Command::new("rustc");
    command
        .arg("--edition=2024")
        .arg(&input)
        .arg("--extern")
        .arg(format!("ricemath_special={}", library.display()))
        .arg("-o")
        .arg(&binary);
    let directories: std::collections::BTreeSet<_> =
        libraries.iter().filter_map(|p| p.parent()).collect();
    for path in directories {
        command
            .arg("-L")
            .arg(format!("dependency={}", path.display()));
    }
    let compiled = command.output()?;
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let actual = std::process::Command::new(&binary).output()?;
    assert!(
        actual.status.success(),
        "{}",
        String::from_utf8_lossy(&actual.stderr)
    );
    assert_eq!(String::from_utf8(actual.stdout)?, expected);
    Ok(())
}

fn collect_libraries(
    directory: &std::path::Path,
    paths: &mut Vec<std::path::PathBuf>,
) -> std::io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "rlib") {
            paths.push(path);
        } else if entry.file_type()?.is_dir() && entry.file_name() != "incremental" {
            collect_libraries(&path, paths)?;
        }
    }
    Ok(())
}

// Given public functions, when the README is scanned, then each has a complete section and the root index links to it.
#[test]
fn readme_documents_every_public_function() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let reference = std::fs::read_to_string(root.join("docs/pages/functions.md"))?;
    let mut functions = 0;
    for file in std::fs::read_dir(root.join("src"))? {
        let path = file?.path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let text = std::fs::read_to_string(path)?;
        for line in text.lines().filter_map(|line| line.strip_prefix("pub fn ")) {
            let (name, _) = line.split_once('<').ok_or("missing generic signature")?;
            let header = format!("### {name}\n");
            assert_eq!(README.matches(&header).count(), 1, "section for {name}");
            let (_, section) = README.split_once(&header).ok_or("missing section")?;
            let section = section
                .split("\n### ")
                .next()
                .unwrap_or(section)
                .split("\n## ")
                .next()
                .unwrap_or(section);
            for label in [
                "In plain words",
                "Call",
                "Inputs",
                "Result",
                "Errors",
                "Example",
                "Method",
            ] {
                assert!(
                    section.contains(&format!("**{label}:**")),
                    "{name}: {label}"
                );
            }
            assert!(
                section.contains("| Name | Type | Unit | Meaning | Limits |"),
                "{name}: inputs"
            );
            assert!(section.contains("```output\n"), "{name}: printed result");
            if let Some((_, shared)) = reference.split_once(&header) {
                let plain = shared
                    .split_once("**In plain words:** ")
                    .ok_or("reference paragraph")?
                    .1
                    .split("\n\n")
                    .next()
                    .ok_or("reference paragraph end")?;
                assert!(section.contains(plain), "{name}: shared words changed");
                assert!(
                    README.contains(&format!("| [`{name}`](#{name}) |")),
                    "{name}: linked index"
                );
            }
            functions += 1;
        }
    }
    assert!(functions >= 23);
    Ok(())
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

fn indent_example(body: &str) -> String {
    let mut indented = String::new();
    for line in body.lines() {
        indented.push_str("    ");
        indented.push_str(line);
        indented.push('\n');
    }
    indented
}

// Given README guide links, when opened, then sections and verbatim example tests exist.
#[test]
fn guides_have_runnable_examples() -> Result<(), Box<dyn core::error::Error>> {
    let mut pages = 0;
    for link in include_str!("../README.md").split(GUIDE_PREFIX).skip(1) {
        let (name, _) = link.split_once(')').ok_or("missing link end")?;
        let page = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("docs/guide")
                .join(name),
        )?;
        for section in [
            "Check inputs",
            "Handle errors",
            "Interpret accuracy",
            "Avoid pitfalls",
            "Related",
        ] {
            assert!(
                page.contains(&format!("## {section}\n")),
                "{name}: {section}"
            );
        }
        assert!(page.lines().count() <= 70, "{name}: length");
        assert!(page.contains("| Input | Unit | Valid range | Outside range |"));
        let mut blocks = 0;
        for block in page.split("```rust\n").skip(1) {
            blocks += 1;
            let (body, _) = block.split_once("```").ok_or("unclosed Rust block")?;
            let indented = indent_example(body);
            let test = format!(
                "fn {}_block_{blocks}()",
                name.trim_end_matches(".md").replace('-', "_")
            );
            let (_, after_name) = include_str!("doc_examples.rs")
                .split_once(&test)
                .ok_or("missing example test")?;
            assert!(
                after_name.starts_with(&format!(" -> Result<(), Error> {{\n{indented}}}")),
                "{name}: example drift"
            );
        }
        assert!(blocks > 0, "{name}: missing example");
        pages += 1;
    }
    assert!((4..=6).contains(&pages));
    Ok(())
}

// Given README and guide pages, when links are followed, then each target file exists and the index lists each page.
#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![(root.to_path_buf(), root.join("README.md"))];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "md") {
            files.push((root.join("docs/guide"), path));
        }
    }
    let mut checked = 0;
    for (base, file) in &files {
        let text = std::fs::read_to_string(file)?;
        for part in text.split("](").skip(1) {
            let (target, _) = part.split_once(')').ok_or("missing link end")?;
            if target.starts_with('#') {
                continue;
            }
            let repository = "https://github.com/ricemath/ricemath-special/blob/main/";
            let (base, path) = if let Some(local) = target.strip_prefix(repository) {
                (root, local)
            } else if target.starts_with("http") {
                continue;
            } else {
                (base.as_path(), target)
            };
            let path = path.split('#').next().unwrap_or(path);
            assert!(base.join(path).exists(), "{}: {target}", file.display());
            checked += 1;
        }
    }
    assert!(checked > 20);
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    for link in include_str!("../README.md").split(GUIDE_PREFIX).skip(1) {
        let (name, _) = link.split_once(')').ok_or("missing link end")?;
        assert!(index.contains(&format!("]({name})")), "index lacks {name}");
    }
    Ok(())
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
    assert!(matches!(beta(0.0_f64, b), Err(Error::InvalidInput { .. })));
    Ok::<(), Error>(())
}

#[test]
fn compute_error_functions_and_inverses_block_1() -> Result<(), Error> {
    use ricemath_special::{Error, dawson, erf, erf_inv, erfc, erfc_inv, erfcx};
    let x = 0.5_f64; // Dimensionless argument.
    let (p, q) = (erf(x)?, erfc(x)?);
    println!("x={x}, erf={p}, erfc={q}, erfcx={}", erfcx(x)?);
    let (xp, xq) = (erf_inv(p)?, erfc_inv(q)?);
    println!("Dawson={}, erf inverse={xp}, erfc inverse={xq}", dawson(x)?);
    assert!(xp > 0.0 && xq > 0.0);
    assert!(matches!(erf_inv(1.0_f64), Err(Error::NoValue { .. })));
    Ok::<(), Error>(())
}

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
        Err(Error::InvalidInput { .. })
    ));
    Ok::<(), Error>(())
}

#[test]
fn compute_incomplete_gamma_and_inverses_block_1() -> Result<(), Error> {
    use ricemath_special::{Error, gamma_p, gamma_p_inv, gamma_q, gamma_q_inv};
    let (a, x) = (0.5_f64, 1.0_f64); // Dimensionless shape and argument.
    let (p, q) = (gamma_p(a, x)?, gamma_q(a, x)?);
    println!("a={a}, x={x}, P={p}, Q={q}");
    let (xp, xq) = (gamma_p_inv(a, p)?, gamma_q_inv(a, q)?);
    println!("x from P={xp}, x from Q={xq}");
    assert_eq!(gamma_p_inv(a, 0.0)?, 0.0);
    assert_eq!(gamma_q_inv(a, 1.0)?, 0.0);
    assert!(matches!(gamma_q_inv(a, 0.0), Err(Error::NoValue { .. })));
    Ok::<(), Error>(())
}
