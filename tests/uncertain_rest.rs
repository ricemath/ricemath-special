//! Missing uncertainty forms must exist before their values can be checked.
#[test]
fn generated_form_exists() {
    let x = ricemath_special::uncertain::Measured::new(1.0_f64, 0.001).unwrap();
    assert!(ricemath_special::uncertain_rest::airy_ai_u(x).is_ok());
}
