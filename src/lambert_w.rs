//! The Lambert W function of real argument (branches 0 and -1), the Wright omega function, their
//! derivatives, and forms of the argument as the distance from the branch point `x = -1/e`.
//!
//! `W` solves `W exp(W) = x`. Branch 0 (`lambert_w0`) has `W >= -1` and is defined for `x >= -1/e`;
//! branch -1 (`lambert_wm1`) has `W <= -1` and is defined for `-1/e <= x < 0`. The Wright omega function
//! is `omega(x) = W0(exp(x))` for real `x`; it solves `omega + ln omega = x`.
//!
//! Method (written from the definition; no paper and no library code was read):
//!
//! ```text
//! near -1/e    write u = 1 + W and p = x + 1/e. Then S(u) = (u - 1) exp(u) + 1 = e p, with the series
//!              S(u) = sum_{k>=2} (k - 1) u^k / k!. The start is u = q - q^2/3 + 11 q^3/72 with
//!              q = +-sqrt(2 e p) (inversion of that series; minus sign for branch -1); Halley's method
//!              on S (S' = u exp(u), S'' = (u + 1) exp(u)). W = -1 + u is rounded once to the type.
//! W0, x <= 3   Halley's method on w exp(w) - x; the start is the series x - x^2 + 3/2 x^3 for small |x|,
//!              else ln(1 + x)
//! W0, x > 3    Halley's method on w + ln w = ln x, start L1 - L2 + L2/L1 with L1 = ln x, L2 = ln L1
//! W-1          Halley's method on w + ln(-w) = ln(-x), the same start with L1 = ln(-x), L2 = ln(-L1)
//! omega        x > 1: Halley's method on w + ln w = x; x <= 1: Newton's method on w = exp(x - w), where
//!              x - w is formed as a double-double so that exp keeps its relative accuracy
//! derivative   W' = 1 / (exp(W) (1 + W)) = W / (x (1 + W)); W0'(0) = 1; omega' = omega / (1 + omega)
//! ```
//!
//! The constant `1/e` as a double-double pair is in `src/lambert_w_consts.rs`, written by
//! `tools/oracle/gen_lambert_w.py`. The work is done in `f64` (libm); the result is rounded to the
//! type. Every argument and result is dimensionless. The relative error is about `8 eps` (`eps` of the
//! type), also close to the branch point when the distance `p` is given. With `x` given as a float the
//! distance `p = x + 1/e` is formed from a double-double sum, so it is exact up to one rounding.
//! Citation: the definition and the Lagrange series of the Lambert W function as the handbooks give
//! them (`read: none`, `locator: missing`).

use crate::error::{Error, check_finite, value};
use crate::float::Float;
use crate::lambert_w_consts::INV_E;
use crate::uncertain::{Measured, Rule, Uncertain, UncertainError, unary};

/// `p` below which the near-branch-point solver is used for branch 0 (`x < -0.0679`).
const NEAR_W0: f64 = 0.3;
/// `p` below which the near-branch-point solver is used for branch -1 (`x < -0.268`).
const NEAR_WM1: f64 = 0.1;
/// Largest number of iteration steps.
const STEPS: usize = 60;

fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let v = s - a;
    (s, (a - (s - v)) + (b - v))
}

/// `x + 1/e`, rounded once.
fn distance(x: f64) -> f64 {
    let (s, e) = two_sum(x, INV_E.0);
    s + (e + INV_E.1)
}

/// `p - 1/e`, rounded once.
fn from_distance(p: f64) -> f64 {
    let (s, e) = two_sum(p, -INV_E.0);
    s + (e - INV_E.1)
}

/// `S(u) = (u - 1) exp(u) + 1`.
fn s_fn(u: f64) -> f64 {
    if u.abs() < 1.0 {
        let mut term = u * u / 2.0;
        let mut sum = term;
        for k in 3..40_u32 {
            term *= u / f64::from(k);
            let add = f64::from(k - 1) * term;
            sum += add;
            if add.abs() <= 1e-18 * sum.abs() {
                break;
            }
        }
        sum
    } else {
        (u - 1.0) * libm::exp(u) + 1.0
    }
}

