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
    assert_eq!(
        ln_normal_quantile(-libm::log(2.0)).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        ln_normal_quantile(-libm::logf(2.0)).unwrap().to_bits(),
        0.0_f32.to_bits()
    );
}

// Given independently generated inverse fixtures, then small output errors stay within four ulps.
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
        let correctly_rounded = match row[function] {
            "erf_inv" => {
                p.abs() <= 0.01 || p.abs().to_bits() == 0.5_f64.to_bits() || p.abs() >= 0.999_999
            }
            "erfc_inv" => {
                p <= 1e-20
                    || [0.5_f64, 1.0, 1.5].map(f64::to_bits).contains(&p.to_bits())
                    || p > 1.999
            }
            _ => false,
        };
        let ulps = if correctly_rounded { 0 } else { 4 };
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= ulps,
            "{}({p}): {got} vs {expected}",
            row[function]
        );
    }
}

// Given logarithmic tail fixtures, then tail inverses remain accurate to four ulps.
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
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= if p <= -1.0 { 1 } else { 4 },
            "ln_normal_quantile({p}): {got} vs {expected}"
        );
    }
}

// Given single-precision oracle rows, then Newton trajectories stay within two ulps.
#[test]
fn inverse_fixture_accuracy_f32() {
    let mut lines = include_str!("fixtures/values_f32.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let col = |name| columns.iter().position(|c| *c == name).unwrap();
    for line in lines {
        let row: Vec<_> = line.split('\t').collect();
        if row[col("error")] != "-" {
            continue;
        }
        let p: f32 = row[col("a1")].parse().unwrap();
        let got = match row[col("function")] {
            "erf_inv" => erf_inv(p),
            "erfc_inv" => erfc_inv(p),
            _ => continue,
        }
        .unwrap();
        let expected: f32 = row[col("o")].parse().unwrap();
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= 2,
            "{}({p}): {got} vs {expected}",
            row[col("function")]
        );
    }
}

// Given f32 logarithmic tail fixtures, then extreme-tail slopes preserve oracle accuracy.
#[test]
fn logarithmic_tail_fixture_accuracy_f32() {
    for line in include_str!("data/normal_quantile_f32.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.first() != Some(&"ln_normal_quantile") || fields[2] != "-" {
            continue;
        }
        let p: f32 = fields[1].parse().unwrap();
        if p > -50.0 {
            continue;
        }
        let expected: f32 = fields[3].parse().unwrap();
        let got = ln_normal_quantile(p).unwrap();
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= 1,
            "ln_normal_quantile({p}): {got} vs {expected}"
        );
    }
}

// Given huge power-of-two log tails, the logarithmic Mills correction is below half an ulp.
// When inverted, then the nearest power-of-two root is accurate within four ulps.
#[test]
fn huge_log_tails_have_power_of_two_roots() {
    for exponent in [32, 64, 128, 256, 500] {
        let log_p = -libm::scalbn(1.0, 2 * exponent - 1);
        let expected = -libm::scalbn(1.0, exponent);
        let got = ln_normal_quantile(log_p).unwrap();
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= 4,
            "exponent {exponent}: {got} vs {expected}"
        );
    }
    for exponent in [16, 24, 32, 48, 63] {
        let log_p = -libm::scalbnf(1.0, 2 * exponent - 1);
        let expected = -libm::scalbnf(1.0, exponent);
        let got = ln_normal_quantile(log_p).unwrap();
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= 4,
            "exponent {exponent}: {got} vs {expected}"
        );
    }
}

// Given dyadic roots above 2^32, rounding x²/2 and the Mills correction move the root
// by less than half an ulp; nearby mantissas exercise both signs of Newton residuals.
#[test]
fn huge_dyadic_tail_roots() {
    for exponent in [32, 36, 40, 44, 48, 52] {
        let base = libm::scalbn(1.0, exponent);
        for offset in 1..128 {
            let expected = -base * (1.0 + f64::from(offset) / 128.0);
            let log_p = -(expected * expected) * 0.5;
            let got = ln_normal_quantile(log_p).unwrap();
            assert!(
                got.to_bits().abs_diff(expected.to_bits()) <= 8,
                "exponent {exponent}, offset {offset}: {got} vs {expected}"
            );
        }
    }
}

// Given these dyadic log tails, then the inverse is correctly rounded to the exact root.
#[test]
fn correctly_rounded_dyadic_tail_roots() {
    for exponent in [32, 36, 40, 44, 48, 52] {
        let base = libm::scalbn(1.0, exponent);
        for offset in [1, 4, 6, 9] {
            let expected = -f64::from_bits(base.to_bits() + offset);
            let log_p = -(expected * expected) * 0.5;
            assert_eq!(
                ln_normal_quantile(log_p).unwrap().to_bits(),
                expected.to_bits()
            );
        }
    }
}

// Given exact forward/inverse identities, then these representable arguments round trip bitwise.
#[test]
fn logarithmic_cdf_round_trip_bits() {
    for x in [
        -32.0_f64, -40.0, -50.0, -64.0, -80.0, -128.0, -256.0, -1024.0, -1e6,
    ] {
        let p = ricemath_special::erfcx::ln_normal_cdf(x).unwrap();
        assert_eq!(ln_normal_quantile(p).unwrap().to_bits(), x.to_bits());
    }
}

// Given huge log probabilities, the Mills correction is far below an ulp of sqrt(-2 ln p).
// When the first sample rounds above the root, then bracket fallback retains five-ulp accuracy.
#[test]
fn huge_log_tail_bracket_accuracy() {
    let base = libm::scalbn(1.0, 104).to_bits();
    for offset in [
        552_256_563_467_788,
        984_581_967_639_768,
        380_259_538_055_673,
        361_089_505_185_734,
        483_782_223_259_748,
        1_077_794_225_681_813,
        1_026_031_119_013_426,
        71_842_170_413_571,
        245_690_814_986_120,
        1_039_132_329_063_956,
        1_055_139_003_579_234,
        937_862_948_565_356,
        430_623_324_980_792,
        1_080_979_028_320_431,
        163_101_294_825_412,
        710_443_336_761_717,
    ] {
        let p = -f64::from_bits(base + offset);
        let expected = -libm::sqrt(-2.0 * p);
        let got = ln_normal_quantile(p).unwrap();
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= 5,
            "offset {offset}: {got} vs {expected}"
        );
    }
}
