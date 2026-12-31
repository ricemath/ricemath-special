//! Runnable README examples and checks of the public function index and search metadata.

use core::cell::RefCell;
use ricemath_special::Error;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

// The README examples print with `println!`. This macro keeps the text, so a test can compare it.
macro_rules! println {
    ($($arg:tt)*) => {{
        let text = format!($($arg)*);
        OUT.with(|out| {
            let mut out = out.borrow_mut();
            out.push_str(&text);
            out.push('\n');
        });
    }};
}

fn readme_block_1() -> Result<(), Error> {
    use ricemath_special::{Error, gamma, ln_gamma};
    fn main() -> Result<(), Error> {
        let value = gamma(4.5_f64)?;
        let log_value = ln_gamma(4.5_f64)?;
        println!("gamma(4.5) = {value}");
        println!("ln gamma(4.5) = {log_value}");
        Ok(())
    }
    main()
}

fn readme_block_2() -> Result<(), Error> {
    use ricemath_special::{Error, gamma};
    fn main() {
        match gamma(0.0_f64) {
            Ok(value) => println!("gamma(0) = {value}"),
            Err(Error::NoValue { reason }) => {
                println!("no value: {reason}");
            }
            Err(error) => println!("other error: {error}"),
        }
    }
    main();
    gamma(1.0_f64)?;
    Ok::<(), Error>(())
}