/// `u = 1 + W` for `S(u) = e p`; `upper` is branch 0.
fn branch_u(p: f64, upper: bool) -> f64 {
    if p == 0.0 {
        return 0.0;
    }
    let s = libm::exp(1.0) * p;
    let q = libm::sqrt(2.0 * s);
    let q = if upper { q } else { -q };
    let mut u = q - q * q / 3.0 + 11.0 / 72.0 * q * q * q;
    for _ in 0..STEPS {
        let eu = libm::exp(u);
        let f = s_fn(u) - s;
        let (f1, f2) = (u * eu, (u + 1.0) * eu);
        let step = f / (f1 - 0.5 * f * f2 / f1);
        u -= step;
        if step.abs() <= 4.0 * f64::EPSILON * u.abs() {
            break;
        }
    }
    u
}

/// Halley's method on `w + ln|w| = target`.
fn log_form(target: f64, mut w: f64) -> f64 {
    for _ in 0..STEPS {
        let g = w + libm::log(w.abs()) - target;
        let (g1, g2) = (1.0 + 1.0 / w, -1.0 / (w * w));
        let step = g / (g1 - 0.5 * g * g2 / g1);
        w -= step;
        if step.abs() <= 4.0 * f64::EPSILON * w.abs() {
            break;
        }
    }
    w
}

/// `W0(x)` for `x >= -0.0679` (`p >= NEAR_W0`).
fn w0_general(x: f64) -> f64 {
    if x == 0.0 {
        return x;
    }
    if x > 3.0 {
        let l1 = libm::log(x);
        let l2 = libm::log(l1);
        return log_form(l1, l1 - l2 + l2 / l1);
    }
    let mut w = if x.abs() < 0.25 {
        x - x * x + 1.5 * x * x * x
    } else {
        libm::log(1.0 + x)
    };
    for _ in 0..STEPS {
        let ew = libm::exp(w);
        let f = w * ew - x;
        let (f1, f2) = (ew * (w + 1.0), ew * (w + 2.0));
        let step = f / (f1 - 0.5 * f * f2 / f1);
        w -= step;
        if step.abs() <= 4.0 * f64::EPSILON * w.abs() {
            break;
        }
    }
    w
}

/// `W-1(x)` for `-0.268 <= x < 0`.
fn wm1_general(x: f64) -> f64 {
    let l1 = libm::log(-x);
    let l2 = libm::log(-l1);
    log_form(l1, l1 - l2 + l2 / l1)
}

/// `omega(x)`.
fn omega64(x: f64) -> f64 {
    if x > 1.0 {
        return log_form(x, x - libm::log(x));
    }
    let mut w = libm::exp(x);
    for _ in 0..STEPS {
        let (h, l) = two_sum(x, -w);
        let ex = libm::exp(h) * (1.0 + l);
        let step = (w - ex) / (1.0 + ex);
        w -= step;
        if step == 0.0 || step.abs() <= 4.0 * f64::EPSILON * w.abs() {
            break;
        }
    }
    w
}

/// A solution: `w`, `u = 1 + w` with its own accuracy, and whether the near-branch-point solver gave it.
struct Sol {
    w: f64,
    u: f64,
    near: bool,
}

fn sol0(x: f64, p: f64) -> Sol {
    if p < NEAR_W0 {
        let u = branch_u(p, true);
        Sol {
            w: u - 1.0,
            u,
            near: true,
        }
    } else {
        let w = w0_general(x);
        Sol {
            w,
            u: 1.0 + w,
            near: false,
        }
    }
}

fn solm1(x: f64, p: f64) -> Sol {
    if p < NEAR_WM1 {
        let u = branch_u(p, false);
        Sol {
            w: u - 1.0,
            u,
            near: true,
        }
    } else {
        let w = wm1_general(x);
        Sol {
            w,
            u: 1.0 + w,
            near: false,
        }
    }
}

