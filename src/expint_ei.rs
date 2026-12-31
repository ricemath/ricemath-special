//! The exponential integral `Ei`, the entire function `Ein` and the logarithmic integral `li`.
//!
//! Functions (all real, `T` is `f32` or `f64`; the work is done in `f64`, so an `f32` result is
//! the rounded `f64` value). The spec is `spec/expint_ei.yaml`.
//!
//! ```text
//! pub fn expint_ein<T: Float>(x: T) -> Result<T, Error>
//! pub fn expint_ei<T: Float>(x: T) -> Result<T, Error>
//! pub fn expint_ei_scaled<T: Float>(x: T) -> Result<T, Error>
//! pub fn log_integral<T: Float>(x: T) -> Result<T, Error>
//! pub fn log_integral_offset<T: Float>(x: T) -> Result<T, Error>
//! ```
//!
//! Definitions (DLMF 6.2, read: via the task text): `Ein(z) = integral_0^z (1 - e^-t)/t dt` (6.2.3);
//! `E1(z) = Ein(z) - ln z - gamma` (6.2.4); `Ei(x)` is the principal value of
//! `integral_{-inf}^x e^t/t dt` (6.2.5); `Ei(-x) = -E1(x)` (6.2.6);
//! `Ei(+-x) = -Ein(-+x) + ln x + gamma` (6.2.7); `li(x) = Ei(ln x)` (6.2.8).
//!
//! Method (derived for the task by term-by-term integration; not read from a source):
//!
//! ```text
//! Ein(x)  = sum_{k>=1} (-1)^(k+1) x^k / (k k!)           x in [-40, 2]
//! Ein(x)  = E1(x) + ln x + gamma                         x > 2   (E1 of this crate)
//! Ei(x)   = gamma + ln x + sum_{k>=1} x^k / (k k!)       0 < x <= 40, away from the zero
//! Ei(x)   = e^x / x * sum_k k! / x^k  (stop at the smallest term)    x > 40
//! Ei(x)   = -E1(-x)                                       x < 0
//! ```
//!
//! Near the zero `x0` of `Ei` (`0.25 <= x <= 0.5`) the sum cancels. There
//! `Ei(x0 + h) = e^x0 * sum_n c_n h^(n+1) / (n+1)` with `x0 c_0 = 1` and `x0 c_n + c_(n-1) = 1/n!`
//! (from `(x0 + s) * sum c_n s^n = e^s`). `h = (x - x0_hi) - x0_lo` uses the stored zero in two
//! parts, so `h` is exact to the rounding of the last subtraction. The same step with
//! centre `ln 2` and `e^(ln 2) = 2` gives `li(x) - li(2)` for `2 <= x <= 2.6`.
//!
//! Accuracy: measured against mpmath in `tests/expint_ei.rs`; see `docs/expansion/ei-and-log-integral-rs.md`.

use crate::cf::continued_fraction;
use crate::ei_consts::{EI_ZERO, EXP_EI_ZERO, EXP_EI_ZERO_REL, LI_2};
use crate::error::{Error, value};
use crate::float::Float;
use crate::generated::consts::EULER_GAMMA;
use crate::incomplete_gamma::expint_e1;
use crate::uncertain::{Measured, NRule, Propagated, Uncertain, UncertainError, nary, nary_u};

const EPS: f64 = f64::EPSILON;
const ASYMPTOTIC_FROM: f64 = 40.0;

fn bad_x(reason: &'static str) -> Error {
    Error::InvalidInput { name: "x", reason }
}

fn no_converge() -> Error {
    Error::NoConvergence {
        reason: "the series of the exponential integral did not stop",
    }
}

/// `sum_{k>=1} x^k / (k k!)` for `0 < x <= 40` (all terms positive).
fn ei_series(x: f64) -> Result<f64, Error> {
    let (mut t, mut s) = (1.0_f64, 0.0_f64);
    for k in 1..2000_u32 {
        let kf = f64::from(k);
        t *= x / kf;
        let term = t / kf;
        s += term;
        if term <= s * EPS / 4.0 {
            return Ok(s);
        }
    }
    Err(no_converge())
}

/// `sum_{k>=1} (-1)^(k+1) x^k / (k k!)` for `0 < x <= 2` (alternating).
fn ein_series(x: f64) -> Result<f64, Error> {
    let (mut t, mut s) = (1.0_f64, 0.0_f64);
    for k in 1..200_u32 {
        let kf = f64::from(k);
        t *= -x / kf;
        let term = -t / kf;
        s += term;
        if term.abs() <= s.abs() * EPS / 4.0 {
            return Ok(s);
        }
    }
    Err(no_converge())
}

