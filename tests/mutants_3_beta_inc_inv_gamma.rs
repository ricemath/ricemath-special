//! Exact distributions and recurrence checks for inverse-beta and gamma mutations.
use ricemath_special::{Float, beta_inc_inv, gamma, gamma_sign, ln_gamma};

// Given exact uniform and polynomial CDFs, when inverted, then their dyadic roots agree.
#[test]
fn polynomial_quantiles_at_dyadic_roots() {
    for x in [0.125_f64, 0.25, 0.5, 0.75, 0.875] {
        for (a, b, p) in [
            (1.0, 1.0, x),
            (2.0, 1.0, x * x),
            (1.0, 2.0, x * (2.0 - x)),
            (2.0, 2.0, x * x * (3.0 - 2.0 * x)),
        ] {
            let actual = beta_inc_inv(a, b, p).unwrap();
            assert!(
                (actual - x).abs() <= 8.0 * f64::EPSILON * x,
                "a={a} b={b} p={p}: {actual} != {x}"
            );
            let actual =
                beta_inc_inv(f32::from_f64(a), f32::from_f64(b), f32::from_f64(p)).unwrap();
            assert!((f64::from(actual) - x).abs() <= 8.0 * f64::from(f32::EPSILON) * x);
        }
    }
}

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
    for x in [-170.5_f64, -171.5, -172.5, -173.5] {
        let g = gamma(x).unwrap();
        let previous = gamma(x + 1.0).unwrap();
        assert_eq!(gamma_sign(x).unwrap(), if g < 0.0 { -1.0 } else { 1.0 });
        assert!(
            (x * g - previous).abs()
                <= 2048.0 * f64::EPSILON * previous.abs() + x.abs() * f64::from_bits(1),
            "x={x} g={g} previous={previous}"
        );
    }
    for x in [-36.5_f32, -37.5] {
        let g = gamma(x).unwrap();
        let previous = gamma(x + 1.0).unwrap();
        assert!(
            (x * g - previous).abs()
                <= 128.0 * f32::EPSILON * previous.abs() + x.abs() * f32::from_bits(1),
            "x={x} g={g} previous={previous}"
        );
    }
}

// Given a uniform CDF at subnormal probabilities, inversion must retain the tiny coordinate.
#[test]
fn uniform_subnormal_quantiles() {
    for p in [f64::from_bits(1), f64::from_bits(16), f64::MIN_POSITIVE] {
        let x = beta_inc_inv(1.0, 1.0, p).unwrap();
        assert!(
            (x - p).abs() <= 256.0 * f64::EPSILON * p + f64::from_bits(1),
            "p={p} x={x}"
        );
    }
    for p in [f32::from_bits(1), f32::from_bits(16), f32::MIN_POSITIVE] {
        let x = beta_inc_inv(1.0, 1.0, p).unwrap();
        assert!(
            (x - p).abs() <= 256.0 * f32::EPSILON * p + f32::from_bits(1),
            "p={p} x={x}"
        );
    }
}

#[test]
fn inspect_polynomial_bits() {
    for (a, b) in [(2.0, 1.0), (1.0, 2.0), (2.0, 2.0), (0.5, 1.0)] {
        let mut exact64 = Vec::new();
        let mut exact32 = Vec::new();
        for n in 1..32 {
            let x = f64::from(n) / 32.0;
            let (p, root) = if a == 0.5 { (x, x*x) } else if b == 1.0 { (x*x, x) } else if a == 1.0 { (x*(2.0-x), x) } else { (x*x*(3.0-2.0*x), x) };
            if beta_inc_inv(a,b,p).unwrap().to_bits() == root.to_bits() { exact64.push(n); }
            if beta_inc_inv(f32::from_f64(a),f32::from_f64(b),f32::from_f64(p)).unwrap().to_bits() == f32::from_f64(root).to_bits() { exact32.push(n); }
        }
        println!("a={a} b={b} f64={exact64:?} f32={exact32:?}");
    }
}
