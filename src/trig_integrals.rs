//! Sine, cosine, hyperbolic sine and hyperbolic cosine integrals of real argument, `Si`, `Ci`,
//! `Shi`, `Chi`, `Cin`, `si` and the auxiliary functions `f` and `g`.
//!
//! Method (written from the definitions of DLMF 6.2, read via the task text; no library code was
//! read). The power series come from term-by-term integration (derived for the task):
//!
//! ```text
//! Si(x)  = sum_{n>=0} (-1)^n x^(2n+1) / ((2n+1) (2n+1)!)
//! Cin(x) = sum_{n>=1} (-1)^(n+1) x^(2n) / (2n (2n)!),   Ci(x) = -Cin(x) + ln x + gamma
//! Shi(x) = sum_{n>=0} x^(2n+1) / ((2n+1) (2n+1)!)
//! Chi(x) = gamma + ln x + sum_{n>=1} x^(2n) / (2n (2n)!)
//! ```
//!
//! Large `x` (`x >= 5` for `Si`, `x >= 1` for `Ci`, where the series would lose absolute accuracy): the auxiliary functions `f` and `g` (6.2.17, 6.2.18) are
//! fitted by Chebyshev series made by `tools/oracle/gen_fresnel_trig.py`, and
//! `Ci = f sin x - g cos x`, `Si = pi/2 - f cos x - g sin x` (6.2.17 and 6.2.18 solved for them).
//! For `x >= 4`, `Shi` and `Chi` are `(Ei(x) -+ E1(x))/2`, with `Ei` from a fitted series of
//! `x exp(-x) Ei(x)`. Work is done in `f64`; the result is rounded to the type.
//! Units: the argument is a dimensionless real. Odd and even rules are in each function.

use crate::error::{Error, check_finite, value};
use crate::float::Float;
use crate::fresnel_trig_consts as k;
use crate::generated::consts::EULER_GAMMA;
use crate::uncertain::{
    Measured, Propagated, Rule, Uncertain, UncertainError, unary, unary_propagate,
};
use core::f64::consts::{FRAC_PI_2, PI};

/// Below this `x` the power series of `Si`, `Ci` is used (less than 1 digit lost).
const SERIES_LIMIT: f64 = 5.0;
/// Below this `x` the power series of `Shi`, `Chi` is used.
const HYPERBOLIC_LIMIT: f64 = 4.0;
/// Start of the fitted auxiliary functions.
const AUX_START: f64 = 1.0;
/// Above this `x` the term `E1(x)` is below `1e-30` of `Ei(x)`.
const E1_LIMIT: f64 = 40.0;

fn sin64(x: f64) -> f64 {
    Float::sin(x)
}
fn cos64(x: f64) -> f64 {
    Float::cos(x)
}

/// Clenshaw sum of the Chebyshev series `c` at `t`.
pub(crate) fn clenshaw(c: &[f64], t: f64) -> f64 {
    let Some((&first, rest)) = c.split_first() else {
        return 0.0;
    };
    let (mut b1, mut b2) = (0.0, 0.0);
    for &a in rest.iter().rev() {
        let b0 = 2.0 * t * b1 - b2 + a;
        b2 = b1;
        b1 = b0;
    }
    t * b1 - b2 + first
}

/// Value of a fitted family at `x >= edges[0]`: an interval series, or the tail in `u = x^-power`.
pub(crate) fn fitted(edges: &[f64], rows: &[&[f64]], tail: &[f64], power: u32, x: f64) -> f64 {
    for (w, row) in edges.windows(2).zip(rows) {
        if let [a, b] = *w {
            if x < b {
                return clenshaw(row, (2.0 * x - a - b) / (b - a));
            }
        }
    }
    let edge = edges.last().copied().unwrap_or(f64::NAN);
    let inv = |x: f64| 1.0 / x;
    let (u, umax) = match power {
        1 => (inv(x), inv(edge)),
        2 => (inv(x) * inv(x), inv(edge) * inv(edge)),
        _ => {
            let (a, b) = (inv(x) * inv(x), inv(edge) * inv(edge));
            (a * a, b * b)
        }
    };
    clenshaw(tail, 2.0 * u / umax - 1.0)
}

