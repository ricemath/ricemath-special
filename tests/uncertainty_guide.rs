//! Runs the Rust examples of docs/guide/numbers-with-an-uncertainty.md and compares their output with the page.

use ricemath_special::erf::erf_u;
use ricemath_special::erf_inv::erf_inv_u;
use ricemath_special::uncertain::Measured;
use ricemath_special::{Error, erf};

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

// Return the text block that follows the marker line `<!-- expected output of NAME -->`.
fn expected(name: &str) -> String {
    let marker = format!("<!-- expected output of {name} -->\n```text\n");
    let start = PAGE.find(&marker).expect("marker") + marker.len();
    let end = PAGE[start..].find("```").expect("end of block");
    PAGE[start..start + end].to_string()
}

fn plain_example() -> Result<String, Error> {
    let plain = erf(0.5_f64)?;
    Ok(format!("{plain}\n"))
}

fn uncertain_example() -> Result<String, Box<dyn core::error::Error>> {
    let x = Measured::new(0.5_f64, 0.01)?;
    let result = erf_u(x)?;
    Ok(format!("{} +/- {}\n", result.value, result.std_dev))
}

fn warning_example() -> Result<String, Box<dyn core::error::Error>> {
    let p = Measured::new(0.995_f64, 0.01)?;
    let result = erf_inv_u(p)?;
    Ok(format!("{result}\n"))
}

// Given the example of the page, when it runs, then the output equals the page and the uncertain value has the bits of the plain call.
#[test]
fn example_matches_the_page() {
    let both = format!(
        "{}{}",
        plain_example().unwrap(),
        uncertain_example().unwrap()
    );
    assert_eq!(both, expected("example"));
    let x = Measured::new(0.5_f64, 0.01).unwrap();
    assert_eq!(
        erf_u(x).unwrap().value.to_bits(),
        erf(0.5_f64).unwrap().to_bits()
    );
}

// Given an input near its limit, when the uncertain call runs, then the full result carries a near_limit warning that names the input.
#[test]
fn warning_example_matches_the_page() {
    assert_eq!(warning_example().unwrap(), expected("warning"));
}

const FUNCTIONS: &str = include_str!("../docs/pages/functions.md");
const README: &str = include_str!("../README.md");
const INDEX: &str = include_str!("../docs/guide/index.md");

// Given docs/pages/functions.md, when each function section is read, then it has the uncertain form line with limits, corners and jumps.
#[test]
fn every_function_names_its_uncertain_form() {
    let sections: Vec<&str> = FUNCTIONS.split("\n### ").skip(1).collect();
    assert!(sections.len() >= 74);
    for section in sections {
        let name = section.lines().next().unwrap();
        let line = section
            .lines()
            .find(|l| l.starts_with("**Uncertain form:**"))
            .unwrap_or_else(|| panic!("no uncertain form for {name}"));
        let in_scope = line.contains("**Limits that give a warning:**");
        assert!(
            (in_scope && line.contains("**Corners and jumps:**"))
                || line.contains("plain numbers only"),
            "{name}"
        );
    }
}

// Given README.md and the guide, when a reader looks for the plain call, then it comes before the uncertain call and the page says that nothing changes.
#[test]
fn plain_call_comes_first() {
    let quick = README.find("## Quick start").unwrap();
    let later = README.find("## Numbers with an uncertainty").unwrap();
    assert!(quick < later);
    assert!(!README[..later].to_lowercase().contains("uncertain"));
    let plain = PAGE.find("## Without uncertainty nothing changes").unwrap();
    let second = PAGE.match_indices("\n## ").nth(1).unwrap().0;
    assert_eq!(second + 1, plain, "second section");
    assert!(INDEX.contains("numbers-with-an-uncertainty.md"));
}
