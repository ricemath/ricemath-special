//! The measured-value type is the one of `ricemath-core`: a shared value goes into a `_u`
//! function with no conversion, and the shared error keeps the text of this library.

use num_core::{Fraction, measured::Measured as SharedMeasured};
use ricemath_special::uncertain::{Measured, UncertainError};

fn bad_std_dev() -> Result<Measured<f64>, UncertainError> {
    Ok(SharedMeasured::new(1.0_f64, -1.0)?)
}

#[test]
fn shared_value_goes_into_u_function() {
    let x: SharedMeasured<f64> = SharedMeasured::new(0.5, 0.01).expect("valid");
    let r = ricemath_special::hyp1f1::hyp1f1_u(1.0, 2.0, x).expect("result");
    let plain = ricemath_special::hyp1f1::hyp1f1(1.0, 2.0, 0.5).expect("plain");
    assert_eq!(r.value.to_bits(), plain.to_bits());
}

#[test]
fn shared_error_text_is_unchanged() {
    let e = bad_std_dev().expect_err("negative std_dev");
    assert!(matches!(e, UncertainError::BadStdDev { input: "" }));
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let m = Measured::<f64>::from_fraction(Fraction::new(1, 3).expect("fraction")).expect("value");
    assert_eq!(m.value().to_bits(), (1.0_f64 / 3.0).to_bits());
    assert_eq!(m.std_dev(), 0.0);
}
