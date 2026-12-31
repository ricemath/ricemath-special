//! Boundary behavior of the new measured-input forms.
use ricemath_special::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_special::uncertain_rest::*;

#[test]
fn a_scaled_bessel_corner_requires_an_exact_input() {
    let x = Measured::new(0.0_f64, 0.001).unwrap();
    assert!(matches!(
        bessel_i0e_u(x),
        Err(UncertainError::Unavailable(_))
    ));
    let r = bessel_i0e_u(Measured::exact(0.0_f64)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        ricemath_special::bessel::bessel_i0e(0.0_f64)
            .unwrap()
            .to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn poisson_counts_are_exact_and_plain_errors_are_preserved() {
    let mean = Measured::new(2.5_f64, 0.005).unwrap();
    assert!(poisson_cdf_u(Measured::exact(3.0), mean).is_ok());
    assert!(matches!(
        poisson_cdf_u(Measured::new(3.0, 0.001).unwrap(), mean),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        poisson_sf_u(Measured::exact(3.5), mean),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        bessel_k0_u(Measured::exact(-1.0_f64)),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn finite_domain_edges_warn_and_singular_slopes_are_unavailable() {
    let r = airy_aie_u(Measured::new(0.0_f64, 0.01).unwrap()).unwrap();
    assert!(matches!(r.warning.unwrap().kind, WarningKind::NearLimit));
    assert!(matches!(
        chi2_cdf_u(Measured::new(0.0_f64, 0.01).unwrap(), Measured::exact(1.0)),
        Err(UncertainError::Unavailable(_))
    ));
    let r = chi2_cdf_u(Measured::new(0.0_f64, 0.01).unwrap(), Measured::exact(2.0)).unwrap();
    assert!((r.std_dev - 0.005).abs() < 1e-8);
    assert!(matches!(r.warning.unwrap().kind, WarningKind::NearLimit));
}

#[test]
fn low_order_analytic_slopes_have_their_zero_limits() {
    let x = Measured::new(0.0_f64, 0.002).unwrap();
    assert_eq!(bessel_j0_u(x).unwrap().std_dev, 0.0);
    assert_eq!(bessel_i0_u(x).unwrap().std_dev, 0.0);
    assert_eq!(bessel_j1_u(x).unwrap().std_dev, 0.001);
    assert_eq!(bessel_i1_u(x).unwrap().std_dev, 0.001);
}
