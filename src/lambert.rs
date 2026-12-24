//! The Lambert W function of a real argument: the two real branches `W_0` and `W_-1`,
//! the solutions `w` of `w exp(w) = x`.
//!
//! `W_0` is defined for `x >= -1/e` and has `W_0(x) >= -1`. `W_-1` is defined for
//! `-1/e <= x < 0` and has `W_-1(x) <= -1`. Both meet at the branch point `x = -1/e`, `w = -1`.
//!
//! # Method
//!
//! Each branch is found by a Halley iteration (third order) from a starting value, in the form
//! that suits the region of `x`:
//!
//! - Near the branch point (`x <= -1/4`): with `v = w + 1` and `q = e x + 1`, the equation is
//!   `S(v) = q` where `S(v) = e^v (v - 1) + 1 = sum over k >= 2 of (k - 1) v^k / k!`. The series
//!   keeps the digits that `w + 1` would lose; the start is `v = +-sqrt(2 q)`, the sign of the
//!   branch. The value of `q` is limited by the rounding of `e x + 1`, so the error in units of
//!   `eps` times the condition of the problem stays small.
//! - `W_0` for `-1/4 < x < 3`: Halley steps on `w exp(w) = x` from a low order series
//!   (`x <= 0.3`) or from `ln(1 + x) (1 - ln(1 + ln(1 + x)) / (2 + ln(1 + x)))`.
//! - Otherwise (`W_0` for `x >= 3`, `W_-1` for `-1/4 < x < 0`): Halley steps on
//!   `w + ln(s w) = ln(s x)` with `s` the sign of `w`, which has no overflow of `exp(w)`.
//!
//! Every function takes a finite `x`; the result is always finite.

use crate::error::{Error, check_finite};
use crate::float::Float;

const MAX_STEPS: u32 = 60;
const SERIES_TERMS: u32 = 80;

/// `4 eps |w|`: the stop rule of every iteration.
fn converged<T: Float>(step: T, w: T) -> bool {
    step.abs() <= T::from_f64(4.0) * T::EPSILON * w.abs()
}

/// `S(v) = e^v (v - 1) + 1 = sum over k >= 2 of (k - 1) v^k / k!`, for `abs(v)` at most about 2.
fn branch_series<T: Float>(v: T) -> T {
    let mut total = T::ZERO;
    let mut power = v * v / T::TWO;
    let mut k = 2_u32;
    loop {
        total = total + T::from_f64(f64::from(k - 1)) * power;
        k += 1;
        let kf = T::from_f64(f64::from(k));
        power = power * v / kf;
        if power.abs() * kf <= T::EPSILON * total.abs() * T::from_f64(0.25) || k > SERIES_TERMS {
            return total;
        }
    }
}

/// `W` near the branch point, for `x <= -1/4`: `up` selects `W_0`, else `W_-1`.
fn near_branch<T: Float>(x: T, up: bool) -> Result<T, Error> {
    let q = T::from_f64(core::f64::consts::E) * x + T::ONE;
    if q <= T::ZERO {
        return Ok(-T::ONE);
    }
    let root = (T::TWO * q).sqrt();
    let mut v = if up { root } else { -root };
    for _ in 0..MAX_STEPS {
        let ev = v.exp();
        let (f, f1, f2) = (branch_series(v) - q, v * ev, (T::ONE + v) * ev);
        let step = T::TWO * f * f1 / (T::TWO * f1 * f1 - f * f2);
        v = v - step;
        if converged(step, v) {
            return Ok(v - T::ONE);
        }
    }
    Err(Error::NoConvergence {
        reason: "the Lambert W iteration near the branch point did not converge",
    })
}

/// `W_0` for `-1/4 < x < 3`: Halley steps on `w exp(w) = x`.
fn middle<T: Float>(x: T) -> Result<T, Error> {
    let mut w = if x <= T::from_f64(0.3) {
        x * (T::ONE - x + T::from_f64(1.5) * x * x)
    } else {
        let l = x.ln_1p();
        l * (T::ONE - l.ln_1p() / (T::TWO + l))
    };
    for _ in 0..MAX_STEPS {
        let ew = w.exp();
        let f = w * ew - x;
        let step = f / (ew * (w + T::ONE) - (w + T::TWO) * f / (T::TWO * w + T::TWO));
        w = w - step;
        if converged(step, w) {
            return Ok(w);
        }
    }
    Err(Error::NoConvergence {
        reason: "the Lambert W iteration did not converge",
    })
}