/// `e^a * integral_0^d e^s / (a + s) ds` as a Taylor series in `d` (`d` small against `a`).
fn taylor_step(a: f64, ea: f64, d: f64) -> Result<f64, Error> {
    let (mut c, mut inv_fact, mut dp, mut sum) = (1.0 / a, 1.0_f64, d, 0.0_f64);
    for n in 0..300_u32 {
        let term = c * dp / f64::from(n + 1);
        sum += term;
        if n >= 2 && term.abs() <= sum.abs() * EPS / 8.0 {
            return Ok(ea * sum);
        }
        inv_fact /= f64::from(n + 1);
        c = (inv_fact - c) / a;
        dp *= d;
    }
    Err(no_converge())
}

/// `(1/x) sum_k k!/x^k`, the asymptotic series of `e^-x Ei(x)`, for `x > 40`.
fn ei_scaled_asymptotic(x: f64) -> f64 {
    let (mut t, mut s) = (1.0_f64, 1.0_f64);
    for k in 1..400_u32 {
        let next = t * f64::from(k) / x;
        if next >= t {
            break;
        }
        t = next;
        s += t;
        if t <= s * EPS / 4.0 {
            break;
        }
    }
    s / x
}

/// `Ei(x)` for finite `x > 0`; may be infinite on overflow.
fn ei_positive(x: f64) -> Result<f64, Error> {
    if (0.25..=0.5).contains(&x) {
        let h = (x - EI_ZERO.0) - EI_ZERO.1;
        return taylor_step(EI_ZERO.0, EXP_EI_ZERO, h);
    }
    if x <= ASYMPTOTIC_FROM {
        return Ok(EULER_GAMMA + libm::log(x) + ei_series(x)?);
    }
    let half = libm::exp(x / 2.0);
    Ok(ei_scaled_asymptotic(x) * half * half)
}

/// `e^y E1(y)` for finite `y > 0`.
fn e1_scaled(y: f64) -> Result<f64, Error> {
    if y < 1.0 {
        return Ok(libm::exp(y) * expint_e1::<f64>(y)?);
    }
    let f = continued_fraction(
        y + 1.0,
        |j| {
            let j = f64::from(j);
            (-j * j, y + 2.0 * j + 1.0)
        },
        200_000,
    )?;
    Ok(1.0 / f)
}

fn finite_x(x: f64) -> Result<(), Error> {
    if x.is_finite() {
        Ok(())
    } else {
        Err(bad_x("must be finite"))
    }
}

fn ei_f64(x: f64) -> Result<f64, Error> {
    finite_x(x)?;
    if x == 0.0 {
        return Ok(f64::NEG_INFINITY);
    }
    if x < 0.0 {
        return Ok(-expint_e1::<f64>(-x)?);
    }
    value(ei_positive(x)?)
}

fn ein_f64(x: f64) -> Result<f64, Error> {
    finite_x(x)?;
    if x == 0.0 {
        return Ok(0.0);
    }
    if x > 0.0 {
        if x <= 2.0 {
            return ein_series(x);
        }
        return Ok(expint_e1::<f64>(x)? + libm::log(x) + EULER_GAMMA);
    }
    let y = -x;
    if y <= ASYMPTOTIC_FROM {
        return Ok(-ei_series(y)?);
    }
    value(-(ei_positive(y)? - libm::log(y) - EULER_GAMMA))
}

fn ei_scaled_f64(x: f64) -> Result<f64, Error> {
    finite_x(x)?;
    if x == 0.0 {
        return Ok(f64::NEG_INFINITY);
    }
    if x < 0.0 {
        return Ok(-e1_scaled(-x)?);
    }
    if x > ASYMPTOTIC_FROM {
        return Ok(ei_scaled_asymptotic(x));
    }
    Ok(ei_positive(x)? * libm::exp(-x))
}

fn li_f64(x: f64) -> Result<f64, Error> {
    if !x.is_finite() || x < 0.0 {
        return Err(bad_x("must be finite and at least 0"));
    }
    if x == 0.0 {
        return Ok(0.0);
    }
    if x.to_bits() == 1.0_f64.to_bits() {
        return Ok(f64::NEG_INFINITY);
    }
    if (1.284..=1.6487).contains(&x) {
        // Near the zero of li: ln x - x0 = ln(1 + (x - c) / c) - rel, with c = e^x0 rounded.
        let h = libm::log1p((x - EXP_EI_ZERO) / EXP_EI_ZERO) - EXP_EI_ZERO_REL;
        return taylor_step(EI_ZERO.0, EXP_EI_ZERO * (1.0 + EXP_EI_ZERO_REL), h);
    }
    if x > 1.7 {
        // li(x) = x * e^-t Ei(t), t = ln x: the rounding of t enters only as eps / t.
        return value(x * ei_scaled_f64(libm::log(x))?);
    }
    ei_f64(libm::log(x))
}

