//! Boundary and accuracy regressions for inverse error function mutations.

use ricemath_special::Error;
use ricemath_special::erf_inv::{erf_inv, erfc_inv, ln_normal_quantile, normal_quantile};

// Given finite domain endpoints, when inverted, then the error is NoValue.
#[test]
fn infinite_endpoints_have_the_exact_error_kind() {
    for p in [-1.0_f64, 1.0] {
        assert!(matches!(erf_inv(p), Err(Error::NoValue { .. })));
    }
    for p in [0.0_f64, 1.0] {
        assert!(matches!(normal_quantile(p), Err(Error::NoValue { .. })));
    }
}

// Given the median, when inverted, then the zero has the positive sign bit.
#[test]
fn median_has_positive_zero_bits() {
    assert_eq!(
        normal_quantile(0.5_f64).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        normal_quantile(0.5_f32).unwrap().to_bits(),
        0.0_f32.to_bits()
    );
    assert_eq!(erf_inv(-0.0_f64).unwrap().to_bits(), 0.0_f64.to_bits());
    assert_eq!(erfc_inv(1.0_f64).unwrap().to_bits(), 0.0_f64.to_bits());
    assert_eq!(ln_normal_quantile(-libm::log(2.0)).unwrap().to_bits(), 0.0_f64.to_bits());
    assert_eq!(ln_normal_quantile(-libm::logf(2.0)).unwrap().to_bits(), 0.0_f32.to_bits());
}

// Given independently generated inverse fixtures, then small output errors stay within eight ulps.
#[test]
fn inverse_fixture_accuracy() {
    let mut lines = include_str!("fixtures/values.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let col = |name| columns.iter().position(|c| *c == name).unwrap();
    let function = col("function");
    let argument = col("a1");
    let oracle = col("o");
    let error = col("error");
    for line in lines {
        let row: Vec<_> = line.split('\t').collect();
        if row[error] != "-" {
            continue;
        }
        let p: f64 = row[argument].parse().unwrap();
        let got = match row[function] {
            "erf_inv" => erf_inv(p),
            "erfc_inv" => erfc_inv(p),
            _ => continue,
        }
        .unwrap();
        let expected: f64 = row[oracle].parse().unwrap();
        println!("AUDIT {p} {} {}", got.to_bits().abs_diff(expected.to_bits()), expected);
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= 8,
            "{}({p}): {got} vs {expected}",
            row[function]
        );
    }
}

// Given logarithmic tail fixtures, then tail inverses remain accurate to eight ulps.
#[test]
fn logarithmic_tail_fixture_accuracy() {
    for line in include_str!("data/normal_quantile.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.first() != Some(&"ln_normal_quantile") || fields[2] != "-" {
            continue;
        }
        let p: f64 = fields[1].parse().unwrap();
        let expected: f64 = fields[3].parse().unwrap();
        let got = ln_normal_quantile(p).unwrap();
        println!("AUDIT {p} {} {}", got.to_bits().abs_diff(expected.to_bits()), expected);
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= 8,
            "ln_normal_quantile({p}): {got} vs {expected}"
        );
    }
}
