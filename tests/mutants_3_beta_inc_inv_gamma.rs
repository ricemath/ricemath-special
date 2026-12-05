//! Exact distributions and recurrence checks for inverse-beta and gamma mutations.
use ricemath_special::{Float, beta_inc_inv, gamma, gamma_sign, ln_gamma};

// Given endpoint probabilities including signed zero, when inverted, then bits are preserved.
#[test]
fn endpoint_bits() {
    for p in [-0.0_f64, 0.0, 1.0] {
        assert_eq!(beta_inc_inv(2.0, 3.0, p).unwrap().to_bits(), p.to_bits());
    }
    for p in [-0.0_f32, 0.0, 1.0] {
        assert_eq!(beta_inc_inv(2.0, 3.0, p).unwrap().to_bits(), p.to_bits());
    }
}

// Given subnormal positive inputs, when taking log gamma, then -ln(x) is finite and accurate.
#[test]
fn log_gamma_of_subnormal_inputs() {
    assert_eq!(
        ln_gamma(f64::EPSILON).unwrap().to_bits(),
        (-libm::log(f64::EPSILON)).to_bits()
    );
    assert_eq!(
        ln_gamma(f32::EPSILON).unwrap().to_bits(),
        (-libm::logf(f32::EPSILON)).to_bits()
    );
    for x in [f64::from_bits(1), f64::MIN_POSITIVE * 0.5] {
        assert!((ln_gamma(x).unwrap() + libm::log(x)).abs() <= f64::EPSILON * libm::log(x).abs());
    }
    for x in [f32::from_bits(1), f32::MIN_POSITIVE * 0.5] {
        assert!((ln_gamma(x).unwrap() + libm::logf(x)).abs() <= f32::EPSILON * libm::logf(x).abs());
    }
}

// Given negative half-integers whose gamma is subnormal, recurrence still fixes its sign and magnitude.
#[test]
fn reflected_subnormal_gamma_recurrence() {
    for x in [-170.5_f64, -171.5, -172.5, -173.5, -172.25, -172.75] {
        let g = gamma(x).unwrap();
        let previous = gamma(x + 1.0).unwrap();
        let from_log = libm::exp(ln_gamma(x).unwrap()) * gamma_sign(x).unwrap();
        assert!((g - from_log).abs() <= 2048.0 * f64::EPSILON * g.abs() + f64::from_bits(1));
        assert_eq!(gamma_sign(x).unwrap(), if g < 0.0 { -1.0 } else { 1.0 });
        assert!(
            (x * g - previous).abs()
                <= 2048.0 * f64::EPSILON * previous.abs() + x.abs() * f64::from_bits(1),
            "x={x} g={g} previous={previous}"
        );
    }
    for x in [-36.5_f32, -37.5, -36.25, -36.75] {
        let g = gamma(x).unwrap();
        let previous = gamma(x + 1.0).unwrap();
        let from_log = libm::expf(ln_gamma(x).unwrap()) * gamma_sign(x).unwrap();
        assert!((g - from_log).abs() <= 128.0 * f32::EPSILON * g.abs() + f32::from_bits(1));
        assert!(
            (x * g - previous).abs()
                <= 128.0 * f32::EPSILON * previous.abs() + x.abs() * f32::from_bits(1),
            "x={x} g={g} previous={previous}"
        );
    }
}

fn exact_polynomial_roots<T: Float>(a: f64, b: f64, numerators: &[i32]) {
    for &n in numerators {
        let x = f64::from(n) / 32.0;
        // These CDFs are polynomials (or sqrt(x)); all displayed arithmetic is exact.
        let (p, root) = if a.to_bits() == 0.5_f64.to_bits() {
            (x, x * x)
        } else if b.to_bits() == 1.0_f64.to_bits() {
            (x * x, x)
        } else if a.to_bits() == 1.0_f64.to_bits() {
            (x * (2.0 - x), x)
        } else {
            (x * x * (3.0 - 2.0 * x), x)
        };
        let result = beta_inc_inv(T::from_f64(a), T::from_f64(b), T::from_f64(p)).unwrap();
        assert_eq!(
            result.to_f64().to_bits(),
            root.to_bits(),
            "a={a} b={b} n={n}"
        );
    }
}

// Given exact polynomial CDF probabilities, inversion returns correctly rounded dyadic roots.
#[test]
fn polynomial_quantile_bits_f64() {
    exact_polynomial_roots::<f64>(2.0, 1.0, &[1, 2, 5, 9, 12, 15, 19, 31]);
    exact_polynomial_roots::<f64>(1.0, 2.0, &[2, 9, 12, 15, 18, 21, 25, 31]);
    exact_polynomial_roots::<f64>(2.0, 2.0, &[2, 3, 7, 11, 14, 18, 23, 31]);
    exact_polynomial_roots::<f64>(0.5, 1.0, &[1, 6, 13, 17, 21, 24, 27, 31]);
}

// Given the same exact CDFs in f32, inversion preserves the specified root bits.
#[test]
fn polynomial_quantile_bits_f32() {
    exact_polynomial_roots::<f32>(2.0, 1.0, &[1, 2, 3, 9, 12, 15, 19, 31]);
    exact_polynomial_roots::<f32>(1.0, 2.0, &[2, 4, 12, 15, 18, 21, 25, 31]);
    exact_polynomial_roots::<f32>(2.0, 2.0, &[2, 3, 7, 9, 14, 18, 23, 31]);
    exact_polynomial_roots::<f32>(0.5, 1.0, &[1, 6, 13, 17, 20, 26, 29, 31]);
}

