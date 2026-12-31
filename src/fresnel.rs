//! Fresnel integrals `C(x)`, `S(x)` and the auxiliary functions `f(x)`, `g(x)` of real argument.
//!
//! Method (written from the definitions of DLMF 7.2, read via the task text; no library code was
//! read). The power series come from term-by-term integration (derived for the task), with
//! `w = pi x^2 / 2`:
//!
//! ```text
//! C(x) = x sum_{n>=0} (-1)^n w^(2n) / ((2n)! (4n+1))
//! S(x) = x sum_{n>=0} (-1)^n w^(2n+1) / ((2n+1)! (4n+3))
//! ```
//!
//! For `x < 1`, `f` and `g` are direct Chebyshev fits (the definition cancels). For `x >= 1` the auxiliary functions `f` and `g` (7.2.10, 7.2.11) are Chebyshev fits made by
//! `tools/oracle/gen_fresnel_trig.py`, and `C = 1/2 + f sin w - g cos w`,
//! `S = 1/2 - f cos w - g sin w` (7.2.10 and 7.2.11 solved for them). `w` is reduced modulo 2
//! with a double-double `x^2`. For `|x| >= 1e17` the result is `+-1/2` to full precision.
//! Work is done in `f64`; the result is rounded to the type. `C` and `S` are odd.

use crate::error::{Error, check_finite, check_non_negative};
use crate::float::Float;
use crate::fresnel_trig_consts as k;
use crate::gamma::{cos_pi, sin_pi};
use crate::trig_integrals::fitted;
use crate::uncertain::{
    Measured, Propagated, Rule, Uncertain, UncertainError, unary, unary_propagate,
};
use core::f64::consts::{FRAC_PI_2, PI};

/// Below this `x` the power series is used.
const SERIES_LIMIT: f64 = 1.0;
/// From this `x` the auxiliary terms are below `1e-17` of `1/2`.
const HALF_LIMIT: f64 = 1e17;

fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let split = |x: f64| {
        let c = 134_217_729.0 * x;
        let hi = c - (c - x);
        (hi, x - hi)
    };
    let p = a * b;
    let (ah, al) = split(a);
    let (bh, bl) = split(b);
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

/// `(sin(pi x^2/2), cos(pi x^2/2))` for `0 <= x < 1e150`.
fn sin_cos_w(x: f64) -> (f64, f64) {
    let (p, e) = two_prod(x, x);
    let (hi, lo) = (0.5 * p, 0.5 * e);
    let r = hi - 2.0 * Float::floor(0.5 * hi);
    let angle = r + lo;
    (sin_pi(angle), cos_pi(angle))
}

fn series(x: f64) -> (f64, f64) {
    let w = FRAC_PI_2 * x * x;
    let w2 = w * w;
    let (mut tc, mut sc) = (1.0, 1.0);
    let (mut ts, mut ss) = (w, w / 3.0);
    for n in 1..60 {
        let m = f64::from(2 * n);
        let q = f64::from(4 * n);
        tc *= -w2 / ((m - 1.0) * m);
        sc += tc / (q + 1.0);
        ts *= -w2 / (m * (m + 1.0));
        ss += ts / (q + 3.0);
        if tc.abs() <= 1e-19 * sc.abs() && ts.abs() <= 1e-19 * ss.abs() {
            break;
        }
    }
    (x * ss, x * sc)
}

fn aux_f(x: f64) -> f64 {
    fitted(&k::FRESNEL_EDGES, &k::FRESNEL_C0, k::FRESNEL_T0, 4, x) / (PI * x)
}
fn aux_g(x: f64) -> f64 {
    fitted(&k::FRESNEL_EDGES, &k::FRESNEL_C1, k::FRESNEL_T1, 4, x) / (PI * x) / (PI * x) / x
}

/// `(S, C)` for `x >= 0`.
fn pair(x: f64) -> (f64, f64) {
    if x < SERIES_LIMIT {
        return series(x);
    }
    if x >= HALF_LIMIT {
        return (0.5, 0.5);
    }
    let (sn, cs) = sin_cos_w(x);
    let (f, g) = (aux_f(x), aux_g(x));
    (0.5 - f * cs - g * sn, 0.5 + f * sn - g * cs)
}

/// `f` for `0 <= x < 1`, a direct fit (the definition cancels).
fn small_f(x: f64) -> f64 {
    fitted(&k::FSMALL_EDGES, &k::FSMALL_C0, &[], 1, x)
}
/// `g` for `0 <= x < 1`, a direct fit.
fn small_g(x: f64) -> f64 {
    fitted(&k::FSMALL_EDGES, &k::FSMALL_C1, &[], 1, x)
}

