//! Observable boundaries for incomplete beta, inverse error functions and polygamma.

use ricemath_special::Error;
use ricemath_special::erf_inv::{erf_inv, erfc_inv, normal_quantile};
use ricemath_special::polygamma::{digamma, dilog, polygamma, trigamma};

// Given inverse endpoints, when evaluated, then infinite limits retain their error kind.
#[test]
fn inverse_endpoints_and_signed_zero() {
    for p in [-1.0_f32, 1.0] {
        assert!(matches!(erf_inv(p), Err(Error::NoValue { .. })));
    }
    for p in [0.0_f32, 1.0] {
        assert!(matches!(normal_quantile(p), Err(Error::NoValue { .. })));
    }
    assert_eq!(erf_inv(-0.0_f32).unwrap().to_bits(), 0.0_f32.to_bits());
    assert_eq!(erfc_inv(1.0_f32).unwrap().to_bits(), 0.0_f32.to_bits());
}

// Given a pole, when any polygamma order is evaluated, then it is not a domain error.
#[test]
fn polygamma_zero_is_a_pole() {
    for x in [-0.0_f64, 0.0] {
        assert!(matches!(digamma(x), Err(Error::NoValue { .. })));
        assert!(matches!(trigamma(x), Err(Error::NoValue { .. })));
        assert!(matches!(polygamma(2, x), Err(Error::NoValue { .. })));
    }
}

// Given Li_2(-1), when evaluated, then the alternating square sum is -pi²/12.
#[test]
fn dilogarithm_at_minus_one() {
    let expected = -core::f64::consts::PI * core::f64::consts::PI / 12.0;
    let got = dilog(-1.0_f64).unwrap();
    assert!((got - expected).abs() <= 2.0 * f64::EPSILON);
}

// Given independent oracle rows, when evaluated, then recurrence and summation retain ulp accuracy.
#[test]
fn polygamma_and_zeta_oracle_rounding() {
    for line in include_str!("data/polygamma_n.tsv").lines() {
        let row: Vec<_> = line.split_whitespace().collect();
        if row.first() != Some(&"polygamma") || row[7] != "-" {
            continue;
        }
        let n = row[1].parse().unwrap();
        let x: f64 = row[2].parse().unwrap();
        let expected: f64 = row[3].parse().unwrap();
        let got = polygamma(n, x).unwrap();
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= 8,
            "n={n}, x={x}: {got} vs {expected}"
        );
    }
    for line in include_str!("data/zeta.tsv").lines() {
        let row: Vec<_> = line.split_whitespace().collect();
        if row.first() != Some(&"zeta") || row[3] != "-" {
            continue;
        }
        let s: f64 = row[1].parse().unwrap();
        if s < 0.0 {
            continue;
        }
        let expected: f64 = row[4].parse().unwrap();
        let got = ricemath_special::polygamma::zeta(s).unwrap();
        assert!(
            got.to_bits().abs_diff(expected.to_bits()) <= 8,
            "s={s}: {got} vs {expected}"
        );
    }
}

// Given integer power sums bounded with integer arithmetic, when evaluated at the shift
// boundary, then polygamma agrees with the uniquely rounded independent sum.
#[test]
fn polygamma_at_exact_shift_boundary() {
    for (n, end) in [(10_u32, 2048_u128)] {
        let start = u128::from(10 + n);
        let factorial: u128 = (1..=u128::from(n)).product();
        let numerator = factorial << 96;
        let mut lower = 0_u128;
        for k in start..end {
            lower += numerator / k.pow(n + 1);
        }
        // Each integer division loses less than one scaled unit; the remaining
        // decreasing positive series is bounded above by its integral from end-1.
        let tail_denominator = u128::from(n) * (end - 1).pow(n);
        let upper = lower + (end - start) + numerator.div_ceil(tail_denominator);
        let lo = libm::scalbn(lower.to_string().parse::<f64>().unwrap(), -96);
        let hi = libm::scalbn(upper.to_string().parse::<f64>().unwrap(), -96);
        assert_eq!(lo.to_bits(), hi.to_bits(), "oracle interval for n={n}");
        let got = polygamma(n, f64::from(10 + n)).unwrap();
        assert_eq!(got.to_bits(), (-lo).to_bits(), "n={n}");
    }
}

// Given a negative epsilon beside zero, when zeta is evaluated, then it lies above zeta(0).
#[test]
fn zeta_at_negative_epsilon() {
    assert!(ricemath_special::polygamma::zeta(-f64::EPSILON).unwrap() > -0.5);
    assert!(ricemath_special::polygamma::zeta(-f32::EPSILON).unwrap() > -0.5);
}

