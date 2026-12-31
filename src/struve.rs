//! Struve functions `H0`, `H1` and modified Struve functions `L0`, `L1` of real argument.
//!
//! Method (written from the definitions; no library code was read):
//!
//! ```text
//! H0(x) = (2x/pi) * S0,  S0 = sum (-1)^k prod_{j<k} x^2 / ((2j+3)^2)
//! H1(x) = (2x^2/(3 pi)) * S1,  S1 = sum (-1)^k prod_{j<k} x^2 / ((2j+3)(2j+5))
//! L0, L1: the same series with all terms positive (no cancellation)
//! |x| <= 36: S0 and S1 are summed in double-double arithmetic (the terms reach about e^x)
//! |x| > 36:  H_v = Y_v + R_v; Y_v from the Hankel expansion, R_v from the
//!            non-oscillating asymptotic series
//!            R_v ~ (1/pi) sum Gamma(k+1/2) (x/2)^(v-2k-1) / Gamma(v+1/2-k)
//! ```
//!
//! Work is done in `f64`; the result is rounded to the type. `H0`, `L0` are odd; `H1`, `L1` are even.

use crate::error::{Error, check_finite, value};
use crate::float::Float;
use crate::uncertain::{
    Measured, Propagated, Rule, Uncertain, UncertainError, unary, unary_propagate,
};

/// Largest `|x|` for the double-double series of `H`.
const SERIES_LIMIT: f64 = 36.0;
/// Above this `|x|` the series of `L` overflows `f64`.
const L_LIMIT: f64 = 720.0;

type Dd = (f64, f64);

fn quick(a: f64, b: f64) -> Dd {
    let s = a + b;
    (s, b - (s - a))
}
fn two_sum(a: f64, b: f64) -> Dd {
    let s = a + b;
    let v = s - a;
    (s, (a - (s - v)) + (b - v))
}
fn two_prod(a: f64, b: f64) -> Dd {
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
fn add(a: Dd, b: Dd) -> Dd {
    let (s, e) = two_sum(a.0, b.0);
    let (t, f) = two_sum(a.1, b.1);
    let (s, e) = quick(s, e + t);
    quick(s, e + f)
}
fn mul(a: Dd, b: Dd) -> Dd {
    let (p, e) = two_prod(a.0, b.0);
    quick(p, e + (a.0 * b.1 + a.1 * b.0))
}
fn div(a: Dd, d: f64) -> Dd {
    let q1 = a.0 / d;
    let (p, e) = two_prod(q1, d);
    quick(q1, (((a.0 - p) - e) + a.1) / d)
}

/// Sum of the series with ratio `-+x^2 / ((2j+3)(2j+3+2 order))`; `alt` selects the sign.
fn series(x: f64, order: u32, alt: bool) -> f64 {
    let x2 = two_prod(x, x);
    let mut term: Dd = (1.0, 0.0);
    let mut sum = term;
    let mut j = 0.0_f64;
    for _ in 0..4000 {
        let d = (2.0 * j + 3.0) * (2.0 * j + 3.0 + 2.0 * f64::from(order));
        term = div(mul(term, x2), d);
        if alt {
            term = (-term.0, -term.1);
        }
        sum = add(sum, term);
        if j > x && term.0.abs() <= 1e-34 * sum.0.abs() {
            break;
        }
        j += 1.0;
    }
    sum.0 + sum.1
}

/// `H_order(x)` for `x > 36` and `order` 0 or 1.
fn h_large(x: f64, order: u32) -> f64 {
    let mu = 4.0 * f64::from(order * order);
    let (mut p, mut q) = (1.0_f64, 0.0_f64);
    let mut a = 1.0_f64;
    let mut last = f64::INFINITY;
    let mut xk = 1.0_f64;
    for k in 1..80u32 {
        let odd = f64::from(2 * k - 1);
        a *= (mu - odd * odd) / (f64::from(k) * 8.0);
        xk *= x;
        let t = a / xk;
        if t.abs() > last {
            break;
        }
        last = t.abs();
        match k % 4 {
            0 => p += t,
            1 => q += t,
            2 => p -= t,
            _ => q -= t,
        }
        if last < 1e-18 {
            break;
        }
    }
    let chi = x - f64::from(order) * core::f64::consts::FRAC_PI_2 - core::f64::consts::FRAC_PI_4;
    let y =
        libm::sqrt(2.0 / (core::f64::consts::PI * x)) * (p * libm::sin(chi) + q * libm::cos(chi));
    // g = Gamma(k+1/2)/sqrt(pi), h = Gamma(k-1/2)/sqrt(pi)
    let inv = 2.0 / x;
    let (mut g, mut h) = (1.0_f64, -2.0_f64);
    let mut pw = if order == 0 { inv } else { 1.0 };
    let mut r = 0.0_f64;
    let mut prev = f64::INFINITY;
    for k in 0..80u32 {
        let t = if order == 0 { g * g * pw } else { -g * h * pw };
        let t = if k % 2 == 1 { -t } else { t };
        if t.abs() > prev {
            break;
        }
        prev = t.abs();
        r += t;
        if prev < 1e-18 * r.abs() {
            break;
        }
        h *= f64::from(k) - 0.5;
        g *= f64::from(k) + 0.5;
        pw *= inv * inv;
    }
    y + r / core::f64::consts::PI
}

fn h<T: Float>(x: T, order: u32) -> Result<T, Error> {
    check_finite("x", x)?;
    let ax = x.to_f64().abs();
    let pi = core::f64::consts::PI;
    let v = if ax > SERIES_LIMIT {
        h_large(ax, order)
    } else if order == 0 {
        2.0 * ax / pi * series(ax, 0, true)
    } else {
        2.0 * ax * ax / (3.0 * pi) * series(ax, 1, true)
    };
    value(T::from_f64(if order == 0 && x.to_f64() < 0.0 {
        -v
    } else {
        v
    }))
}

fn l<T: Float>(x: T, order: u32) -> Result<T, Error> {
    check_finite("x", x)?;
    let ax = x.to_f64().abs();
    if ax > L_LIMIT {
        return value(T::INFINITY);
    }
    let pi = core::f64::consts::PI;
    let v = if order == 0 {
        2.0 * ax / pi * series(ax, 0, false)
    } else {
        2.0 * ax * ax / (3.0 * pi) * series(ax, 1, false)
    };
    value(T::from_f64(if order == 0 && x.to_f64() < 0.0 {
        -v
    } else {
        v
    }))
}

/// The Struve function `H0(x) = (2/pi) * integral from 0 to pi/2 of sin(x sin t) dt`.
///
/// # Usage
///
/// Use for the Struve function of order 0. The input `x` is a finite, dimensionless real.
/// The function is odd. Valid range: all finite `x`. Cited method: the power series and the
/// asymptotic expansion of `H0 - Y0` (citation locator: missing, not read).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_special::struve::struve_h0;
/// assert_eq!(struve_h0(0.0_f64).unwrap(), 0.0);
/// assert!((struve_h0(1.0_f64).unwrap() - 0.568_656_627_048_288).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`struve_h1`] is the order 1 function, and
/// [`struve_l0`] is the modified form. See the [Struve
/// function](https://en.wikipedia.org/wiki/Struve_function).
///
/// # See also
///
/// - [`struve_h1`]: order 1.
/// - [`struve_l0`]: modified Struve function of order 0.
///
/// # References
///
/// Method: `docs/methods/struve.md#struve_h0`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn struve_h0<T: Float>(x: T) -> Result<T, Error> {
    h(x, 0)
}