/// The Fresnel integral `C(x) = integral from 0 to x of cos(pi t^2/2) dt`, an odd function.
///
/// # Usage
///
/// The input `x` is a dimensionless real. Valid range: all finite `x`. `C(x)` goes to `1/2` for
/// `x -> +infinity` (DLMF 7.2.7, 7.2.9, via the task text). Measured relative error: below 4 ulp.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_special::fresnel::fresnel_c;
/// assert!((fresnel_c(1.0_f64).unwrap() - 0.779_893_400_376_822_8).abs() < 1e-14);
/// assert_eq!(fresnel_c(-0.0_f64).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// - [`fresnel_s`]: the sine integral.
/// - [`fresnel`]: both together.
///
/// # References
///
/// Method: `docs/methods/fresnel.md#fresnel_c`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 7.2.7-7.2.11; read through another work; role: formula)
pub fn fresnel_c<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    let v = x.to_f64();
    Ok(T::from_f64(pair(v.abs()).1.copysign(v)))
}

/// The Fresnel integral `S(x) = integral from 0 to x of sin(pi t^2/2) dt`, an odd function.
///
/// # Usage
///
/// The input `x` is a dimensionless real. Valid range: all finite `x`. `S(x)` goes to `1/2` for
/// `x -> +infinity` (DLMF 7.2.8, 7.2.9, via the task text).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_special::fresnel::fresnel_s;
/// assert!((fresnel_s(1.0_f64).unwrap() - 0.438_259_147_390_354_77).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`fresnel_c`]: the cosine integral.
/// - [`fresnel`]: both together.
///
/// # References
///
/// Method: `docs/methods/fresnel.md#fresnel_s`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 7.2.7-7.2.11; read through another work; role: formula)
pub fn fresnel_s<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    let v = x.to_f64();
    Ok(T::from_f64(pair(v.abs()).0.copysign(v)))
}

/// The pair `(S(x), C(x))` of the Fresnel integrals, both odd in `x`.
///
/// # Usage
///
/// The input `x` is a dimensionless real. Valid range: all finite `x`. The order of the pair is
/// `(S, C)`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_special::fresnel::fresnel;
/// let (s, c) = fresnel(2.5_f64).unwrap();
/// assert!((s - 0.619_181_755_819_592_9).abs() < 1e-14);
/// assert!((c - 0.457_413_009_641_777_05).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`fresnel_c`]: `C` alone.
/// - [`fresnel_s`]: `S` alone.
///
/// # References
///
/// Method: `docs/methods/fresnel.md#fresnel`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 7.2.7-7.2.11; read through another work; role: formula)
pub fn fresnel<T: Float>(x: T) -> Result<(T, T), Error> {
    check_finite("x", x)?;
    let v = x.to_f64();
    let (s, c) = pair(v.abs());
    Ok((T::from_f64(s.copysign(v)), T::from_f64(c.copysign(v))))
}

/// The auxiliary function `f(x) = (1/2 - S(x)) cos(pi x^2/2) - (1/2 - C(x)) sin(pi x^2/2)`, `x >= 0`.
///
/// # Usage
///
/// The input `x` is a dimensionless real, finite and at least 0. `f(0) = 1/2` and `f(x)` goes to
/// `1/(pi x)` for large `x` (DLMF 7.2.10, via the task text).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN, infinite or negative.
///
/// # Examples
///
/// ```
/// use ricemath_special::fresnel::fresnel_f;
/// assert_eq!(fresnel_f(0.0_f64).unwrap(), 0.5);
/// assert!((fresnel_f(100.0_f64).unwrap() * core::f64::consts::PI * 100.0 - 1.0).abs() < 1e-6);
/// ```
///
/// # See also
///
/// - [`fresnel_g`]: the companion `g`.
///
/// # References
///
/// Method: `docs/methods/fresnel.md#fresnel_f`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 7.2.7-7.2.11; read through another work; role: formula)
pub fn fresnel_f<T: Float>(x: T) -> Result<T, Error> {
    check_non_negative("x", x)?;
    let v = x.to_f64();
    Ok(T::from_f64(if v < SERIES_LIMIT {
        small_f(v)
    } else {
        aux_f(v)
    }))
}