/// `W'(x)` from a solution; `None` when the slope is infinite.
fn slope(s: &Sol, x: f64) -> Option<f64> {
    if s.u == 0.0 {
        return None;
    }
    if s.near {
        Some(1.0 / (libm::exp(s.w) * s.u))
    } else if x == 0.0 {
        Some(1.0)
    } else {
        Some((s.w / s.u) / x)
    }
}

fn finish<T: Float>(v: f64) -> Result<T, Error> {
    value(T::from_f64(v))
}

const BELOW: Error = Error::InvalidInput {
    name: "x",
    reason: "must be at least -1/e",
};

const MINUS_INF: Error = Error::NoValue {
    reason: "W-1(0) is minus infinity",
};

const NO_SLOPE: Error = Error::NoValue {
    reason: "the derivative is not finite there",
};

fn check_x0<T: Float>(x: T) -> Result<(f64, f64), Error> {
    check_finite("x", x)?;
    let x = x.to_f64();
    let p = distance(x);
    if p < 0.0 {
        return Err(BELOW);
    }
    Ok((x, p))
}

fn check_xm1<T: Float>(x: T) -> Result<(f64, f64), Error> {
    let (xv, p) = check_x0(x)?;
    if xv > 0.0 {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be at most 0 for branch -1",
        });
    }
    if xv == 0.0 {
        return Err(MINUS_INF);
    }
    Ok((xv, p))
}

/// The distance `p`, checked; `upper` is branch 0 (no upper limit).
fn check_p<T: Float>(p: T, upper: bool) -> Result<f64, Error> {
    check_finite("p", p)?;
    let p = p.to_f64();
    if p < 0.0 || (!upper && p > INV_E.0) {
        return Err(Error::InvalidInput {
            name: "p",
            reason: if upper {
                "must be at least 0"
            } else {
                "must be between 0 and 1/e"
            },
        });
    }
    Ok(p)
}

/// `x` for the general route of a branch given by its distance; the branch -1 pole is an error.
fn x_of(p: f64, near: f64) -> f64 {
    if p < near { 0.0 } else { from_distance(p) }
}

/// `W0(x)`, the Lambert W function, branch 0: the solution `w >= -1` of `w exp(w) = x`.
///
/// # Usage
///
/// The plain call is `lambert_w0(x)` with a dimensionless real `x`. Valid range: `x >= -1/e`.
/// `W0(0) = 0` and `W0(e) = 1`. Close to `-1/e` use [`lambert_w0_branch`], which takes the distance
/// from the branch point as the argument.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x` and for `x < -1/e`.
///
/// # Examples
///
/// ```
/// let w = ricemath_special::lambert_w::lambert_w0(1.0_f64).unwrap();
/// assert!((w - 0.567_143_290_409_783_8).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`lambert_w0_prime`]: the derivative.
/// - [`lambert_w0_branch`]: the argument as the distance from `-1/e`.
/// - [`lambert_wm1`]: branch -1.
///
/// # References
///
/// Method: `docs/methods/lambert_w.md#lambert_w0`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn lambert_w0<T: Float>(x: T) -> Result<T, Error> {
    let (x, p) = check_x0(x)?;
    finish(sol0(x, p).w)
}

/// `W-1(x)`, the Lambert W function, branch -1: the solution `w <= -1` of `w exp(w) = x`.
///
/// # Usage
///
/// The plain call is `lambert_wm1(x)` with a dimensionless real `x`. Valid range: `-1/e <= x < 0`.
/// The value falls from `-1` at `x = -1/e` to minus infinity at `x = 0`. Close to `-1/e` use
/// [`lambert_wm1_branch`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x`, for `x < -1/e` and for `x > 0`; [`Error::NoValue`] for
/// `x = 0`.
///
/// # Examples
///
/// ```
/// let w = ricemath_special::lambert_w::lambert_wm1(-0.25_f64).unwrap();
/// assert!((w * w.exp() + 0.25).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`lambert_wm1_prime`]: the derivative.
/// - [`lambert_wm1_branch`]: the argument as the distance from `-1/e`.
/// - [`lambert_w0`]: branch 0.
///
/// # References
///
/// Method: `docs/methods/lambert_w.md#lambert_wm1`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn lambert_wm1<T: Float>(x: T) -> Result<T, Error> {
    let (x, p) = check_xm1(x)?;
    finish(solm1(x, p).w)
}