// Given a positive power sum at its shift boundary, then integer bounds fix its rounding.
#[test]
fn hurwitz_at_exact_shift_boundary() {
    for (n, end) in [(10_u32, 2048_u128)] {
        let start = u128::from(11 + n);
        let numerator = 1_u128 << 120;
        let mut lower = 0_u128;
        for k in start..end {
            lower += numerator / k.pow(n + 1);
        }
        let upper = lower + (end - start) + numerator.div_ceil(u128::from(n) * (end - 1).pow(n));
        let lo = libm::scalbn(lower.to_string().parse::<f64>().unwrap(), -120);
        let hi = libm::scalbn(upper.to_string().parse::<f64>().unwrap(), -120);
        assert_eq!(lo.to_bits(), hi.to_bits(), "oracle interval n={n}");
        let got =
            ricemath_special::polygamma::hurwitz_zeta(f64::from(n + 1), f64::from(n + 11)).unwrap();
        assert_eq!(got.to_bits(), lo.to_bits(), "n={n}");
    }
}

// Given negative half-integers, when evaluated, then the exact reflection values hold.
#[test]
fn negative_half_integer_reflections() {
    let pi2 = core::f64::consts::PI * core::f64::consts::PI;
    assert!((trigamma(-0.5_f64).unwrap() - (pi2 / 2.0 + 4.0)).abs() < 16.0 * f64::EPSILON * pi2);
    let expected_difference = 2.0;
    assert!(
        (digamma(-0.5_f64).unwrap() - digamma(0.5_f64).unwrap() - expected_difference).abs()
            < 8.0 * f64::EPSILON
    );
}

// Given a subnormal degree at the exact switch, then the underflowed first beta shape is named.
#[test]
fn student_t_at_subnormal_switch() {
    let df = f64::from_bits(1);
    let t = libm::sqrt(df);
    assert!(matches!(
        ricemath_special::incomplete_beta::student_t_cdf(df, t),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}

// Given oracle rows at negative arguments, then reflection preserves their rounded bits.
#[test]
fn reflection_oracle_bits() {
    for line in include_str!("fixtures/values.tsv").lines() {
        let row: Vec<_> = line.split_whitespace().collect();
        if row.len() != 12 || row[4] != "-" {
            continue;
        }
        let got = match (row[0], row[1]) {
            ("digamma", "-9.5" | "-33.5") => digamma(row[1].parse::<f64>().unwrap()),
            ("trigamma", "-0.25") => trigamma(-0.25_f64),
            _ => continue,
        }
        .unwrap();
        let expected: f64 = row[5].parse().unwrap();
        assert_eq!(got.to_bits(), expected.to_bits(), "{} {}", row[0], row[1]);
    }
}

// Given central erfc tails, then inversion round trips through the forward function.
#[test]
fn central_erfc_round_trip() {
    for q in [0.375_f64, 0.4, 0.49] {
        let x = erfc_inv(q).unwrap();
        assert!((ricemath_special::erfc(x).unwrap() - q).abs() < 8.0 * f64::EPSILON);
    }
}

// Given finite distribution extremes and invalid higher-order inputs, then limits and domains hold.
#[test]
fn distribution_limits_and_polygamma_domain() {
    use ricemath_special::incomplete_beta::student_t_cdf;
    assert_eq!(student_t_cdf(1.0_f64, f64::MAX), Ok(1.0));
    assert_eq!(student_t_cdf(1.0_f64, -f64::MAX), Ok(0.0));
    assert!(matches!(
        polygamma(2, -0.5_f64),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    let pi2 = core::f64::consts::PI * core::f64::consts::PI;
    assert!((trigamma(0.5_f64).unwrap() - pi2 / 2.0).abs() < 8.0 * f64::EPSILON * pi2);
}

// Given neighboring inputs at the dilog series boundary, then the increasing function stays ordered.
#[test]
fn dilogarithm_is_increasing_above_minus_half() {
    let x = -0.5_f64;
    let next = f64::from_bits(x.to_bits() - 1);
    assert!(dilog(x).unwrap() <= dilog(next).unwrap());
    assert_eq!(dilog(0.0_f64).unwrap(), 0.0);
    assert_eq!(ricemath_special::polygamma::zeta(-2.0_f64).unwrap(), 0.0);
}

// Given huge logarithmic tails, the Mills correction is smaller than one root ulp.
// When inverted, then the root remains within eight ulps of sqrt(-2 ln p).
#[test]
fn logarithmic_bracket_rounding() {
    for bits in [14_103_476_070_529_634_957_u64, 14_103_423_330_185_365_924] {
        let p = f64::from_bits(bits);
        let expected = -libm::sqrt(-2.0 * p);
        let got = ricemath_special::erf_inv::ln_normal_quantile(p).unwrap();
        assert!(got.to_bits().abs_diff(expected.to_bits()) <= 8);
    }
}