/// The Struve function `H1(x)`, an even function.
///
/// # Usage
///
/// Use for the Struve function of order 1. The input `x` is a finite, dimensionless real.
/// Valid range: all finite `x`. Cited method: as for [`struve_h0`] (locator: missing, not read).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_special::struve::struve_h1;
/// assert_eq!(struve_h1(0.0_f64).unwrap(), 0.0);
/// assert!(struve_h1(1.0_f64).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// [`struve_h0`] is the order 0 function, and
/// [`struve_l1`] is the modified form. See the [Struve
/// function](https://en.wikipedia.org/wiki/Struve_function).
///
/// # See also
///
/// - [`struve_h0`]: order 0.
/// - [`struve_l1`]: modified Struve function of order 1.
///
/// # References
///
/// Method: `docs/methods/struve.md#struve_h1`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn struve_h1<T: Float>(x: T) -> Result<T, Error> {
    h(x, 1)
}

/// The modified Struve function `L0(x)`, an odd function.
///
/// # Usage
///
/// Use for the modified Struve function of order 0. The input `x` is a finite, dimensionless
/// real. The value grows like `exp(x)`; above about 713 (`f64`) it overflows. Cited method: the
/// power series with positive terms (locator: missing, not read).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
/// - [`Error::NoValue`]: the result is above the largest finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_special::struve::struve_l0;
/// assert_eq!(struve_l0(0.0_f64).unwrap(), 0.0);
/// assert!(struve_l0(1.0_f64).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// It is the modified form of [`struve_h0`].
/// [`struve_l1`] is the order 1 function. See the [Struve
/// function](https://en.wikipedia.org/wiki/Struve_function).
///
/// # See also
///
/// - [`struve_l1`]: order 1.
/// - [`struve_h0`]: ordinary Struve function of order 0.
///
/// # References
///
/// Method: `docs/methods/struve.md#struve_l0`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn struve_l0<T: Float>(x: T) -> Result<T, Error> {
    l(x, 0)
}

