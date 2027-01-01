//! `hyp1f1_regularized_u` against the analytic slope `a * reg(a + 1, b + 1, x)`.
use ricemath_special::hyp1f1::{hyp1f1_regularized, hyp1f1_regularized_u};
use ricemath_special::uncertain::Measured;

#[test]
fn hyp1f1_regularized_u_matches_analytic_slope() {
    let (a, b, x, s) = (1.5_f64, 2.5_f64, 0.8_f64, 0.0016_f64);
    let r = hyp1f1_regularized_u(a, b, Measured::new(x, s).unwrap()).unwrap();
    let slope = a * hyp1f1_regularized(a + 1.0, b + 1.0, x).unwrap();
    assert!((r.std_dev - slope.abs() * s).abs() <= 1e-6 * r.std_dev);
    assert_eq!(
        r.value.to_bits(),
        hyp1f1_regularized(a, b, x).unwrap().to_bits()
    );
}

#[test]
fn hyp1f1_regularized_u_exact_input_has_zero_deviation() {
    let r = hyp1f1_regularized_u(1.5, 2.5, Measured::exact(0.8)).unwrap();
    assert_eq!(r.std_dev, 0.0);
}