/// `W_0` for `x >= 3` and `W_-1` for `-1/4 < x < 0`: Halley steps on `w + ln(s w) = ln(s x)`.
fn logarithmic<T: Float>(x: T, up: bool) -> Result<T, Error> {
    let sign = if up { T::ONE } else { -T::ONE };
    let big = (sign * x).ln();
    let mut w = if up {
        big - big.ln() + big.ln() / big
    } else {
        big - (-big).ln()
    };
    for _ in 0..MAX_STEPS {
        let g = w + (sign * w).ln() - big;
        let (g1, g2) = (T::ONE + T::ONE / w, -T::ONE / (w * w));
        let step = -g / (g1 - g * g2 / (T::TWO * g1));
        w = w + step;
        if converged(step, w) {
            return Ok(w);
        }
    }
    Err(Error::NoConvergence {
        reason: "the Lambert W iteration did not converge",
    })
}

/// Checks `x` against the lower end of the domain, `-1/e`.
fn check_domain<T: Float>(x: T) -> Result<(), Error> {
    check_finite("x", x)?;
    if x < -T::from_f64(core::f64::consts::E.recip()) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be at least -1/e",
        });
    }
    Ok(())
}

/// The principal branch `W_0(x)` of the Lambert W function: the solution `w >= -1` of
/// `w exp(w) = x`.
///
/// # Usage
///
/// Use this function to solve `w exp(w) = x` for the larger real root. The argument and the
/// result are dimensionless; the type of `x` selects `f32` or `f64`. `W_0(0) = 0`.
///
/// Requires finite `x >= -1/e`. Near `x = -1/e` the result has the error that the rounding of
/// `x` causes: the slope of `W_0` is unbounded there.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `x` for NaN, an infinite `x` or `x < -1/e`, and
/// [`Error::NoConvergence`] if an iteration reaches its step limit (not seen in the fixtures).
///
/// # Examples
///
/// ```
/// use ricemath_special::lambert::lambert_w0;
/// let w = lambert_w0(1.0_f64).unwrap(); // the omega constant, 0.5671432904097838...
/// assert!((w - 0.567_143_290_409_783_8).abs() < 1e-15);
/// assert!((w * w.exp() - 1.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// The Lambert W function turns equations such as `a + b ln(x) = x` and delay equations into
/// closed form. See the
/// [Lambert W function](https://en.wikipedia.org/wiki/Lambert_W_function).
///
/// # See also
///
/// [`lambert_w_m1`] is the other real branch, for `-1/e <= x < 0`.
pub fn lambert_w0<T: Float>(x: T) -> Result<T, Error> {
    check_domain(x)?;
    if x == T::ZERO {
        Ok(T::ZERO)
    } else if x <= -T::from_f64(0.25) {
        near_branch(x, true)
    } else if x < T::from_f64(3.0) {
        middle(x)
    } else {
        logarithmic(x, true)
    }
}

/// The lower branch `W_-1(x)` of the Lambert W function: the solution `w <= -1` of
/// `w exp(w) = x`.
///
/// # Usage
///
/// Use this function for the smaller real root of `w exp(w) = x`, which exists for
/// `-1/e <= x < 0`. The argument and the result are dimensionless; the type of `x` selects
/// `f32` or `f64`.
///
/// Near `x = -1/e` the result has the error that the rounding of `x` causes. As `x` goes to 0
/// from below, `W_-1` goes to minus infinity slowly: it is about `-745` at `1e-300`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `x` for NaN, an infinite `x`, `x < -1/e` or
/// `x > 0`, [`Error::NoValue`] for `x = 0` (the limit is minus infinity), and
/// [`Error::NoConvergence`] if an iteration reaches its step limit (not seen in the fixtures).
///
/// # Examples
///
/// ```
/// use ricemath_special::lambert::lambert_w_m1;
/// let w = lambert_w_m1(-0.1_f64).unwrap(); // -3.577152063957297...
/// assert!((w + 3.577_152_063_957_297).abs() < 1e-14);
/// assert!((w * w.exp() + 0.1).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// The two real branches meet at `x = -1/e`; [`lambert_w0`] gives the upper one. See the
/// [Lambert W function](https://en.wikipedia.org/wiki/Lambert_W_function).
///
/// # See also
///
/// [`lambert_w0`] is the principal branch.
pub fn lambert_w_m1<T: Float>(x: T) -> Result<T, Error> {
    check_domain(x)?;
    if x > T::ZERO {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be at most 0",
        });
    }
    if x == T::ZERO {
        return Err(Error::NoValue {
            reason: "W_-1 goes to minus infinity at 0",
        });
    }
    if x <= -T::from_f64(0.25) {
        near_branch(x, false)
    } else {
        logarithmic(x, false)
    }
}
