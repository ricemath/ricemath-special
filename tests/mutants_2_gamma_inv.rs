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

// Given p = 2^-64 and shape 1/2, when inverted, then the root rounds to
// pi*p²/4: the next inverse-erf series term is far below half an ulp.
#[test]
fn tiny_half_shape_quantile_bits() {
    for (exponent, ulps) in [(32, 16), (56, 16), (64, 0), (216, 16), (232, 8), (368, 32), (400, 16)] {
        let p = libm::scalbn(1.0, -exponent);
        let expected = libm::scalbn(core::f64::consts::FRAC_PI_4, -2 * exponent);
        let got = gamma_p_inv(0.5, p).unwrap();
        assert!(got.to_bits().abs_diff(expected.to_bits()) <= ulps, "2^-{exponent}: {got} vs {expected}");
    }
}

#[test]
fn diagnose_small_roots() {
    let mut close = Vec::new();
    for exponent in 56..=500 {
        for a in [0.5, 1.0, 2.0] {
            if a == 2.0 && (exponent < 113 || exponent % 2 == 0) { continue; }
            let p = libm::scalbn(1.0, -exponent);
            let expected = if a == 0.5 {
                libm::scalbn(core::f64::consts::FRAC_PI_4, -2*exponent)
            } else if a == 1.0 { p } else { libm::scalbn(1.0, (1-exponent)/2) };
            let got = gamma_p_inv(a,p).unwrap();
            let ulps = got.to_bits().abs_diff(expected.to_bits());
            if ulps <= 2 { close.push((a,exponent,ulps)); }
        }
    }
    assert!(close.is_empty(), "{close:?}");
}