/// The modified Struve function `L1(x)`, an even function.
///
/// # Usage
///
/// Use for the modified Struve function of order 1. The input `x` is a finite, dimensionless
/// real. The value grows like `exp(x)` and overflows above about 713 (`f64`). Cited method: as
/// for [`struve_l0`] (locator: missing, not read).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
/// - [`Error::NoValue`]: the result is above the largest finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_special::struve::struve_l1;
/// assert_eq!(struve_l1(0.0_f64).unwrap(), 0.0);
/// assert!(struve_l1(1.0_f64).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// It is the modified form of [`struve_h1`].
/// [`struve_l0`] is the order 0 function. See the [Struve
/// function](https://en.wikipedia.org/wiki/Struve_function).
///
/// # See also
///
/// - [`struve_l0`]: order 0.
/// - [`struve_h1`]: ordinary Struve function of order 1.
///
/// # References
///
/// Method: `docs/methods/struve.md#struve_l1`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn struve_l1<T: Float>(x: T) -> Result<T, Error> {
    l(x, 1)
}

// Uncertain forms. H0' = 2/pi - H1, H1' = H0 - H1/x, L0' = L1 + 2/pi, L1' = L0 - L1/x. The slope of the
// order 1 functions at 0 is the limit 0.

const TWO_OVER_PI: f64 = core::f64::consts::FRAC_2_PI;

const STRUVE_H0_RULE: Rule = Rule {
    plain64: struve_h0::<f64>,
    deriv: |x, _y| TWO_OVER_PI - struve_h1::<f64>(x).unwrap_or(f64::NAN),
    range: None,
    poles: false,
};

const STRUVE_H1_RULE: Rule = Rule {
    plain64: struve_h1::<f64>,
    deriv: |x, y| {
        if x == 0.0 {
            0.0
        } else {
            struve_h0::<f64>(x).unwrap_or(f64::NAN) - y / x
        }
    },
    range: None,
    poles: false,
};

const STRUVE_L0_RULE: Rule = Rule {
    plain64: struve_l0::<f64>,
    deriv: |x, _y| TWO_OVER_PI + struve_l1::<f64>(x).unwrap_or(f64::NAN),
    range: None,
    poles: false,
};

const STRUVE_L1_RULE: Rule = Rule {
    plain64: struve_l1::<f64>,
    deriv: |x, y| {
        if x == 0.0 {
            0.0
        } else {
            struve_l0::<f64>(x).unwrap_or(f64::NAN) - y / x
        }
    },
    range: None,
    poles: false,
};

/// [`struve_h0`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`struve_h0`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// The plain error of [`struve_h0`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::struve::{struve_h0, struve_h0_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = struve_h0_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), struve_h0(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`struve_h0`]: the plain call.
/// - [`struve_h0_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`struve_h0`]; method: `docs/methods/struve.md#struve_h0`.
pub fn struve_h0_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, struve_h0::<T>, &STRUVE_H0_RULE)
}

/// [`struve_h0`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`struve_h0_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::struve::struve_h0_propagate;
/// let p = struve_h0_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`struve_h0_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`struve_h0`]; method: `docs/methods/struve.md#struve_h0`.
pub fn struve_h0_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, struve_h0::<T>, &STRUVE_H0_RULE)
}

/// [`struve_h1`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`struve_h1`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// The plain error of [`struve_h1`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::struve::{struve_h1, struve_h1_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = struve_h1_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), struve_h1(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`struve_h1`]: the plain call.
/// - [`struve_h1_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`struve_h1`]; method: `docs/methods/struve.md#struve_h1`.
pub fn struve_h1_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, struve_h1::<T>, &STRUVE_H1_RULE)
}

/// [`struve_h1`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`struve_h1_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::struve::struve_h1_propagate;
/// let p = struve_h1_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`struve_h1_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`struve_h1`]; method: `docs/methods/struve.md#struve_h1`.
pub fn struve_h1_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, struve_h1::<T>, &STRUVE_H1_RULE)
}

/// [`struve_l0`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`struve_l0`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// The plain error of [`struve_l0`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::struve::{struve_l0, struve_l0_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = struve_l0_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), struve_l0(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`struve_l0`]: the plain call.
/// - [`struve_l0_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`struve_l0`]; method: `docs/methods/struve.md#struve_l0`.
pub fn struve_l0_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, struve_l0::<T>, &STRUVE_L0_RULE)
}

/// [`struve_l0`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`struve_l0_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::struve::struve_l0_propagate;
/// let p = struve_l0_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`struve_l0_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`struve_l0`]; method: `docs/methods/struve.md#struve_l0`.
pub fn struve_l0_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, struve_l0::<T>, &STRUVE_L0_RULE)
}

/// [`struve_l1`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`struve_l1`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// The plain error of [`struve_l1`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::struve::{struve_l1, struve_l1_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = struve_l1_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), struve_l1(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`struve_l1`]: the plain call.
/// - [`struve_l1_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`struve_l1`]; method: `docs/methods/struve.md#struve_l1`.
pub fn struve_l1_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, struve_l1::<T>, &STRUVE_L1_RULE)
}

/// [`struve_l1`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`struve_l1_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::struve::struve_l1_propagate;
/// let p = struve_l1_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`struve_l1_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`struve_l1`]; method: `docs/methods/struve.md#struve_l1`.
pub fn struve_l1_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, struve_l1::<T>, &STRUVE_L1_RULE)
}

#[rustfmt::skip]
#[path = "generated/struve.rs"]
mod forms;
pub use forms::*;
