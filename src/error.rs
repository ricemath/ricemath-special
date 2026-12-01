//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal: a function checks its
//! arguments first, in the order of its signature, and computes nothing before they pass.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: NaN, infinite, or outside the domain of the function (for
    /// example `a <= 0` in `gamma_p`, or `p > 1` in `erf_inv`).
    InvalidInput {
        /// The name of the argument, as in the signature (`"x"`, `"a"`, `"b"`, `"n"`, `"p"`,
        /// `"q"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The arguments are valid, but the function has no finite value there: a pole (for
    /// example `gamma(0)` or `gamma(-3)`), a limit of the domain (for example `erf_inv(1)`),
    /// or a result whose magnitude is above the largest finite value of the type.
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// An iteration (a series, a continued fraction or a root solver) did not meet its stop
    /// rule within its limit of steps.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks that `v` is finite (not NaN, not infinite).
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and greater than 0",
        })
    }
}

/// Checks that `v` is finite and at least 0 (`-0.0` is 0).
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")
)]
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and at least 0",
        })
    }
}

/// Checks that `v` is finite and `lo <= v <= hi`.
pub(crate) fn check_range<T: Float>(name: &'static str, v: T, lo: T, hi: T) -> Result<(), Error> {
    if v.is_finite() && v >= lo && v <= hi {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and inside the domain of the function",
        })
    }
}

/// The error of a pole (`gamma`, `ln_gamma`, `gamma_sign`, `digamma` and `trigamma` at 0 and
/// at the negative integers).
pub(crate) const POLE: Error = Error::NoValue {
    reason: "the argument is a pole of the function",
};

/// Returns `v` when it is finite, else [`Error::NoValue`] (an overflow).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, POLE, check_finite, check_non_negative, check_positive, check_range, value,
    };

    #[test]
    #[expect(
        clippy::cognitive_complexity,
        reason = "lint standard v1 baseline: refactory clears it"
    )]
    fn checks() {
        assert_eq!(check_positive("a", 2.5_f64), Ok(()));
        assert!(matches!(
            check_positive("a", 0.0_f64),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(check_positive("a", f32::NAN).is_err());
        assert!(check_positive("a", f64::INFINITY).is_err());
        assert_eq!(check_non_negative("x", 0.0_f32), Ok(()));
        assert_eq!(check_non_negative("x", -0.0_f64), Ok(()));
        assert!(matches!(
            check_non_negative("x", -1e-300_f64),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert_eq!(check_finite("x", -1.5_f64), Ok(()));
        assert!(check_finite("x", f64::NEG_INFINITY).is_err());
        assert_eq!(check_range("p", 1.0_f64, -1.0, 1.0), Ok(()));
        assert!(matches!(
            check_range("p", 1.5_f32, -1.0, 1.0),
            Err(Error::InvalidInput { name: "p", .. })
        ));
        assert!(check_range("p", f64::NAN, -1.0, 1.0).is_err());
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert_eq!(value(0.0_f64), Ok(0.0));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
        assert!(matches!(POLE, Error::NoValue { .. }));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std;
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "x",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input x: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