fn li_offset_f64(x: f64) -> Result<f64, Error> {
    if !x.is_finite() || x < 2.0 {
        return Err(bad_x("must be finite and at least 2"));
    }
    if x <= 2.6 {
        let d = libm::log1p((x - 2.0) / 2.0);
        if d == 0.0 {
            return Ok(0.0);
        }
        return taylor_step(core::f64::consts::LN_2, 2.0, d);
    }
    value(li_f64(x)? - LI_2)
}

/// Run an `f64` function on a value of type `T` and round the result to `T`.
fn through<T: Float>(x: T, f: fn(f64) -> Result<f64, Error>) -> Result<T, Error> {
    let y = f(x.to_f64())?;
    if y == f64::NEG_INFINITY {
        return Ok(-T::INFINITY);
    }
    value(T::from_f64(y))
}

/// The entire function `Ein(x) = integral from 0 to x of (1 - e^-t) / t dt`.
///
/// # Usage
///
/// For every finite real `x`. The argument and the result have no unit. `Ein(0) = 0`.
/// `Ein(x) = E1(x) + ln x + gamma` for `x > 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a NaN or infinite `x`; [`Error::NoValue`] when the result
/// does not fit in the type (`x` below about `-710`).
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::expint_ein;
/// let y = expint_ein(1.0_f64).unwrap();
/// assert!((y - 0.796_599_599_297_053_1).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`expint_ei`], the exponential integral.
/// - [`crate::incomplete_gamma::expint_e1`], `E1`.
///
/// # References
///
/// Method: `docs/methods/expint_ei.md#expint_ein`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.3 to 6.2.8; read through another work; role: formula)
pub fn expint_ein<T: Float>(x: T) -> Result<T, Error> {
    through(x, ein_f64)
}

/// The exponential integral `Ei(x)`, the principal value of `integral from -inf to x of e^t / t dt`.
///
/// # Usage
///
/// For finite real `x`, `x != 0`. `Ei(0)` is `-inf` and is returned as `-inf`.
/// For `x < 0` the value is `-E1(-x)`. The argument and the result have no unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a NaN or infinite `x`; [`Error::NoValue`] when `e^x / x`
/// does not fit in the type (`x` above about `709.7` for `f64`).
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::expint_ei;
/// let y = expint_ei(1.0_f64).unwrap();
/// assert!((y - 1.895_117_816_355_936_8).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`expint_ei_scaled`], `e^-x Ei(x)` without overflow.
/// - [`log_integral`], `li(x) = Ei(ln x)`.
///
/// # References
///
/// Method: `docs/methods/expint_ei.md#expint_ei`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.3 to 6.2.8; read through another work; role: formula)
pub fn expint_ei<T: Float>(x: T) -> Result<T, Error> {
    through(x, ei_f64)
}

/// The scaled exponential integral `e^-x Ei(x)`, without overflow for large `x`.
///
/// # Usage
///
/// For finite real `x`. At `x = 0` the value is `-inf`. For large `x` the value is close to `1/x`.
/// For large negative `x` the value is close to `1/x` too (no underflow of `E1`).
///
/// # Errors
///
/// [`Error::InvalidInput`] for a NaN or infinite `x`.
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::expint_ei_scaled;
/// let y = expint_ei_scaled(1000.0_f64).unwrap();
/// assert!((y * 1000.0 - 1.001).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - [`expint_ei`], the unscaled function.
///
/// # References
///
/// Method: `docs/methods/expint_ei.md#expint_ei_scaled`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.3 to 6.2.8; read through another work; role: formula)
pub fn expint_ei_scaled<T: Float>(x: T) -> Result<T, Error> {
    through(x, ei_scaled_f64)
}

/// The logarithmic integral `li(x) = Ei(ln x)`.
///
/// # Usage
///
/// For finite `x >= 0`, `x != 1`. `li(0) = 0` and `li(1) = -inf` (returned as `-inf`).
/// For `0 < x < 1` the value is `Ei(ln x)` with a negative argument. Zero of `li`: `x = 1.45136923...`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a negative, NaN or infinite `x`; [`Error::NoValue`] if the
/// result does not fit in the type.
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::log_integral;
/// let y = log_integral(2.0_f64).unwrap();
/// assert!((y - 1.045_163_780_117_492_8).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`log_integral_offset`], `li(x) - li(2)`.
/// - [`expint_ei`], `Ei`.
///
/// # References
///
/// Method: `docs/methods/expint_ei.md#log_integral`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.3 to 6.2.8; read through another work; role: formula)
pub fn log_integral<T: Float>(x: T) -> Result<T, Error> {
    through(x, li_f64)
}

