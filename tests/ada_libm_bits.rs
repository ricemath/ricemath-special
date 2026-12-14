//! Writes the bits of the `libm` crate for the Ada test `test_runner` to compare.
//! The inputs are the argument columns of the fixture file plus a few edge values.
//! The file is `target/ada/libm_bits.tsv`; nothing is typed by hand but the edge inputs.

use core::fmt::Write as _;
use std::collections::BTreeSet;
use std::fs;

/// A libm function of one argument.
type LibmFn = fn(f64) -> f64;

#[test]
fn write_libm_bits_for_ada() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/values.tsv");
    let text = fs::read_to_string(path).unwrap();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let header: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let cols: Vec<usize> = ["a1", "a2", "a3"]
        .iter()
        .map(|c| header.iter().position(|h| h == c).unwrap())
        .collect();
    let mut inputs: BTreeSet<u64> = BTreeSet::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        for &c in &cols {
            if f[c] != "-" {
                inputs.insert(f[c].parse::<f64>().unwrap().to_bits());
            }
        }
    }
    for v in [
        0.0,
        -0.0,
        1.0,
        -1.0,
        -2.0,
        0.5,
        1e-300,
        5e-324,
        700.0,
        710.0,
        -740.0,
        -746.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        inputs.insert(f64::to_bits(v));
    }
    let mut out = String::from("function\tx\ty\n");
    let fns: [(&str, LibmFn); 4] = [
        ("exp", libm::exp),
        ("log", libm::log),
        ("expm1", libm::expm1),
        ("log1p", libm::log1p),
    ];
    for bits in &inputs {
        let x = f64::from_bits(*bits);
        for (name, f) in fns {
            let y = f(x);
            let yb = if y.is_nan() {
                "nan".to_string()
            } else {
                format!("{:016x}", y.to_bits())
            };
            writeln!(out, "{name}\t{bits:016x}\t{yb}").unwrap();
        }
    }
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/ada");
    fs::create_dir_all(dir).unwrap();
    fs::write(format!("{dir}/libm_bits.tsv"), out).unwrap();
}