/// `W0(p - 1/e)`: branch 0 with the argument given as the distance `p` from the branch point.
///
/// # Usage
///
/// The plain call is `lambert_w0_branch(p)` with a dimensionless real `p = x + 1/e`. Valid range:
/// `p >= 0`. A float `x` close to `-1/e` has lost the digits of `p`; give `p` itself to keep the
/// full relative accuracy. `lambert_w0_branch(0)` is `-1`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `p` and for `p < 0`.
///
/// # Examples
///
/// ```
/// let w = ricemath_special::lambert_w::lambert_w0_branch(1e-20_f64).unwrap();
/// assert!((w + 1.0 - 2.33e-10).abs() < 1e-12); // W = -1 + sqrt(2 e p) + ...
/// ```
///
/// # See also
///
/// - [`lambert_w0`]: the argument `x`.
/// - [`lambert_w0_prime_branch`]: the derivative.
///
/// # References
///
/// Method: `docs/methods/lambert_w.md#lambert_w0_branch`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn lambert_w0_branch<T: Float>(p: T) -> Result<T, Error> {
    let p = check_p(p, true)?;
    finish(sol0(x_of(p, NEAR_W0), p).w)
}

/// `W-1(p - 1/e)`: branch -1 with the argument given as the distance `p` from the branch point.
///
/// # Usage
///
/// The plain call is `lambert_wm1_branch(p)` with a dimensionless real `p = x + 1/e`. Valid range:
/// `0 <= p <= 1/e` (`x <= 0`). `lambert_wm1_branch(0)` is `-1`; `p = 1/e` is the pole at `x = 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `p`, `p < 0` and `p > 1/e`; [`Error::NoValue`] when the
/// result is not finite.
///
/// # Examples
///
/// ```
/// let w = ricemath_special::lambert_w::lambert_wm1_branch(1e-20_f64).unwrap();
/// assert!((w + 1.0 + 2.33e-10).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`lambert_wm1`]: the argument `x`.
/// - [`lambert_wm1_prime_branch`]: the derivative.
///
/// # References
///
/// Method: `docs/methods/lambert_w.md#lambert_wm1_branch`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn lambert_wm1_branch<T: Float>(p: T) -> Result<T, Error> {
    let p = check_p(p, false)?;
    let x = x_of(p, NEAR_WM1);
    if p >= NEAR_WM1 && x >= 0.0 {
        return Err(MINUS_INF);
    }
    finish(solm1(x, p).w)
}

/// `W0'(x) = 1 / (exp(W) (1 + W))`, the derivative of branch 0.
///
/// # Usage
///
/// The plain call is `lambert_w0_prime(x)` with a dimensionless real `x >= -1/e`. The value is 1 at
/// `x = 0`. At `x = -1/e` the slope is infinite and the call gives an error.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x` and for `x < -1/e`; [`Error::NoValue`] at `x = -1/e`.
///
/// # Examples
///
/// ```
/// let d = ricemath_special::lambert_w::lambert_w0_prime(0.0_f64).unwrap();
/// assert_eq!(d, 1.0);
/// ```
///
/// # See also
///
/// - [`lambert_w0`]: the function.
/// - [`lambert_w0_prime_branch`]: the argument as the distance from `-1/e`.
///
/// # References
///
/// Method: `docs/methods/lambert_w.md#lambert_w0_prime`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn lambert_w0_prime<T: Float>(x: T) -> Result<T, Error> {
    let (x, p) = check_x0(x)?;
    finish(slope(&sol0(x, p), x).ok_or(NO_SLOPE)?)
}

