//! Checked integer and ratio inputs of the generated C forms.
use crate::{Error, Fault, RM_SPECIAL_NULL_POINTER, RmSpecialErrorDetail, call, finish};
use ricemath_special::{ExactNumber, Fraction};

/// A ratio with signed 64-bit numerator and denominator. A zero denominator is invalid.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Denominator; a negative value moves its sign to the numerator.
    pub den: i64,
}

trait Input: Copy {
    fn real(self) -> Option<f64>;
}
impl Input for i64 {
    fn real(self) -> Option<f64> {
        self.to_f64()
    }
}
impl Input for RmRatio {
    fn real(self) -> Option<f64> {
        let fraction = Fraction::new(i128::from(self.num), i128::from(self.den))?;
        if fraction.is_integer() {
            let size = fraction.numer().unsigned_abs();
            let bits = 128 - size.leading_zeros();
            if bits > 53 + size.trailing_zeros() {
                return None;
            }
        }
        fraction.to_float()
    }
}
fn real(x: impl Input, name: &'static str) -> Result<f64, Error> {
    x.real().ok_or(Error::InvalidInput {
        name,
        reason: "denominator must be nonzero; an integer must fit double without rounding",
    })
}

#[rustfmt::skip]
#[path = "number_forms_generated.rs"]
mod number_forms_generated;
pub use number_forms_generated::*;