fn aux_f(x: f64) -> f64 {
    fitted(&k::TRIG_EDGES, &k::TRIG_C0, k::TRIG_T0, 2, x) / x
}
fn aux_g(x: f64) -> f64 {
    fitted(&k::TRIG_EDGES, &k::TRIG_C1, k::TRIG_T1, 2, x) / x / x
}

fn si_series(x: f64) -> f64 {
    let x2 = x * x;
    let (mut t, mut sum) = (1.0, 1.0);
    for n in 1..60 {
        let m = f64::from(2 * n);
        t *= -x2 / (m * (m + 1.0));
        sum += t / (m + 1.0);
        if t.abs() <= 1e-19 * sum.abs() {
            break;
        }
    }
    x * sum
}

fn cin_series(x: f64) -> f64 {
    let x2 = x * x;
    let (mut t, mut sum) = (1.0, 0.0);
    for n in 1..60 {
        let m = f64::from(2 * n);
        t *= -x2 / ((m - 1.0) * m);
        sum -= t / m;
        if t.abs() <= 1e-19 * sum.abs() {
            break;
        }
    }
    sum
}

fn shi_series(x: f64) -> f64 {
    let x2 = x * x;
    let (mut t, mut sum) = (1.0, 1.0);
    for n in 1..60 {
        let m = f64::from(2 * n);
        t *= x2 / (m * (m + 1.0));
        sum += t / (m + 1.0);
        if t <= 1e-19 * sum {
            break;
        }
    }
    x * sum
}

fn chin_series(x: f64) -> f64 {
    let x2 = x * x;
    let (mut t, mut sum) = (1.0, 0.0);
    for n in 1..60 {
        let m = f64::from(2 * n);
        t *= x2 / ((m - 1.0) * m);
        sum += t / m;
        if t <= 1e-19 * sum {
            break;
        }
    }
    sum
}

/// `Si(x)` for `x >= 0`.
fn si_pos(x: f64) -> f64 {
    if x < SERIES_LIMIT {
        si_series(x)
    } else {
        FRAC_PI_2 - aux_f(x) * cos64(x) - aux_g(x) * sin64(x)
    }
}

/// `si(x) = Si(x) - pi/2` for `x >= 0`, without cancellation.
fn small_si_pos(x: f64) -> f64 {
    if x < AUX_START {
        si_series(x) - FRAC_PI_2
    } else {
        -aux_f(x) * cos64(x) - aux_g(x) * sin64(x)
    }
}

/// `Cin(x)` for `x > 0`.
fn cin_pos(x: f64) -> f64 {
    if x < SERIES_LIMIT {
        cin_series(x)
    } else {
        EULER_GAMMA + Float::ln(x) - ci_pos(x)
    }
}

/// `Ci(x)` for `x > 0`.
fn ci_pos(x: f64) -> f64 {
    if x < AUX_START {
        EULER_GAMMA + Float::ln(x) - cin_series(x)
    } else {
        aux_f(x) * sin64(x) - aux_g(x) * cos64(x)
    }
}

/// `x exp(-x) Ei(x)` times `exp(x) / x`, as `(scale, exp(x))` split so that no half overflows.
fn ei_scaled(x: f64) -> f64 {
    fitted(&k::EI_EDGES, &k::EI_C0, k::EI_T0, 1, x)
}

/// `(Ei(x) + sign E1(x)) / 2` for `x >= 4`; may be infinite.
fn hyper_big(x: f64, sign: f64) -> f64 {
    let half = Float::exp(0.5 * x);
    let ei_half = half * ei_scaled(x) / (2.0 * x);
    let main = ei_half * half;
    if x >= E1_LIMIT {
        return main;
    }
    let e1 = crate::incomplete_gamma::expint_e1::<f64>(x).unwrap_or(0.0);
    main + sign * 0.5 * e1
}

fn shi_pos(x: f64) -> f64 {
    if x < HYPERBOLIC_LIMIT {
        shi_series(x)
    } else {
        hyper_big(x, 1.0)
    }
}

