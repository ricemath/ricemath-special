//! Checked integer and ratio inputs of the generated C forms.
use crate::{Error, Fault, RM_SPECIAL_NULL_POINTER, RmSpecialErrorDetail, call, finish};
use ricemath_special::ExactNumber;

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
        if self.den == 1 {
            self.num.to_f64()
        } else {
            (self.num, self.den).to_f64()
        }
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