/// The offset logarithmic integral `li(x) - li(2)` for `x >= 2`, the count estimate of primes.
///
/// # Usage
///
/// For finite `x >= 2`. The value is `integral from 2 to x of dt / ln t`. It is accurate
/// near `x = 2`, where `li(x) - li(2)` would lose digits.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `x < 2`, NaN or infinite `x`.
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::log_integral_offset;
/// let y = log_integral_offset(1.0e6_f64).unwrap();
/// assert!((y - 78_626.503_995_682_06).abs() < 1e-8);
/// ```
///
/// # See also
///
/// - [`log_integral`], `li(x)`.
///
/// # References
///
/// Method: `docs/methods/expint_ei.md#log_integral_offset`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 6.2.3 to 6.2.8; read through another work; role: formula)
pub fn log_integral_offset<T: Float>(x: T) -> Result<T, Error> {
    through(x, li_offset_f64)
}

fn ei_slope(x: f64) -> f64 {
    libm::exp(x) / x
}

const EI_RULE: NRule<1> = NRule {
    names: ["x"],
    lo: [f64::NEG_INFINITY],
    hi: [f64::INFINITY],
    plain64: |v| ei_f64(v[0]),
    grad: |v, _y| [ei_slope(v[0])],
};

const EIN_RULE: NRule<1> = NRule {
    names: ["x"],
    lo: [f64::NEG_INFINITY],
    hi: [f64::INFINITY],
    plain64: |v| ein_f64(v[0]),
    grad: |v, _y| {
        let x = v[0];
        [if x == 0.0 { 1.0 } else { -libm::expm1(-x) / x }]
    },
};

const SCALED_RULE: NRule<1> = NRule {
    names: ["x"],
    lo: [f64::NEG_INFINITY],
    hi: [f64::INFINITY],
    plain64: |v| ei_scaled_f64(v[0]),
    grad: |v, y| [1.0 / v[0] - y],
};

const LI_RULE: NRule<1> = NRule {
    names: ["x"],
    lo: [0.0],
    hi: [f64::INFINITY],
    plain64: |v| li_f64(v[0]),
    grad: |v, _y| [1.0 / libm::log(v[0])],
};

const LI_OFFSET_RULE: NRule<1> = NRule {
    names: ["x"],
    lo: [2.0],
    hi: [f64::INFINITY],
    plain64: |v| li_offset_f64(v[0]),
    grad: |v, _y| [1.0 / libm::log(v[0])],
};

/// [`expint_ein`] for a measured `x`: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number. The slope is `(1 - e^-x) / x` (1 at 0). The value has the bits of the plain result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::{expint_ein, expint_ein_u};
/// use ricemath_special::uncertain::Measured;
/// let r = expint_ein_u(Measured::new(1.0_f64, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), expint_ein(1.0_f64).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`expint_ein`], the plain call.
/// - [`expint_ein_propagate`], arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`expint_ein`]; method: `docs/methods/expint_ei.md#expint_ein`.
pub fn expint_ein_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u([x], |v| expint_ein(v[0]), &EIN_RULE)
}

/// [`expint_ein`] with arrays of value and standard deviation, an optional correlation matrix and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input.
///
/// # Errors
///
/// As [`expint_ein_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::expint_ein_propagate;
/// let r = expint_ein_propagate([1.0_f64], [0.0], None).unwrap();
/// assert!(r.gradient[0] > 0.0);
/// ```
///
/// # See also
///
/// - [`expint_ein_u`], the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`expint_ein`]; method: `docs/methods/expint_ei.md#expint_ein`.
pub fn expint_ein_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    nary(value, std_dev, correlation, |v| expint_ein(v[0]), &EIN_RULE)
}

/// [`expint_ei`] for a measured `x`: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number. The slope is `e^x / x`. The value has the bits of the plain result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite (at `x = 0`).
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::{expint_ei, expint_ei_u};
/// use ricemath_special::uncertain::Measured;
/// let r = expint_ei_u(Measured::new(1.0_f64, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), expint_ei(1.0_f64).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`expint_ei`], the plain call.
/// - [`expint_ei_propagate`], arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`expint_ei`]; method: `docs/methods/expint_ei.md#expint_ei`.
pub fn expint_ei_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u([x], |v| expint_ei(v[0]), &EI_RULE)
}