fn chi_pos(x: f64) -> f64 {
    if x < HYPERBOLIC_LIMIT {
        EULER_GAMMA + Float::ln(x) + chin_series(x)
    } else {
        hyper_big(x, -1.0)
    }
}

fn not_positive(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "must be finite and greater than 0",
    }
}

fn positive<T: Float>(x: T) -> Result<f64, Error> {
    if x.is_finite() && x > T::ZERO {
        Ok(x.to_f64())
    } else {
        Err(not_positive("x"))
    }
}

/// The sine integral `Si(x) = integral from 0 to x of sin(t)/t dt`, an odd function.
///
/// # Usage
///
/// The input `x` is a dimensionless real. Valid range: all finite `x`. `Si(x)` goes to `pi/2` for
/// `x -> +infinity`. Small `|x|` uses the power series, large `|x|` the auxiliary functions
/// (DLMF 6.2.9 and 6.2.17, via the task text). Measured relative error: below 4 ulp.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::sin_integral;
/// assert_eq!(sin_integral(0.0_f64).unwrap(), 0.0);
/// assert!((sin_integral(1.0_f64).unwrap() - 0.946_083_070_367_183).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`sin_integral_si`]: `Si(x) - pi/2` without cancellation.
/// - [`cos_integral`]: the cosine integral.
///
/// # References
///
/// Method: `docs/methods/trig_integrals.md#sin_integral`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.9-6.2.18; read through another work; role: formula)
pub fn sin_integral<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    let v = x.to_f64();
    Ok(T::from_f64(si_pos(v.abs()).copysign(v)))
}

/// The shifted sine integral `si(x) = Si(x) - pi/2`.
///
/// # Usage
///
/// The input `x` is a dimensionless real. Valid range: all finite `x`. For large positive `x` the
/// value is computed without the cancellation of `Si(x) - pi/2`. `si(-x) = -si(x) - pi`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::sin_integral_si;
/// assert!((sin_integral_si(10.0_f64).unwrap() - (1.658_347_594_218_874 - core::f64::consts::FRAC_PI_2)).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`sin_integral`]: the sine integral itself.
///
/// # References
///
/// Method: `docs/methods/trig_integrals.md#sin_integral_si`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.9-6.2.18; read through another work; role: formula)
pub fn sin_integral_si<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    let v = x.to_f64();
    let r = if v >= 0.0 {
        small_si_pos(v)
    } else {
        -small_si_pos(-v) - PI
    };
    Ok(T::from_f64(r))
}

/// The cosine integral `Ci(x) = -integral from x to infinity of cos(t)/t dt` for `x > 0`.
///
/// # Usage
///
/// The input `x` is a dimensionless real, finite and greater than 0. `Ci(x)` goes to 0 for
/// `x -> +infinity` and has a first zero near 0.6165; near a zero the error is absolute, below
/// `2e-16` (DLMF 6.2.11, 6.2.13, via the task text).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN, infinite, zero or negative.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::cos_integral;
/// assert!((cos_integral(1.0_f64).unwrap() - 0.337_403_922_900_968).abs() < 1e-14);
/// assert!(cos_integral(0.0_f64).is_err());
/// ```
///
/// # See also
///
/// - [`cos_integral_cin`]: the entire function `Cin`, defined for all `x`.
/// - [`sin_cos_integral`]: `Si` and `Ci` together.
///
/// # References
///
/// Method: `docs/methods/trig_integrals.md#cos_integral`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.9-6.2.18; read through another work; role: formula)
pub fn cos_integral<T: Float>(x: T) -> Result<T, Error> {
    Ok(T::from_f64(ci_pos(positive(x)?)))
}

