//! Writes the bits of the `libm` crate for the Ada test `test_runner` to compare.
//! The inputs are the first three columns of the fixture file plus a few edge values.
//! The file is `target/ada/libm_bits.tsv`; nothing is typed by hand but the edge inputs.

mod common;

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;

#[test]
fn write_libm_bits_for_ada() {
    let t = common::Table::read_file("values.tsv");
    let mut inputs: BTreeSet<u64> = BTreeSet::new();
    for r in &t.rows {
        for c in ["a1", "a2", "a3"] {
            if let Some(v) = common::opt(&r[t.col(c)]) {
                inputs.insert(v.to_bits());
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
    let fns: [(&str, fn(f64) -> f64); 4] = [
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