fn readme_block_3() -> Result<(), Error> {
    use ricemath_special::gamma;
    let value = gamma(5.0_f64)?;
    println!("gamma(5.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_4() -> Result<(), Error> {
    use ricemath_special::ln_gamma;
    let value = ln_gamma(1000.0_f64)?;
    println!("ln_gamma(1000.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_5() -> Result<(), Error> {
    use ricemath_special::gamma_sign;
    let value = gamma_sign(-0.5_f64)?;
    println!("gamma_sign(-0.5) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_6() -> Result<(), Error> {
    use ricemath_special::digamma;
    let value = digamma(1.0_f64)?;
    println!("digamma(1.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_7() -> Result<(), Error> {
    use ricemath_special::trigamma;
    let value = trigamma(1.0_f64)?;
    println!("trigamma(1.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_8() -> Result<(), Error> {
    use ricemath_special::beta;
    let value = beta(2.0_f64, 3.0_f64)?;
    println!("beta(2.0, 3.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_9() -> Result<(), Error> {
    use ricemath_special::ln_beta;
    let value = ln_beta(100.0_f64, 200.0_f64)?;
    println!("ln_beta(100.0, 200.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_10() -> Result<(), Error> {
    use ricemath_special::gamma_ratio;
    let value = gamma_ratio(100.5_f64, 100.0_f64)?;
    println!("gamma_ratio(100.5, 100.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_11() -> Result<(), Error> {
    use ricemath_special::pochhammer;
    let value = pochhammer(3.0_f64, 2.0_f64)?;
    println!("pochhammer(3.0, 2.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_12() -> Result<(), Error> {
    use ricemath_special::erf;
    let value = erf(0.5_f64)?;
    println!("erf(0.5) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_13() -> Result<(), Error> {
    use ricemath_special::erfc;
    let value = erfc(3.0_f64)?;
    println!("erfc(3.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_14() -> Result<(), Error> {
    use ricemath_special::erfcx;
    let value = erfcx(10.0_f64)?;
    println!("erfcx(10.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_15() -> Result<(), Error> {
    use ricemath_special::dawson;
    let value = dawson(1.0_f64)?;
    println!("dawson(1.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_16() -> Result<(), Error> {
    use ricemath_special::erf_inv;
    let value = erf_inv(0.5_f64)?;
    println!("erf_inv(0.5) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_17() -> Result<(), Error> {
    use ricemath_special::erfc_inv;
    let value = erfc_inv(0.5_f64)?;
    println!("erfc_inv(0.5) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_18() -> Result<(), Error> {
    use ricemath_special::gamma_p;
    let value = gamma_p(2.0_f64, 3.0_f64)?;
    println!("gamma_p(2.0, 3.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_19() -> Result<(), Error> {
    use ricemath_special::gamma_q;
    let value = gamma_q(2.5_f64, 4.0_f64)?;
    println!("gamma_q(2.5, 4.0) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_20() -> Result<(), Error> {
    use ricemath_special::gamma_p_inv;
    let value = gamma_p_inv(2.0_f64, 0.5_f64)?;
    println!("gamma_p_inv(2.0, 0.5) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_21() -> Result<(), Error> {
    use ricemath_special::gamma_q_inv;
    let value = gamma_q_inv(3.0_f64, 0.99_f64)?;
    println!("gamma_q_inv(3.0, 0.99) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_22() -> Result<(), Error> {
    use ricemath_special::beta_inc;
    let value = beta_inc(2.0_f64, 3.0_f64, 0.4_f64)?;
    println!("beta_inc(2.0, 3.0, 0.4) = {value}");
    Ok::<(), Error>(())
}

fn readme_block_23() -> Result<(), Error> {
    use ricemath_special::beta_inc_inv;
    let value = beta_inc_inv(2.0_f64, 3.0_f64, 0.5_f64)?;
    println!("beta_inc_inv(2.0, 3.0, 0.5) = {value}");
    Ok::<(), Error>(())
}

fn worked_example_1() -> Result<(), Error> {
    use ricemath_special::{Error, gamma_q};
    let probability = gamma_q(2.0_f64, 3.0_f64)?;
    println!("upper tail = {probability}");
    Ok::<(), Error>(())
}

fn worked_example_2() -> Result<(), Error> {
    use ricemath_special::{Error, erf};
    let probability = erf(0.5_f64)? / 2.0;
    println!("probability = {probability}");
    Ok::<(), Error>(())
}

fn worked_example_3() -> Result<(), Error> {
    use ricemath_special::{Error, beta_inc};
    let probability = beta_inc(2.0_f64, 3.0_f64, 0.4_f64)?;
    println!("probability = {probability}");
    Ok::<(), Error>(())
}

const EXAMPLES: [fn() -> Result<(), Error>; 23] = [
    readme_block_1,
    readme_block_2,
    readme_block_3,
    readme_block_4,
    readme_block_5,
    readme_block_6,
    readme_block_7,
    readme_block_8,
    readme_block_9,
    readme_block_10,
    readme_block_11,
    readme_block_12,
    readme_block_13,
    readme_block_14,
    readme_block_15,
    readme_block_16,
    readme_block_17,
    readme_block_18,
    readme_block_19,
    readme_block_20,
    readme_block_21,
    readme_block_22,
    readme_block_23,
];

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
        if export.starts_with("error::")
            || export.starts_with("float::")
            || export.starts_with("number::")
        {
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
    let index = readme
        .split_once("## Functions\n")
        .and_then(|(_, rest)| rest.split_once("\n### "))
        .map_or("", |(index, _)| index);
    let rows: Vec<_> = index
        .lines()
        .filter(|line| line.starts_with("- [`"))
        .collect();
    assert!(!index.contains("| Function |"));
    assert_eq!(rows.len(), names.len());
    for name in names {
        let prefix = format!("- [`{name}`](#{name}): returns ");
        let matching: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
        assert_eq!(matching.len(), 1, "index entry: {name}");
        assert!(matching.iter().all(|row| row.contains("; inputs ")));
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
            "## Install",
            "## Quick start",
            "## Functions",
            "## Errors",
            "## Number types",
            "## Accuracy",
            "## Numbers with an uncertainty",
            "## Sources",
            "## Release notes",
            "## Help",
        ]
    );
    // The uncertainty section comes last; tests/uncertainty_guide.rs runs its example.
    let plain_part = readme
        .split_once("## Numbers with an uncertainty")
        .map_or(readme, |(before, _)| before);
    let blocks: Vec<_> = plain_part.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), EXAMPLES.len());
    for (index, block) in blocks.iter().enumerate() {
        let number = index + 1;
        let (body, after) = block.split_once("```\n").expect("end of example");
        let ((), output) = after
            .strip_prefix('\n')
            .and_then(|rest| rest.strip_prefix("```text\n"))
            .map(|rest| ((), rest))
            .expect("printed result after the example");
        let (expected, _) = output.split_once("```").expect("end of printed result");
        let name = format!("fn readme_block_{number}()");
        let (_, tested) = include_str!("doc_examples.rs")
            .split_once(&name)
            .expect("tested copy");
        assert!(
            tested.starts_with(&format!(
                " -> Result<(), Error> {{\n{}",
                indent_example(body)
            )),
            "example {number} differs from its tested copy"
        );
        OUT.with(|out| out.borrow_mut().clear());
        EXAMPLES[index]().expect("example runs");
        let got = OUT.with(|out| out.borrow().clone());
        assert_eq!(got, expected, "printed result of example {number}");
    }
}

// Given worked examples, when the documentation examples run, then Rust output matches the page.
#[test]
fn worked_examples_run_and_match_printed_results() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/pages");
    if !folder.is_dir() {
        eprintln!("docs/pages is not present in this unpacked crate");
        return Ok(());
    }
    let path = folder.join("examples.md");
    let page = std::fs::read_to_string(path)?;
    let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
    assert!(
        blocks.len() >= 3,
        "worked examples need at least three Rust blocks"
    );
    let runners: [fn() -> Result<(), Error>; 3] =
        [worked_example_1, worked_example_2, worked_example_3];
    for (index, block) in blocks.iter().enumerate() {
        let (body, after) = block.split_once("```\n").ok_or("unclosed Rust block")?;
        let (expected, _) = after
            .split_once("```text\n")
            .and_then(|(_, output)| output.split_once("```"))
            .ok_or("missing printed result")?;
        let function = format!("fn worked_example_{}()", index + 1);
        let (_, tested) = include_str!("doc_examples.rs")
            .split_once(&function)
            .ok_or("missing tested example")?;
        assert!(
            tested.starts_with(&format!(
                " -> Result<(), Error> {{\n{}",
                indent_example(body)
            )),
            "worked example {} differs from tested code",
            index + 1
        );
        OUT.with(|out| out.borrow_mut().clear());
        runners[index]().expect("worked example runs");
        let got = OUT.with(|out| out.borrow().clone());
        assert_eq!(
            got,
            expected,
            "printed result of worked example {}",
            index + 1
        );
    }
    assert_eq!(blocks.len(), runners.len());
    let python_blocks: Vec<_> = page.split("```python\n").skip(1).collect();
    assert_eq!(python_blocks.len(), runners.len());
    for (index, block) in python_blocks.iter().enumerate() {
        let (body, after) = block.split_once("```\n").ok_or("unclosed Python block")?;
        let (expected, _) = after
            .split_once("```text\n")
            .and_then(|(_, output)| output.split_once("```"))
            .ok_or("missing printed result")?;
        let output = std::process::Command::new("python3")
            .arg("-c")
            .arg(body)
            .current_dir(root)
            .env("PYTHONPATH", root.join("python"))
            .env(
                "RICEMATH_SPECIAL_LIB",
                root.join("target/release/libricemath_special_capi.so"),
            )
            .output()?;
        assert!(
            output.status.success(),
            "Python worked example {} failed: {}",
            index + 1,
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8(output.stdout)?,
            expected,
            "Python printed result of worked example {}",
            index + 1
        );
    }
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
    for (text, limit) in [(package, 250), (metadata.as_str(), 350)] {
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
    for link in include_str!("../README.md")
        .split("](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/")
        .skip(1)
    {
        let (name, _) = link.split_once(')').ok_or("missing link end")?;
        // The uncertainty page has its own layout; tests/uncertainty_guide.rs runs its examples.
        if name == "numbers-with-an-uncertainty.md" {
            continue;
        }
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
            if target.starts_with("http") || target.starts_with('#') {
                continue;
            }
            let path = target.split('#').next().unwrap_or(target);
            assert!(base.join(path).exists(), "{}: {target}", file.display());
            checked += 1;
        }
    }
    assert!(checked > 20);
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    for link in include_str!("../README.md")
        .split("](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/")
        .skip(1)
    {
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
