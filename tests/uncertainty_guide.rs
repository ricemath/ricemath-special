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

fn uncertain_example() -> Result<String, Box<dyn std::error::Error>> {
    let x = Measured::new(0.5_f64, 0.01)?;
    let result = erf_u(x)?;
    Ok(format!("{} +/- {}\n", result.value, result.std_dev))
}

fn warning_example() -> Result<String, Box<dyn std::error::Error>> {
    let p = Measured::new(0.995_f64, 0.01)?;
    let result = erf_inv_u(p)?;
    Ok(format!("{result}\n"))
}

// Given the plain example of the page, when it runs, then it prints the text of the page.
#[test]
fn plain_example_matches_the_page() {
    assert_eq!(plain_example().unwrap(), expected("plain"));
}

// Given the uncertain example, when it runs, then the value has the bits of the plain call and the output equals the page.
#[test]
fn uncertain_example_matches_the_page() {
    assert_eq!(uncertain_example().unwrap(), expected("uncertain"));
    let x = Measured::new(0.5_f64, 0.01).unwrap();
    assert_eq!(erf_u(x).unwrap().value.to_bits(), erf(0.5_f64).unwrap().to_bits());
}

// Given an input near its limit, when the uncertain call runs, then the full result carries a near_limit warning that names the input.
#[test]
fn warning_example_matches_the_page() {
    assert_eq!(warning_example().unwrap(), expected("warning"));
}