// Given the zeros of log gamma, the near-one and near-two series retain exact zero bits.
#[test]
fn log_gamma_zero_bits() {
    assert_eq!(ln_gamma(1.0_f64).unwrap().to_bits(), (-0.0_f64).to_bits());
    assert_eq!(ln_gamma(2.0_f64).unwrap().to_bits(), 0.0_f64.to_bits());
    assert_eq!(ln_gamma(1.0_f32).unwrap().to_bits(), (-0.0_f32).to_bits());
    assert_eq!(ln_gamma(2.0_f32).unwrap().to_bits(), 0.0_f32.to_bits());
}

// Given reflected roots near one, quantiles must remain in the probability interval.
#[test]
fn reflected_quantiles_stay_in_domain() {
    for a in [1e12_f64, 1e14, 1e16] {
        let x = beta_inc_inv(a, 1.0, 0.5).unwrap();
        assert!(x <= 1.0 && x > 0.0, "a={a} x={x}");
    }
    for a in [1e6_f32, 1e7, 1e8] {
        let x = beta_inc_inv(a, 1.0, 0.5).unwrap();
        assert!(x <= 1.0 && x > 0.0, "a={a} x={x}");
    }
}

// Given sqrt(x) CDFs with subnormal dyadic roots, inversion must not stop at a normal clamp.
#[test]
fn square_root_cdf_subnormal_roots() {
    let p = libm::ldexp(1.0, -530);
    let root = libm::ldexp(1.0, -1060);
    assert!((beta_inc_inv(0.5, 1.0, p).unwrap() - root).abs() <= f64::from_bits(1));
    let p = libm::ldexpf(1.0, -70);
    let root = libm::ldexpf(1.0, -140);
    assert!((beta_inc_inv(0.5, 1.0, p).unwrap() - root).abs() <= f32::from_bits(1));
}

#[test]
fn oracle_quantile_bits() {
    let mut lines = include_str!("fixtures/values.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'));
    let cols: Vec<_> = lines.next().unwrap().split('\t').collect();
    let col = |name| cols.iter().position(|c| *c == name).unwrap();
    for line in lines {
        let row: Vec<_> = line.split('\t').collect();
        if row[col("function")] == "ln_gamma" && row[col("error")] == "-" {
            let x: f64 = row[col("a1")].parse().unwrap();
            if (1.99..2.01).contains(&x) && x.to_bits() != 2.0_f64.to_bits() {
                let expected: f64 = row[col("o")].parse().unwrap();
                assert!(ln_gamma(x).unwrap().to_bits().abs_diff(expected.to_bits()) <= 4);
            }
        }
        if row[col("function")] != "beta_inc_inv" || row[col("error")] != "-" {
            continue;
        }
        let a: f64 = row[col("a1")].parse().unwrap();
        let b: f64 = row[col("a2")].parse().unwrap();
        let p: f64 = row[col("a3")].parse().unwrap();
        let expected: f64 = row[col("o")].parse().unwrap();
        let got = beta_inc_inv(a, b, p).unwrap();
        let is = |x: f64, values: &[f64]| values.iter().any(|v| v.to_bits() == x.to_bits());
        let selected = (is(p, &[0.999_999]) && is(b, &[0.5, 1.0, 2.5]))
            || (is(p, &[0.9]) && is(b, &[0.5]) && is(a, &[0.5, 1.0, 2.5, 10.0, 100.0, 1000.0]))
            || (is(a, &[100.0]) && is(b, &[0.5]) && is(p, &[1e-10, 0.01, 0.3, 0.5]))
            || (is(a, &[10.0]) && is(b, &[2.5]) && is(p, &[1e-10, 0.01]))
            || (is(a, &[2.5]) && is(b, &[2.5]) && is(p, &[0.01, 0.3]))
            || (is(a, &[0.5, 1.0]) && is(b, &[2.5]) && is(p, &[0.3]))
            || (is(a, &[2.5, 100.0]) && is(b, &[0.001]) && is(p, &[0.01]))
            || (is(a, &[2.5]) && is(b, &[0.5]) && is(p, &[1e-100]))
            || (is(a, &[100.0]) && is(b, &[100.0]) && is(p, &[1e-100]))
            || (is(a, &[2.5]) && is(b, &[1.0]) && is(p, &[0.5]))
            || (is(a, &[10.0]) && is(b, &[10.0]) && is(p, &[0.5]))
            || (is(a, &[0.5]) && is(b, &[100.0]) && is(p, &[0.999_999]))
            || (is(a, &[1.0]) && is(b, &[10.0]) && is(p, &[0.9, 0.999_999]))
            || (is(a, &[1.0]) && is(b, &[0.5]) && is(p, &[0.01]))
            || (is(a, &[0.5, 1.0, 10.0, 100.0]) && is(b, &[1.0]) && is(p, &[0.9]))
            || (is(a, &[1.0]) && is(b, &[2.5]) && is(p, &[0.9]));
        if selected {
            assert_eq!(got.to_bits(), expected.to_bits(), "a={a} b={b} p={p}");
        }
    }
}
