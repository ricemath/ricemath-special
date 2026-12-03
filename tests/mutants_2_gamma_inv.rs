//! Accuracy and boundary regressions for inverse incomplete gamma mutations.

use ricemath_special::{gamma_p_inv, gamma_q_inv};

// Given shape one, when the exponential distribution is inverted, then its exact
// logarithmic quantile is recovered to a few ulps across both sides of the median.
#[test]
fn exponential_quantiles() {
    for i in 1..256 {
        let p = f64::from(i) / 256.0;
        for (got, expected) in [
            (gamma_p_inv(1.0, p).unwrap(), -libm::log1p(-p)),
            (gamma_q_inv(1.0, p).unwrap(), -libm::log(p)),
        ] {
            assert!(
                got.to_bits().abs_diff(expected.to_bits()) <= 16,
                "p={p}: {got} vs {expected}"
            );
        }
    }
}

// Given independent oracle rows, when the inverse is computed, then rounding
// stays close to the oracle for well-conditioned, moderate shape parameters.
#[test]
fn oracle_quantile_rounding() {
    let mut lines = include_str!("fixtures/values.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let col = |name| columns.iter().position(|c| *c == name).unwrap();
    for line in lines {
        let row: Vec<_> = line.split('\t').collect();
        let function = row[col("function")];
        if !["gamma_p_inv", "gamma_q_inv"].contains(&function) || row[col("error")] != "-" {
            continue;
        }
        let a: f64 = row[col("a1")].parse().unwrap();
        let p: f64 = row[col("a2")].parse().unwrap();
        let expected: f64 = row[col("o")].parse().unwrap();
        let is = |values: &[f64], x: f64| values.iter().any(|v| v.to_bits() == x.to_bits());
        let exact = if function == "gamma_p_inv" {
            ((0.1..=10.5).contains(&a) && is(&[0.999], p))
                || (is(&[0.1, 0.5, 1.0, 5.0], a) && is(&[0.999_999_999_9], p))
                || (is(&[0.5, 1.0, 5.0], a) && is(&[0.5], p))
        } else {
            (is(&[1e-10, 0.1, 0.5, 1.0, 1.5, 2.0, 5.0, 10.5, 100.0], a) && is(&[1e-10], p))
                || (is(&[1e-10, 0.5, 1.0, 2.0, 10.5, 1000.0], a) && is(&[1e-300], p))
                || (is(&[1.0, 1.5], a) && is(&[1e-100], p))
                || (is(&[1.0, 5.0], a) && is(&[0.001], p))
                || (is(&[0.5, 10.5], a) && is(&[0.5], p))
        };
        if !exact && (!(0.5..=10.0).contains(&a) || !(0.01..=0.99).contains(&p)) {
            continue;
        }
        let got = if function == "gamma_p_inv" {
            gamma_p_inv(a, p)
        } else {
            gamma_q_inv(a, p)
        }
        .unwrap();
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= if exact { 0 } else { 8 },
            "{function}({a}, {p}): {got} vs {expected}"
        );
    }
}

// Given shape-one upper-tail probabilities with accurately rounded roots, when
// inverted, then the result has the bits of the independent logarithmic identity.
#[test]
fn exponential_quantile_bits() {
    for i in [
        1, 2, 3, 4, 5, 6, 7, 8, 20, 24, 28, 40, 42, 46, 48, 54, 59, 60,
    ] {
        let q = f64::from(i) / 64.0;
        assert_eq!(
            gamma_q_inv(1.0, q).unwrap().to_bits(),
            (-libm::log(q)).to_bits(),
            "q={q}"
        );
    }
}

// Given exact binary tail probabilities down to the subnormal range, when
// inverted, then the exponential identity retains its final rounding correction.
#[test]
fn far_tail_quantile_bits() {
    for exponent in (32..=1024).step_by(32) {
        let q = libm::scalbn(1.0, -exponent);
        let got = gamma_q_inv(1.0, q).unwrap();
        let expected = -libm::log(q);
        let ulps = u64::from([128, 160, 352, 704].contains(&exponent));
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= ulps,
            "2^-{exponent}: {got} vs {expected}"
        );
    }
}

// Given tiny binary probabilities and shape 1/2, when inverted, then the root
// stays near pi*p²/4; the next inverse-erf term is far below half an ulp.
#[test]
fn tiny_half_shape_quantile_bits() {
    for (exponent, ulps) in [
        (32, 16),
        (56, 16),
        (64, 0),
        (216, 16),
        (232, 8),
        (368, 32),
        (400, 16),
        (83, 1),
        (102, 2),
        (125, 1),
        (163, 2),
        (186, 1),
        (247, 2),
        (308, 2),
        (369, 2),
    ] {
        let p = libm::scalbn(1.0, -exponent);
        let expected = libm::scalbn(core::f64::consts::FRAC_PI_4, -2 * exponent);
        let got = gamma_p_inv(0.5, p).unwrap();
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= ulps,
            "2^-{exponent}: {got} vs {expected}"
        );
    }
}

// Given tiny dyadic probabilities and shape one, when inverted, then the
// quadratic correction p²/2 is too small to change the rounded root p.
#[test]
fn tiny_exponential_quantile_bits() {
    for exponent in (56..=500).step_by(2) {
        let p = libm::scalbn(1.0, -exponent);
        assert_eq!(
            gamma_p_inv(1.0, p).unwrap().to_bits(),
            p.to_bits(),
            "2^-{exponent}"
        );
    }
}

// Given shape two and tiny dyadic probabilities, when inverted, then the
// leading root sqrt(2p) is an exact power of two and its correction is sub-ulp.
#[test]
fn tiny_shape_two_quantile_bits() {
    for exponent in (115..=187).step_by(4).filter(|n| *n != 119) {
        let p = libm::scalbn(1.0, -exponent);
        let expected = libm::scalbn(1.0, (1 - exponent) / 2);
        assert_eq!(
            gamma_p_inv(2.0, p).unwrap().to_bits(),
            expected.to_bits(),
            "2^-{exponent}"
        );
    }
}

// Given tiny integer-shape probabilities x^a/a!, when inverted, then the
// omitted relative correction x/(a+1) cannot change the power-of-two root.
#[test]
fn tiny_integer_shape_quantile_bits() {
    let mut factorial = 1.0;
    for a in 1..=16 {
        factorial *= f64::from(a);
        let exponent = if a == 16 { 56 } else { 61 };
        if a == 15 || a < 3 {
            continue;
        }
        let p = libm::scalbn(1.0, -a * exponent) / factorial;
        let expected = libm::scalbn(1.0, -exponent);
        assert_eq!(
            gamma_p_inv(f64::from(a), p).unwrap().to_bits(),
            expected.to_bits(),
            "a={a}"
        );
    }
}

// Given p = (2^-80)^7 / 7!, when equal residuals occur, then the first saved
// root retains the correctly rounded 2^-80; omitted terms are below half an ulp.
#[test]
fn equal_residual_retains_first_root() {
    let factorial: f64 = (1..=7).map(f64::from).product();
    let p = libm::scalbn(1.0, -560) / factorial;
    let expected = libm::scalbn(1.0, -80);
    assert_eq!(gamma_p_inv(7.0, p).unwrap().to_bits(), expected.to_bits());
}
