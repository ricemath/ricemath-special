//! Tests of the `_u` and `_propagate` forms of beta and `gamma_ratio` functions (part 2).
//! Derivatives are checked against central differences of the plain function (route P).

use ricemath_special::beta::{beta, beta_propagate, beta_u, ln_beta, ln_beta_propagate, ln_beta_u};
use ricemath_special::gamma_ratio::{
    binomial, binomial_propagate, binomial_u, gamma_ratio, gamma_ratio_propagate, gamma_ratio_u,
    ln_binomial, ln_binomial_propagate, ln_binomial_u, ln_pochhammer, ln_pochhammer_propagate,
    ln_pochhammer_u, pochhammer, pochhammer_propagate, pochhammer_u,
};
use ricemath_special::uncertain::{Measured, UncertainError};

type Plain = fn(f64, f64) -> Result<f64, ricemath_special::Error>;
type Prop = fn(
    [f64; 2],
    [f64; 2],
    Option<[[f64; 2]; 2]>,
) -> Result<ricemath_special::uncertain::Propagated<f64, 2>, UncertainError>;

fn cases() -> Vec<(&'static str, Plain, Prop, f64, f64)> {
    vec![
        ("beta", beta::<f64>, beta_propagate::<f64>, 2.5, 3.5),
        (
            "ln_beta",
            ln_beta::<f64>,
            ln_beta_propagate::<f64>,
            2.5,
            3.5,
        ),
        (
            "gamma_ratio",
            gamma_ratio::<f64>,
            gamma_ratio_propagate::<f64>,
            5.5,
            4.5,
        ),
        (
            "pochhammer",
            pochhammer::<f64>,
            pochhammer_propagate::<f64>,
            2.5,
            1.5,
        ),
        (
            "ln_pochhammer",
            ln_pochhammer::<f64>,
            ln_pochhammer_propagate::<f64>,
            2.5,
            1.5,
        ),
        (
            "binomial",
            binomial::<f64>,
            binomial_propagate::<f64>,
            7.5,
            2.5,
        ),
        (
            "ln_binomial",
            ln_binomial::<f64>,
            ln_binomial_propagate::<f64>,
            7.5,
            2.5,
        ),
    ]
}

#[test]
fn gradient_matches_central_difference() {
    for (name, f, p, a, b) in cases() {
        let g = p([a, b], [0.0, 0.0], None).unwrap().gradient;
        let h = 1e-5;
        let da = (f(a + h, b).unwrap() - f(a - h, b).unwrap()) / (2.0 * h);
        let db = (f(a, b + h).unwrap() - f(a, b - h).unwrap()) / (2.0 * h);
        assert!(
            (g[0] - da).abs() <= 1e-6 * da.abs().max(1.0),
            "{name} d/da {} {}",
            g[0],
            da
        );
        assert!(
            (g[1] - db).abs() <= 1e-6 * db.abs().max(1.0),
            "{name} d/db {} {}",
            g[1],
            db
        );
    }
}

#[test]
fn value_bits_equal_and_exact_gives_zero() {
    let m = |v: f64| Measured::new(v, 0.0).unwrap();
    let (a, b) = (m(2.5), m(3.5));
    let r = beta_u(a, b).unwrap();
    assert_eq!(r.value.to_bits(), beta(2.5_f64, 3.5).unwrap().to_bits());
    assert_eq!(r.std_dev, 0.0);
    let r = ln_beta_u(a, b).unwrap();
    assert_eq!(r.value.to_bits(), ln_beta(2.5_f64, 3.5).unwrap().to_bits());
    assert_eq!(r.std_dev, 0.0);
    let r = gamma_ratio_u(m(5.5), m(4.5)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        gamma_ratio(5.5_f64, 4.5).unwrap().to_bits()
    );
    let r = pochhammer_u(m(2.5), m(1.5)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        pochhammer(2.5_f64, 1.5).unwrap().to_bits()
    );
    let r = ln_pochhammer_u(m(2.5), m(1.5)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        ln_pochhammer(2.5_f64, 1.5).unwrap().to_bits()
    );
    let r = binomial_u(m(7.5), m(2.5)).unwrap();
    assert_eq!(r.value.to_bits(), binomial(7.5_f64, 2.5).unwrap().to_bits());
    let r = ln_binomial_u(m(7.5), m(2.5)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        ln_binomial(7.5_f64, 2.5).unwrap().to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn correlated_variance_and_bad_matrix() {
    let g = beta_propagate([2.5_f64, 3.5], [0.1, 0.2], None).unwrap();
    let full = beta_propagate([2.5_f64, 3.5], [0.1, 0.2], Some([[1.0, 1.0], [1.0, 1.0]])).unwrap();
    let v0 = (g.gradient[0] * 0.1).powi(2) + (g.gradient[1] * 0.2).powi(2);
    assert!((g.output.std_dev - v0.sqrt()).abs() < 1e-15);
    let v1 = (g.gradient[0] * 0.1 + g.gradient[1] * 0.2).powi(2);
    assert!((full.output.std_dev - v1.sqrt()).abs() < 1e-15);
    for bad in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 2.0], [2.0, 1.0]],
    ] {
        assert!(matches!(
            beta_propagate([2.5_f64, 3.5], [0.1, 0.2], Some(bad)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
}

#[test]
fn near_limit_and_errors() {
    let r = beta_u(
        Measured::new(0.1_f64, 0.06).unwrap(),
        Measured::new(3.0, 0.0).unwrap(),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "a");
    let r = beta_u(
        Measured::new(3.0_f64, 0.1).unwrap(),
        Measured::new(3.0, 0.1).unwrap(),
    )
    .unwrap();
    assert!(r.warning.is_none());
    assert!(beta_u(Measured::new(-1.0_f64, 0.1).unwrap(), Measured::exact(3.0)).is_err());
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(matches!(
        beta_propagate([2.0_f64, 3.0], [0.1, -1.0], None),
        Err(UncertainError::BadStdDev { .. })
    ));
}

#[test]
fn monte_carlo_beta_correlated() {
    // Fixed-seed linear congruential generator and Box-Muller pairs.
    let mut s: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = move || {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(s >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    };
    let (a0, b0, sa, sb, rho) = (4.0_f64, 5.0_f64, 0.05_f64, 0.08_f64, 0.7_f64);
    let n = 20000_i32;
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..n {
        let (u1, u2) = (next(), next());
        let r = (-2.0 * u1.ln()).sqrt();
        let (z1, z2) = (
            r * (core::f64::consts::TAU * u2).cos(),
            r * (core::f64::consts::TAU * u2).sin(),
        );
        let a = a0 + sa * z1;
        let b = b0 + sb * (rho * z1 + (1.0 - rho * rho).sqrt() * z2);
        let y = beta(a, b).unwrap();
        sum += y;
        sum2 += y * y;
    }
    let mean = sum / f64::from(n);
    let mc = (sum2 / f64::from(n) - mean * mean).sqrt();
    let p = beta_propagate([a0, b0], [sa, sb], Some([[1.0, rho], [rho, 1.0]])).unwrap();
    assert!(
        (p.output.std_dev / mc - 1.0).abs() < 0.03,
        "{} {}",
        p.output.std_dev,
        mc
    );
}