/// [`expint_ei`] with arrays of value and standard deviation, an optional correlation matrix and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input.
///
/// # Errors
///
/// As [`expint_ei_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::expint_ei_propagate;
/// let r = expint_ei_propagate([1.0_f64], [0.0], None).unwrap();
/// assert!(r.gradient[0] > 2.7);
/// ```
///
/// # See also
///
/// - [`expint_ei_u`], the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`expint_ei`]; method: `docs/methods/expint_ei.md#expint_ei`.
pub fn expint_ei_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    nary(value, std_dev, correlation, |v| expint_ei(v[0]), &EI_RULE)
}

/// [`expint_ei_scaled`] for a measured `x`: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number. The slope is `1/x - e^-x Ei(x)`. The value has the bits of the plain result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite (at `x = 0`).
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::{expint_ei_scaled, expint_ei_scaled_u};
/// use ricemath_special::uncertain::Measured;
/// let r = expint_ei_scaled_u(Measured::new(50.0_f64, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), expint_ei_scaled(50.0_f64).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`expint_ei_scaled`], the plain call.
/// - [`expint_ei_scaled_propagate`], arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`expint_ei_scaled`]; method: `docs/methods/expint_ei.md#expint_ei_scaled`.
pub fn expint_ei_scaled_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u([x], |v| expint_ei_scaled(v[0]), &SCALED_RULE)
}

/// [`expint_ei_scaled`] with arrays of value and standard deviation, an optional correlation matrix and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input.
///
/// # Errors
///
/// As [`expint_ei_scaled_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::expint_ei_scaled_propagate;
/// let r = expint_ei_scaled_propagate([50.0_f64], [0.0], None).unwrap();
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`expint_ei_scaled_u`], the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`expint_ei_scaled`]; method: `docs/methods/expint_ei.md#expint_ei_scaled`.
pub fn expint_ei_scaled_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| expint_ei_scaled(v[0]),
        &SCALED_RULE,
    )
}

/// [`log_integral`] for a measured `x`: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number. The slope is `1 / ln x`. The value has the bits of the plain result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite (at `x = 1`).
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::{log_integral, log_integral_u};
/// use ricemath_special::uncertain::Measured;
/// let r = log_integral_u(Measured::new(100.0_f64, 1.0).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), log_integral(100.0_f64).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`log_integral`], the plain call.
/// - [`log_integral_propagate`], arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`log_integral`]; method: `docs/methods/expint_ei.md#log_integral`.
pub fn log_integral_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u([x], |v| log_integral(v[0]), &LI_RULE)
}

/// [`log_integral`] with arrays of value and standard deviation, an optional correlation matrix and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input.
///
/// # Errors
///
/// As [`log_integral_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::log_integral_propagate;
/// let r = log_integral_propagate([100.0_f64], [0.0], None).unwrap();
/// assert!(r.gradient[0] > 0.0);
/// ```
///
/// # See also
///
/// - [`log_integral_u`], the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`log_integral`]; method: `docs/methods/expint_ei.md#log_integral`.
pub fn log_integral_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| log_integral(v[0]),
        &LI_RULE,
    )
}

/// [`log_integral_offset`] for a measured `x`: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number. The slope is `1 / ln x`. The value has the bits of the plain result.
///
/// # Errors
///
/// The plain error or `BadStdDev`.
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::{log_integral_offset, log_integral_offset_u};
/// use ricemath_special::uncertain::Measured;
/// let r = log_integral_offset_u(Measured::new(100.0_f64, 1.0).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), log_integral_offset(100.0_f64).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`log_integral_offset`], the plain call.
/// - [`log_integral_offset_propagate`], arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`log_integral_offset`]; method: `docs/methods/expint_ei.md#log_integral_offset`.
pub fn log_integral_offset_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u([x], |v| log_integral_offset(v[0]), &LI_OFFSET_RULE)
}

/// [`log_integral_offset`] with arrays of value and standard deviation, an optional correlation matrix and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input.
///
/// # Errors
///
/// As [`log_integral_offset_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::expint_ei::log_integral_offset_propagate;
/// let r = log_integral_offset_propagate([100.0_f64], [0.0], None).unwrap();
/// assert!(r.gradient[0] > 0.0);
/// ```
///
/// # See also
///
/// - [`log_integral_offset_u`], the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`log_integral_offset`]; method: `docs/methods/expint_ei.md#log_integral_offset`.
pub fn log_integral_offset_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| log_integral_offset(v[0]),
        &LI_OFFSET_RULE,
    )
}

#[rustfmt::skip]
#[path = "generated/expint_ei.rs"]
mod forms;
pub use forms::*;