/// The auxiliary function `g(x) = (1/2 - C(x)) cos(pi x^2/2) + (1/2 - S(x)) sin(pi x^2/2)`, `x >= 0`.
///
/// # Usage
///
/// The input `x` is a dimensionless real, finite and at least 0. `g(0) = 1/2` and `g(x)` goes to
/// `1/(pi^2 x^3)` for large `x` (DLMF 7.2.11, via the task text).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN, infinite or negative.
///
/// # Examples
///
/// ```
/// use ricemath_special::fresnel::fresnel_g;
/// assert_eq!(fresnel_g(0.0_f64).unwrap(), 0.5);
/// ```
///
/// # See also
///
/// - [`fresnel_f`]: the companion `f`.
///
/// # References
///
/// Method: `docs/methods/fresnel.md#fresnel_g`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 7.2.7-7.2.11; read through another work; role: formula)
pub fn fresnel_g<T: Float>(x: T) -> Result<T, Error> {
    check_non_negative("x", x)?;
    let v = x.to_f64();
    Ok(T::from_f64(if v < SERIES_LIMIT {
        small_g(v)
    } else {
        aux_g(v)
    }))
}

// Uncertain forms: C' = cos(pi x^2/2), S' = sin(pi x^2/2).

const FRESNEL_C_RULE: Rule = Rule {
    plain64: fresnel_c::<f64>,
    deriv: |x, _y| sin_cos_w(x.abs()).1,
    range: None,
    poles: false,
};
const FRESNEL_S_RULE: Rule = Rule {
    plain64: fresnel_s::<f64>,
    deriv: |x, _y| sin_cos_w(x.abs()).0,
    range: None,
    poles: false,
};

/// [`fresnel_c`] with a [`Measured`] argument.
///
/// # Usage
///
/// One [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// comes from the exact derivative of the integrand (cos(pi x^2/2)).
///
/// # Errors
///
/// The plain error of [`fresnel_c`], `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::fresnel::{fresnel_c, fresnel_c_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = fresnel_c_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), fresnel_c(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`fresnel_c`]: the plain call.
/// - [`fresnel_c_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`fresnel_c`]; method: `docs/methods/fresnel.md#fresnel_c`.
pub fn fresnel_c_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, fresnel_c::<T>, &FRESNEL_C_RULE)
}

/// [`fresnel_c`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the derivative of the integrand. A matrix that is not symmetric, has a
/// diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`fresnel_c_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::fresnel::fresnel_c_propagate;
/// let p = fresnel_c_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`fresnel_c_u`]: the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`fresnel_c`]; method: `docs/methods/fresnel.md#fresnel_c`.
pub fn fresnel_c_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, fresnel_c::<T>, &FRESNEL_C_RULE)
}

/// [`fresnel_s`] with a [`Measured`] argument.
///
/// # Usage
///
/// One [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// comes from the exact derivative of the integrand (sin(pi x^2/2)).
///
/// # Errors
///
/// The plain error of [`fresnel_s`], `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::fresnel::{fresnel_s, fresnel_s_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = fresnel_s_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), fresnel_s(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`fresnel_s`]: the plain call.
/// - [`fresnel_s_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`fresnel_s`]; method: `docs/methods/fresnel.md#fresnel_s`.
pub fn fresnel_s_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, fresnel_s::<T>, &FRESNEL_S_RULE)
}

/// [`fresnel_s`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the derivative of the integrand. A matrix that is not symmetric, has a
/// diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`fresnel_s_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::fresnel::fresnel_s_propagate;
/// let p = fresnel_s_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`fresnel_s_u`]: the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`fresnel_s`]; method: `docs/methods/fresnel.md#fresnel_s`.
pub fn fresnel_s_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, fresnel_s::<T>, &FRESNEL_S_RULE)
}

#[rustfmt::skip]
#[path = "generated/fresnel.rs"]
mod forms;
pub use forms::*;

/// [`fresnel`] for measured inputs, with an independent uncertainty for each output.
///
/// # Usage
/// First-order propagation for independent inputs; the values are those of [`fresnel`], bit for bit.
/// Outputs share the same uncertain inputs; their standard deviations do not imply that the
/// outputs are independent.
///
/// # Errors
/// Those of the plain function, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::fresnel::fresnel_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.0.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`fresnel`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#fresnel_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn fresnel_u<T: Float>(
    x: Measured<T>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    let plain = fresnel(x.value())?;
    let mut r0 = fresnel_s_u(x)?;
    r0.value = plain.0;
    let mut r1 = fresnel_c_u(x)?;
    r1.value = plain.1;
    Ok((r0, r1))
}
