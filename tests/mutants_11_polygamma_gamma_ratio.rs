//! Boundary checks for the zero argument of the polygamma family and the x = 0 tail.
use ricemath_special::{digamma, gamma_ratio, trigamma};

#[test]
fn zero_is_a_pole_for_both_signs() {
    assert!(digamma(0.0_f64).is_err());
    assert!(digamma(-0.0_f64).is_err());
    assert!(trigamma(0.0_f64).is_err());
    assert!(trigamma(-0.0_f64).is_err());
}

#[test]
fn equal_arguments_give_one_at_the_stirling_threshold() {
    assert_eq!(gamma_ratio(10.0_f64, 10.0).unwrap(), 1.0);
    let r = gamma_ratio(10.0_f64, 180.0);
    assert!(r.is_ok());
}