/// The entire cosine integral `Cin(x) = integral from 0 to x of (1 - cos t)/t dt`, an even function.
///
/// # Usage
///
/// The input `x` is a dimensionless real. Valid range: all finite `x`. `Cin(x) = -Ci(x) + ln x +
/// gamma` for `x > 0` (DLMF 6.2.12, 6.2.13, via the task text).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::cos_integral_cin;
/// assert_eq!(cos_integral_cin(0.0_f64).unwrap(), 0.0);
/// assert_eq!(cos_integral_cin(-2.0_f64).unwrap(), cos_integral_cin(2.0_f64).unwrap());
/// ```
///
/// # See also
///
/// - [`cos_integral`]: the cosine integral for positive `x`.
///
/// # References
///
/// Method: `docs/methods/trig_integrals.md#cos_integral_cin`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.9-6.2.18; read through another work; role: formula)
pub fn cos_integral_cin<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    let v = x.to_f64().abs();
    Ok(T::from_f64(if v == 0.0 { 0.0 } else { cin_pos(v) }))
}

/// The hyperbolic sine integral `Shi(x) = integral from 0 to x of sinh(t)/t dt`, an odd function.
///
/// # Usage
///
/// The input `x` is a dimensionless real. Valid range: finite `x` with `|x|` below about 713;
/// above that the result is not finite (DLMF 6.2.15, via the task text).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
/// - [`Error::NoValue`]: the result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::sinh_integral;
/// assert!((sinh_integral(1.0_f64).unwrap() - 1.057_250_875_375_728_5).abs() < 1e-14);
/// assert!(sinh_integral(800.0_f64).is_err());
/// ```
///
/// # See also
///
/// - [`cosh_integral`]: the hyperbolic cosine integral.
///
/// # References
///
/// Method: `docs/methods/trig_integrals.md#sinh_integral`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.9-6.2.18; read through another work; role: formula)
pub fn sinh_integral<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    let v = x.to_f64();
    value(T::from_f64(shi_pos(v.abs()).copysign(v)))
}

/// The hyperbolic cosine integral `Chi(x) = gamma + ln x + integral from 0 to x of (cosh t - 1)/t dt`.
///
/// # Usage
///
/// The input `x` is a dimensionless real, finite and greater than 0. `Chi` has a zero near 0.5238
/// where the error is absolute, below `2e-16`. Above about 713 the result is not finite
/// (DLMF 6.2.16, via the task text).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN, infinite, zero or negative.
/// - [`Error::NoValue`]: the result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::cosh_integral;
/// assert!((cosh_integral(1.0_f64).unwrap() - 0.837_866_940_980_208).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`sinh_integral`]: the hyperbolic sine integral.
///
/// # References
///
/// Method: `docs/methods/trig_integrals.md#cosh_integral`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.9-6.2.18; read through another work; role: formula)
pub fn cosh_integral<T: Float>(x: T) -> Result<T, Error> {
    value(T::from_f64(chi_pos(positive(x)?)))
}

/// The pair `(Si(x), Ci(x))` for `x > 0`.
///
/// # Usage
///
/// The input `x` is a dimensionless real, finite and greater than 0. The values are those of
/// [`sin_integral`] and [`cos_integral`].
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN, infinite, zero or negative.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::sin_cos_integral;
/// let (si, ci) = sin_cos_integral(1.0_f64).unwrap();
/// assert!((si - 0.946_083_070_367_183).abs() < 1e-14 && (ci - 0.337_403_922_900_968).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`sin_integral`]: `Si` alone.
/// - [`cos_integral`]: `Ci` alone.
///
/// # References
///
/// Method: `docs/methods/trig_integrals.md#sin_cos_integral`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.9-6.2.18; read through another work; role: formula)
pub fn sin_cos_integral<T: Float>(x: T) -> Result<(T, T), Error> {
    let v = positive(x)?;
    Ok((T::from_f64(si_pos(v)), T::from_f64(ci_pos(v))))
}

/// The auxiliary function `f(x) = Ci(x) sin x - si(x) cos x` for `x > 0`.
///
/// # Usage
///
/// The input `x` is a dimensionless real, finite and greater than 0. `f(x)` is smooth and goes to
/// `1/x` for large `x` (DLMF 6.2.17, via the task text).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN, infinite, zero or negative.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::trig_integral_f;
/// assert!((trig_integral_f(100.0_f64).unwrap() * 100.0 - 1.0).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - [`trig_integral_g`]: the companion `g`.
///
/// # References
///
/// Method: `docs/methods/trig_integrals.md#trig_integral_f`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.17-6.2.18; read through another work; role: formula)
pub fn trig_integral_f<T: Float>(x: T) -> Result<T, Error> {
    let v = positive(x)?;
    let r = if v >= AUX_START {
        aux_f(v)
    } else {
        ci_pos(v) * sin64(v) - small_si_pos(v) * cos64(v)
    };
    Ok(T::from_f64(r))
}