/// `W-1'(x) = 1 / (exp(W) (1 + W))`, the derivative of branch -1.
///
/// # Usage
///
/// The plain call is `lambert_wm1_prime(x)` with a dimensionless real `x` in `[-1/e, 0)`. The value
/// is negative. At `x = -1/e` the slope is infinite and the call gives an error.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x`, `x < -1/e` and `x > 0`; [`Error::NoValue`] at
/// `x = -1/e`, at `x = 0` and when the slope overflows.
///
/// # Examples
///
/// ```
/// let d = ricemath_special::lambert_w::lambert_wm1_prime(-0.25_f64).unwrap();
/// assert!(d < 0.0);
/// ```
///
/// # See also
///
/// - [`lambert_wm1`]: the function.
/// - [`lambert_wm1_prime_branch`]: the argument as the distance from `-1/e`.
///
/// # References
///
/// Method: `docs/methods/lambert_w.md#lambert_wm1_prime`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn lambert_wm1_prime<T: Float>(x: T) -> Result<T, Error> {
    let (x, p) = check_xm1(x)?;
    finish(slope(&solm1(x, p), x).ok_or(NO_SLOPE)?)
}

/// `W0'(p - 1/e)`: the derivative of branch 0 with the argument given as the distance from `-1/e`.
///
/// # Usage
///
/// The plain call is `lambert_w0_prime_branch(p)` with a dimensionless real `p >= 0`. The slope is
/// infinite at `p = 0`: that gives an error.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `p` and `p < 0`; [`Error::NoValue`] at `p = 0`.
///
/// # Examples
///
/// ```
/// let d = ricemath_special::lambert_w::lambert_w0_prime_branch(1e-20_f64).unwrap();
/// assert!(d > 1e9);
/// ```
///
/// # See also
///
/// - [`lambert_w0_prime`]: the argument `x`.
/// - [`lambert_w0_branch`]: the function.
///
/// # References
///
/// Method: `docs/methods/lambert_w.md#lambert_w0_prime_branch`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn lambert_w0_prime_branch<T: Float>(p: T) -> Result<T, Error> {
    let p = check_p(p, true)?;
    let x = x_of(p, NEAR_W0);
    finish(slope(&sol0(x, p), x).ok_or(NO_SLOPE)?)
}

/// `W-1'(p - 1/e)`: the derivative of branch -1 with the argument given as the distance from `-1/e`.
///
/// # Usage
///
/// The plain call is `lambert_wm1_prime_branch(p)` with a dimensionless real `p` in `(0, 1/e)`. The
/// slope is infinite at `p = 0` and at `p = 1/e`: those give an error.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `p`, `p < 0` and `p > 1/e`; [`Error::NoValue`] at `p = 0`
/// and when the slope overflows.
///
/// # Examples
///
/// ```
/// let d = ricemath_special::lambert_w::lambert_wm1_prime_branch(1e-20_f64).unwrap();
/// assert!(d < -1e9);
/// ```
///
/// # See also
///
/// - [`lambert_wm1_prime`]: the argument `x`.
/// - [`lambert_wm1_branch`]: the function.
///
/// # References
///
/// Method: `docs/methods/lambert_w.md#lambert_wm1_prime_branch`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn lambert_wm1_prime_branch<T: Float>(p: T) -> Result<T, Error> {
    let p = check_p(p, false)?;
    let x = x_of(p, NEAR_WM1);
    if p >= NEAR_WM1 && x >= 0.0 {
        return Err(NO_SLOPE);
    }
    finish(slope(&solm1(x, p), x).ok_or(NO_SLOPE)?)
}

