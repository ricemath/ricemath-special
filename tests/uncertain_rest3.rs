//! Edge and analytic checks for the four remaining measured forms.
use ricemath_special::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_special::zeta_complex::{
    DirichletCharacter, dirichlet_l, dirichlet_l_u, hurwitz_zeta_complex, hurwitz_zeta_complex_u,
    zeta_complex, zeta_complex_u,
};

// Given a positive measured x, when g is propagated, then its derivative is f(x) - 1/x.
#[test]
fn auxiliary_g_uses_the_analytic_derivative_and_preserves_plain_errors() {
    let x = Measured::new(1.2_f64, 0.0024).unwrap();
    let r = ricemath_special::uncertain_rest::trig_integral_g_u(x).unwrap();
    let derivative =
        ricemath_special::trig_integrals::trig_integral_f(1.2_f64).unwrap() - 1.0 / 1.2;
    assert!((r.std_dev - derivative.abs() * 0.0024).abs() < 1e-15);
    assert!(matches!(
        ricemath_special::uncertain_rest::trig_integral_g_u(Measured::exact(0.0_f64)),
        Err(UncertainError::Plain(_))
    ));
}

// Given independent equal spreads, when analytic zeta is propagated, then both marginals agree.
#[test]
fn complex_zeta_obeys_cauchy_riemann_and_ignores_exact_inputs() {
    let m = |v| Measured::new(v, 0.002_f64).unwrap();
    let both = zeta_complex_u(m(2.3), m(0.7)).unwrap();
    let real = zeta_complex_u(m(2.3), Measured::exact(0.7)).unwrap();
    let imag = zeta_complex_u(Measured::exact(2.3), m(0.7)).unwrap();
    assert!((both.0.std_dev - both.1.std_dev).abs() < 1e-10);
    assert!((real.0.std_dev - imag.1.std_dev).abs() < 1e-10);
    assert!((real.1.std_dev - imag.0.std_dev).abs() < 1e-10);
    for (all, a, b) in [(both.0, real.0, imag.0), (both.1, real.1, imag.1)] {
        assert!((all.std_dev - a.std_dev.hypot(b.std_dev)).abs() < 1e-12);
    }
}

// Given nonzero f32 spreads, when each form runs, then both values keep the plain f32 bits.
#[test]
fn complex_nominal_values_preserve_f32_bits_with_positive_spreads() {
    let m = |v| Measured::new(v, 0.002_f32).unwrap();
    let chi = DirichletCharacter::new(4, 3).unwrap();
    for (p, r) in [
        (
            zeta_complex(2.3_f32, 0.7).unwrap(),
            zeta_complex_u(m(2.3), m(0.7)).unwrap(),
        ),
        (
            hurwitz_zeta_complex(2.3_f32, 0.7, 1.2).unwrap(),
            hurwitz_zeta_complex_u(m(2.3), m(0.7), m(1.2)).unwrap(),
        ),
        (
            dirichlet_l(2.3_f32, 0.7, &chi).unwrap(),
            dirichlet_l_u(m(2.3), m(0.7), &chi).unwrap(),
        ),
    ] {
        assert_eq!(r.0.value.to_bits(), p.0.to_bits());
        assert_eq!(r.1.value.to_bits(), p.1.to_bits());
        assert!(r.0.std_dev > 0.0 && r.1.std_dev > 0.0);
    }
}

// Given a pole or an unsupported input, when propagation runs, then the plain error is retained.
#[test]
fn complex_poles_and_domain_errors_are_preserved() {
    let exact = Measured::exact;
    let chi = DirichletCharacter::new(4, 3).unwrap();
    assert!(matches!(
        zeta_complex_u(exact(1.0_f64), exact(0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        hurwitz_zeta_complex_u(exact(2.0_f64), exact(0.5), exact(0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        dirichlet_l_u(exact(201.0_f64), exact(0.5), &chi),
        Err(UncertainError::Plain(_))
    ));
}

// Given a measured input at a finite domain edge, when slopes exist, then both marginals warn.
#[test]
fn hurwitz_domain_edge_returns_marginal_warnings() {
    let r = hurwitz_zeta_complex_u(
        Measured::new(0.0_f64, 0.002).unwrap(),
        Measured::exact(0.7),
        Measured::exact(1.2),
    )
    .unwrap();
    for output in [r.0, r.1] {
        let warning = output.warning.unwrap();
        assert_eq!(warning.kind, WarningKind::NearLimit);
        assert_eq!(warning.input, "re");
        assert!(output.std_dev.is_finite());
    }
}