/// The auxiliary function `g(x) = -Ci(x) cos x - si(x) sin x` for `x > 0`.
///
/// # Usage
///
/// The input `x` is a dimensionless real, finite and greater than 0. `g(x)` is smooth and goes to
/// `1/x^2` for large `x` (DLMF 6.2.18, via the task text).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN, infinite, zero or negative.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::trig_integral_g;
/// assert!((trig_integral_g(100.0_f64).unwrap() * 1e4 - 1.0).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - [`trig_integral_f`]: the companion `f`.
///
/// # References
///
/// Method: `docs/methods/trig_integrals.md#trig_integral_g`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.17-6.2.18; read through another work; role: formula)
pub fn trig_integral_g<T: Float>(x: T) -> Result<T, Error> {
    let v = positive(x)?;
    let r = if v >= AUX_START {
        aux_g(v)
    } else {
        -ci_pos(v) * cos64(v) - small_si_pos(v) * sin64(v)
    };
    Ok(T::from_f64(r))
}

// Uncertain forms: Si' = sin x / x (1 at 0), Ci' = cos x / x, Shi' = sinh x / x (1 at 0),
// Chi' = cosh x / x.

fn sinh_over_x(x: f64) -> f64 {
    if x == 0.0 {
        return 1.0;
    }
    let em1 = Float::exp_m1(x);
    em1.midpoint(em1 / (em1 + 1.0)) / x
}

const OPEN_LOW: Option<(&str, f64, f64)> = Some(("x", 0.0, f64::INFINITY));

const SIN_INTEGRAL_RULE: Rule = Rule {
    plain64: sin_integral::<f64>,
    deriv: |x, _y| if x == 0.0 { 1.0 } else { sin64(x) / x },
    range: None,
    poles: false,
};
const COS_INTEGRAL_RULE: Rule = Rule {
    plain64: cos_integral::<f64>,
    deriv: |x, _y| cos64(x) / x,
    range: OPEN_LOW,
    poles: false,
};
const SINH_INTEGRAL_RULE: Rule = Rule {
    plain64: sinh_integral::<f64>,
    deriv: |x, _y| sinh_over_x(x),
    range: None,
    poles: false,
};
const COSH_INTEGRAL_RULE: Rule = Rule {
    plain64: cosh_integral::<f64>,
    deriv: |x, _y| chi_slope(x),
    range: OPEN_LOW,
    poles: false,
};

/// `cosh(x) / x`, without overflow before the final division.
fn chi_slope(x: f64) -> f64 {
    let half = Float::exp(0.5 * x);
    (half * 0.5 / x) * half + 0.5 / (half * half * x)
}

/// [`sin_integral`] with a [`Measured`] argument.
///
/// # Usage
///
/// One [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// comes from the exact derivative of the integrand (sin(x)/x).
///
/// # Errors
///
/// The plain error of [`sin_integral`], `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::trig_integrals::{sin_integral, sin_integral_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = sin_integral_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), sin_integral(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`sin_integral`]: the plain call.
/// - [`sin_integral_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`sin_integral`]; method: `docs/methods/trig_integrals.md#sin_integral`.
pub fn sin_integral_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, sin_integral::<T>, &SIN_INTEGRAL_RULE)
}

/// [`sin_integral`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the derivative of the integrand. A matrix that is not symmetric, has a
/// diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`sin_integral_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::sin_integral_propagate;
/// let p = sin_integral_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`sin_integral_u`]: the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`sin_integral`]; method: `docs/methods/trig_integrals.md#sin_integral`.
pub fn sin_integral_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(
        value,
        std_dev,
        correlation,
        sin_integral::<T>,
        &SIN_INTEGRAL_RULE,
    )
}