/// `omega(x) = W0(exp(x))`, the Wright omega function for real `x`.
///
/// # Usage
///
/// The plain call is `wright_omega(x)` with a dimensionless real `x`. Valid range: any finite `x`.
/// There is no overflow of `exp(x)`: `wright_omega(1000.0)` is 993.099... The value is positive and
/// underflows to 0 below about `x = -745`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x`.
///
/// # Examples
///
/// ```
/// let w = ricemath_special::lambert_w::wright_omega(1000.0_f64).unwrap();
/// assert!((w + w.ln() - 1000.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`wright_omega_prime`]: the derivative.
/// - [`lambert_w0`]: `omega(ln x) = W0(x)`.
///
/// # References
///
/// Method: `docs/methods/lambert_w.md#wright_omega`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn wright_omega<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    finish(omega64(x.to_f64()))
}

/// `omega'(x) = omega / (1 + omega)`, the derivative of the Wright omega function.
///
/// # Usage
///
/// The plain call is `wright_omega_prime(x)` with a dimensionless real `x`. The value is in `(0, 1)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x`.
///
/// # Examples
///
/// ```
/// let d = ricemath_special::lambert_w::wright_omega_prime(1.0_f64).unwrap();
/// assert!((d - 0.5).abs() < 1e-15); // omega(1) = 1
/// ```
///
/// # See also
///
/// - [`wright_omega`]: the function.
///
/// # References
///
/// Method: `docs/methods/lambert_w.md#wright_omega_prime`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn wright_omega_prime<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    let w = omega64(x.to_f64());
    finish(w / (1.0 + w))
}

const W0_RULE: Rule = Rule {
    plain64: lambert_w0::<f64>,
    deriv: |x, _| slope(&sol0(x, distance(x)), x).unwrap_or(f64::INFINITY),
    range: None,
    poles: false,
};

const WM1_RULE: Rule = Rule {
    plain64: lambert_wm1::<f64>,
    deriv: |x, _| slope(&solm1(x, distance(x)), x).unwrap_or(f64::INFINITY),
    range: None,
    poles: false,
};

const OMEGA_RULE: Rule = Rule {
    plain64: wright_omega::<f64>,
    deriv: |_, y| y / (1.0 + y),
    range: None,
    poles: false,
};

/// [`lambert_w0`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// Pass one [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// is `|W0'(x)| * std_dev`. At `x = -1/e` the slope is infinite: an `Unavailable` error.
///
/// # Errors
///
/// The plain error of [`lambert_w0`], or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::lambert_w::{lambert_w0, lambert_w0_u};
/// let r = lambert_w0_u(Measured::new(1.0_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), lambert_w0(1.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`lambert_w0`]: the plain call.
///
/// # References
///
/// Same method and sources as [`lambert_w0`]; method: `docs/methods/lambert_w.md#lambert_w0`.
pub fn lambert_w0_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, lambert_w0::<T>, &W0_RULE)
}

/// [`lambert_wm1`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// Pass one [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// is `|W-1'(x)| * std_dev`. At `x = -1/e` the slope is infinite: an `Unavailable` error.
///
/// # Errors
///
/// The plain error of [`lambert_wm1`], or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::lambert_w::{lambert_wm1, lambert_wm1_u};
/// let r = lambert_wm1_u(Measured::new(-0.25_f64, 0.001).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), lambert_wm1(-0.25_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`lambert_wm1`]: the plain call.
///
/// # References
///
/// Same method and sources as [`lambert_wm1`]; method: `docs/methods/lambert_w.md#lambert_wm1`.
pub fn lambert_wm1_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, lambert_wm1::<T>, &WM1_RULE)
}

/// [`wright_omega`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// Pass one [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// is `omega / (1 + omega) * std_dev`.
///
/// # Errors
///
/// The plain error of [`wright_omega`].
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::lambert_w::wright_omega_u;
/// let r = wright_omega_u(Measured::new(1.0_f64, 0.01).unwrap()).unwrap();
/// assert!((r.std_dev - 0.005).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`wright_omega`]: the plain call.
///
/// # References
///
/// Same method and sources as [`wright_omega`]; method: `docs/methods/lambert_w.md#wright_omega`.
pub fn wright_omega_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, wright_omega::<T>, &OMEGA_RULE)
}

#[rustfmt::skip]
#[path = "generated/lambert_w.rs"]
mod forms;
pub use forms::*;