/// [`cos_integral`] with a [`Measured`] argument.
///
/// # Usage
///
/// One [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// comes from the exact derivative of the integrand (cos(x)/x).
///
/// # Errors
///
/// The plain error of [`cos_integral`], `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::trig_integrals::{cos_integral, cos_integral_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = cos_integral_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), cos_integral(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`cos_integral`]: the plain call.
/// - [`cos_integral_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`cos_integral`]; method: `docs/methods/trig_integrals.md#cos_integral`.
pub fn cos_integral_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, cos_integral::<T>, &COS_INTEGRAL_RULE)
}

/// [`cos_integral`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the derivative of the integrand. A matrix that is not symmetric, has a
/// diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`cos_integral_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::cos_integral_propagate;
/// let p = cos_integral_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`cos_integral_u`]: the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`cos_integral`]; method: `docs/methods/trig_integrals.md#cos_integral`.
pub fn cos_integral_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(
        value,
        std_dev,
        correlation,
        cos_integral::<T>,
        &COS_INTEGRAL_RULE,
    )
}

/// [`sinh_integral`] with a [`Measured`] argument.
///
/// # Usage
///
/// One [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// comes from the exact derivative of the integrand (sinh(x)/x).
///
/// # Errors
///
/// The plain error of [`sinh_integral`], `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::trig_integrals::{sinh_integral, sinh_integral_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = sinh_integral_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), sinh_integral(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`sinh_integral`]: the plain call.
/// - [`sinh_integral_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`sinh_integral`]; method: `docs/methods/trig_integrals.md#sinh_integral`.
pub fn sinh_integral_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, sinh_integral::<T>, &SINH_INTEGRAL_RULE)
}

/// [`sinh_integral`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the derivative of the integrand. A matrix that is not symmetric, has a
/// diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`sinh_integral_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::sinh_integral_propagate;
/// let p = sinh_integral_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`sinh_integral_u`]: the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`sinh_integral`]; method: `docs/methods/trig_integrals.md#sinh_integral`.
pub fn sinh_integral_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(
        value,
        std_dev,
        correlation,
        sinh_integral::<T>,
        &SINH_INTEGRAL_RULE,
    )
}

/// [`cosh_integral`] with a [`Measured`] argument.
///
/// # Usage
///
/// One [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// comes from the exact derivative of the integrand (cosh(x)/x).
///
/// # Errors
///
/// The plain error of [`cosh_integral`], `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::trig_integrals::{cosh_integral, cosh_integral_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = cosh_integral_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), cosh_integral(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`cosh_integral`]: the plain call.
/// - [`cosh_integral_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`cosh_integral`]; method: `docs/methods/trig_integrals.md#cosh_integral`.
pub fn cosh_integral_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, cosh_integral::<T>, &COSH_INTEGRAL_RULE)
}

/// [`cosh_integral`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the derivative of the integrand. A matrix that is not symmetric, has a
/// diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`cosh_integral_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::trig_integrals::cosh_integral_propagate;
/// let p = cosh_integral_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`cosh_integral_u`]: the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`cosh_integral`]; method: `docs/methods/trig_integrals.md#cosh_integral`.
pub fn cosh_integral_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(
        value,
        std_dev,
        correlation,
        cosh_integral::<T>,
        &COSH_INTEGRAL_RULE,
    )
}

#[rustfmt::skip]
#[path = "generated/trig_integrals.rs"]
mod forms;
pub use forms::*;

/// [`sin_cos_integral`] for measured inputs, with an independent uncertainty for each output.
///
/// # Usage
/// First-order propagation for independent inputs; the values are those of [`sin_cos_integral`], bit for bit.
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
/// let r = ricemath_special::trig_integrals::sin_cos_integral_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.0.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`sin_cos_integral`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#sin_cos_integral_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn sin_cos_integral_u<T: Float>(
    x: Measured<T>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    let plain = sin_cos_integral(x.value())?;
    let mut r0 = sin_integral_u(x)?;
    r0.value = plain.0;
    let mut r1 = cos_integral_u(x)?;
    r1.value = plain.1;
    Ok((r0, r1))
}
