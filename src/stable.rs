//! Small stable helper functions: `log1pexp`, `logsumexp`, `logit`, `xlogy`, `sinc`, `exprel` and
//! others, for `f32` and `f64`.
//!
//! Likelihood code, classifiers and entropy formulas lose digits when they use plain `exp` and
//! `ln`. Each function here has a form that does not. All functions are generic over [`Float`]
//! (the `f32` form is the same function at `T = f32`), allocate nothing and call only `libm`
//! through the trait.
//!
//! Method: every formula is a definition or algebra (for example `ln(1 + e^x) = x + ln(1 + e^-x)`
//! and `cos x - 1 = -2 sin^2(x/2)`); the switch points were chosen by a test against the oracle
//! of `tools/oracle/gen_stable.py` (mpmath). No text of another library was read.
//!
//! Domains: a function with a limited argument returns `Err(Error::InvalidInput { .. })` for an
//! argument outside the limit, and for NaN. A function without a limit returns the value itself;
//! NaN in gives NaN out. Units: all arguments are dimensionless, except the angle of `sinc` and
//! `cosm1` (radian) and `sinc_pi` (half turns).
//!
//! Accuracy: 2 ulp (relative `4.5e-16` for `f64`, `2.4e-7` for `f32`), absolute at zeros.

use crate::error::Error;
use crate::float::Float;
use crate::uncertain::{
    Measured, NRule, Propagated, Rule, Uncertain, UncertainError, nary, nary_u, unary,
    unary_propagate,
};

fn bad(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn ln2<T: Float>() -> T {
    T::from_f64(core::f64::consts::LN_2)
}

/// `ln(1 + e^x)` without overflow or loss of digits.
///
/// Valid range: all `x`. `x` for large `x`, `e^x` for very negative `x`. NaN gives NaN.
///
/// # Usage
///
/// Call `log1pexp` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::log1pexp;
/// assert!((log1pexp(-40.0_f64) - 4.248354255291589e-18).abs() < 1e-30);
/// assert_eq!(log1pexp(1000.0_f64), 1000.0);
/// ```
///
/// # See also
///
/// - [`log_expit`]: log of the logistic function.
///
/// # References
///
/// Method: `docs/methods/stable.md#log1pexp`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn log1pexp<T: Float>(x: T) -> T {
    if x > T::ZERO {
        x + (-x).exp().ln_1p()
    } else {
        x.exp().ln_1p()
    }
}

/// `ln(1 - e^x)` for `x <= 0`.
///
/// # Usage
///
/// Call `log1mexp` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// `InvalidInput` for `x` (NaN or above 0). `x = 0` gives `-infinity`.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::log1mexp;
/// assert!((log1mexp(-1e-10_f64).unwrap() + 23.025850929990457).abs() < 1e-13);
/// assert!(log1mexp(1.0_f64).is_err());
/// ```
///
/// # See also
///
/// - [`log1pexp`]: the form with a plus sign.
///
/// # References
///
/// Method: `docs/methods/stable.md#log1mexp`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn log1mexp<T: Float>(x: T) -> Result<T, Error> {
    if x.is_nan() || x > T::ZERO {
        return Err(bad("x", "must be at most 0"));
    }
    if x == T::ZERO {
        return Ok(-T::INFINITY);
    }
    Ok(if x > -ln2::<T>() {
        (-x.exp_m1()).ln()
    } else {
        (-x.exp()).ln_1p()
    })
}

/// `ln(e^a + e^b)` without overflow.
///
/// # Usage
///
/// Call `logaddexp` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::logaddexp;
/// assert!((logaddexp(1000.0_f64, 1000.0) - (1000.0 + 2.0_f64.ln())).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`logsumexp`]: the sum of many terms.
///
/// # References
///
/// Method: `docs/methods/stable.md#logaddexp`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn logaddexp<T: Float>(a: T, b: T) -> T {
    if a.is_nan() || b.is_nan() {
        return T::NAN;
    }
    if a == b {
        return a + ln2::<T>();
    }
    a.max(b) + log1pexp(-(a - b).abs())
}

/// `ln(e^a - e^b)` for `a >= b`.
///
/// # Usage
///
/// Call `logsubexp` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// `InvalidInput` for NaN, for `a < b`, and for `a = b = +infinity`. `a = b` gives `-infinity`.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::logsubexp;
/// let v = logsubexp(2.0_f64.ln(), 1.0_f64.ln()).unwrap();
/// assert!(v.abs() < 1e-15);
/// assert!(logsubexp(0.0_f64, 1.0).is_err());
/// ```
///
/// # See also
///
/// - [`log1mexp`]: the one-argument form.
///
/// # References
///
/// Method: `docs/methods/stable.md#logsubexp`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn logsubexp<T: Float>(a: T, b: T) -> Result<T, Error> {
    if a.is_nan() || b.is_nan() {
        return Err(bad("a", "must not be NaN"));
    }
    if a < b {
        return Err(bad("b", "must not be above a"));
    }
    if a == b {
        return if a == T::INFINITY {
            Err(bad("a", "a = b = +infinity has no value"))
        } else {
            Ok(-T::INFINITY)
        };
    }
    if b == -T::INFINITY {
        return Ok(a);
    }
    Ok(a + log1mexp(b - a)?)
}

/// `ln(sum e^x_i)`. The empty slice gives `-infinity`; a `+infinity` member gives `+infinity`;
/// a NaN member gives NaN.
///
/// # Usage
///
/// Call `logsumexp` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::logsumexp;
/// let v = logsumexp(&[1000.0_f64, 1000.0, 1000.0]);
/// assert!((v - (1000.0 + 3.0_f64.ln())).abs() < 1e-12);
/// assert_eq!(logsumexp::<f64>(&[]), f64::NEG_INFINITY);
/// ```
///
/// # See also
///
/// - [`logaddexp`]: the two-term form.
///
/// # References
///
/// Method: `docs/methods/stable.md#logsumexp`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn logsumexp<T: Float>(xs: &[T]) -> T {
    let mut m = -T::INFINITY;
    let mut at = 0;
    for (i, &x) in xs.iter().enumerate() {
        if x.is_nan() {
            return T::NAN;
        }
        if x > m {
            m = x;
            at = i;
        }
    }
    if !m.is_finite() {
        return m;
    }
    let mut rest = T::ZERO;
    for (i, &x) in xs.iter().enumerate() {
        if i != at {
            rest = rest + (x - m).exp();
        }
    }
    m + rest.ln_1p()
}

/// `(ln|s|, sign of s)` for `s = sum w_i e^(x_i)`. The sign is `1`, `-1`, or `0` when `s = 0`
/// (then `ln|s| = -infinity`).
///
/// # Usage
///
/// Call `logsumexp_weighted` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// `InvalidInput` when the slices differ in length, or a value is NaN.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::logsumexp_weighted;
/// let (l, s) = logsumexp_weighted(&[0.0_f64, 0.0], &[1.0, -3.0]).unwrap();
/// assert!((l - 2.0_f64.ln()).abs() < 1e-15 && s == -1.0);
/// ```
///
/// # See also
///
/// - [`logsumexp`]: the form with weights 1.
///
/// # References
///
/// Method: `docs/methods/stable.md#logsumexp_weighted`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn logsumexp_weighted<T: Float>(xs: &[T], weights: &[T]) -> Result<(T, T), Error> {
    if xs.len() != weights.len() {
        return Err(bad("weights", "must have the length of xs"));
    }
    let mut m = -T::INFINITY;
    for (&x, &w) in xs.iter().zip(weights) {
        if x.is_nan() || w.is_nan() {
            return Err(bad("xs", "must not be NaN"));
        }
        if w != T::ZERO && x > m {
            m = x;
        }
    }
    if m == -T::INFINITY {
        return Ok((-T::INFINITY, T::ZERO));
    }
    let mut s = T::ZERO;
    for (&x, &w) in xs.iter().zip(weights) {
        if m == T::INFINITY {
            if x == m {
                s = s + w;
            }
        } else {
            s = s + w * (x - m).exp();
        }
    }
    let sign = if s > T::ZERO {
        T::ONE
    } else if s < T::ZERO {
        -T::ONE
    } else {
        return Ok((-T::INFINITY, T::ZERO));
    };
    if m == T::INFINITY {
        return Ok((m, sign));
    }
    Ok((m + s.abs().ln(), sign))
}

/// The log-odds `ln(p / (1 - p))` for `0 <= p <= 1`; `p = 0` gives `-infinity` and `p = 1`
/// gives `+infinity`.
///
/// # Usage
///
/// Call `logit` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// `InvalidInput` for `p` (NaN or outside `[0, 1]`).
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::logit;
/// assert_eq!(logit(0.5_f64).unwrap(), 0.0);
/// assert!(logit(1.5_f64).is_err());
/// ```
///
/// # See also
///
/// - [`expit`]: the inverse function.
///
/// # References
///
/// Method: `docs/methods/stable.md#logit`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn logit<T: Float>(p: T) -> Result<T, Error> {
    if p.is_nan() || p < T::ZERO || p > T::ONE {
        return Err(bad("p", "must be in [0, 1]"));
    }
    if p == T::ZERO {
        return Ok(-T::INFINITY);
    }
    if p == T::ONE {
        return Ok(T::INFINITY);
    }
    let quarter = T::HALF * T::HALF;
    Ok(if p >= quarter && p <= T::ONE - quarter {
        ((p + p - T::ONE) / (T::ONE - p)).ln_1p()
    } else {
        (p / (T::ONE - p)).ln()
    })
}

/// The logistic function `1 / (1 + e^-x)`, without overflow for both signs.
///
/// # Usage
///
/// Call `expit` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::expit;
/// assert_eq!(expit(0.0_f64), 0.5);
/// assert!(expit(-1000.0_f64) >= 0.0);
/// ```
///
/// # See also
///
/// - [`logit`]: the inverse function.
///
/// # References
///
/// Method: `docs/methods/stable.md#expit`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn expit<T: Float>(x: T) -> T {
    if x >= T::ZERO {
        T::ONE / (T::ONE + (-x).exp())
    } else {
        let e = x.exp();
        e / (T::ONE + e)
    }
}

/// `ln(expit(x)) = -log1pexp(-x)`.
///
/// # Usage
///
/// Call `log_expit` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::log_expit;
/// assert_eq!(log_expit(-1000.0_f64), -1000.0);
/// ```
///
/// # See also
///
/// - [`expit`]: the function itself.
///
/// # References
///
/// Method: `docs/methods/stable.md#log_expit`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn log_expit<T: Float>(x: T) -> T {
    -log1pexp(-x)
}

/// `x ln y`, and 0 when `x = 0` (also for `y = 0`). NaN in gives NaN out.
///
/// # Usage
///
/// Call `xlogy` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::xlogy;
/// assert_eq!(xlogy(0.0_f64, 0.0), 0.0);
/// assert!((xlogy(2.0_f64, 1.0) - 0.0).abs() == 0.0);
/// ```
///
/// # See also
///
/// - [`xlog1py`]: the form with ln(1 + y).
///
/// # References
///
/// Method: `docs/methods/stable.md#xlogy`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn xlogy<T: Float>(x: T, y: T) -> T {
    if x.is_nan() || y.is_nan() {
        return T::NAN;
    }
    if x == T::ZERO { T::ZERO } else { x * y.ln() }
}

/// `x ln(1 + y)`, and 0 when `x = 0`. NaN in gives NaN out.
///
/// # Usage
///
/// Call `xlog1py` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::xlog1py;
/// assert_eq!(xlog1py(0.0_f64, -1.0), 0.0);
/// assert!((xlog1py(2.0_f64, 1e-10) - 2e-10).abs() < 1e-19);
/// ```
///
/// # See also
///
/// - [`xlogy`]: the form with ln y.
///
/// # References
///
/// Method: `docs/methods/stable.md#xlog1py`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn xlog1py<T: Float>(x: T, y: T) -> T {
    if x.is_nan() || y.is_nan() {
        return T::NAN;
    }
    if x == T::ZERO { T::ZERO } else { x * y.ln_1p() }
}

/// The entropy term `-x ln x` for `x > 0`; 0 for `x = 0`; `-infinity` for `x < 0`.
///
/// # Usage
///
/// Call `entr` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::entr;
/// assert_eq!(entr(0.0_f64), 0.0);
/// assert_eq!(entr(-1.0_f64), f64::NEG_INFINITY);
/// ```
///
/// # See also
///
/// - [`rel_entr`]: the relative entropy term.
///
/// # References
///
/// Method: `docs/methods/stable.md#entr`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn entr<T: Float>(x: T) -> T {
    if x.is_nan() {
        T::NAN
    } else if x > T::ZERO {
        -(x * x.ln())
    } else if x == T::ZERO {
        T::ZERO
    } else {
        -T::INFINITY
    }
}

/// `x ln(x / y)` for `x > 0` and `y > 0`; 0 for `x = 0` and `y >= 0`; else `+infinity`.
///
/// # Usage
///
/// Call `rel_entr` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::rel_entr;
/// assert_eq!(rel_entr(0.0_f64, 0.0), 0.0);
/// assert_eq!(rel_entr(1.0_f64, 0.0), f64::INFINITY);
/// assert!((rel_entr(1.0_f64, 2.0) - 0.5_f64.ln()).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`entr`]: the entropy term.
///
/// # References
///
/// Method: `docs/methods/stable.md#rel_entr`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn rel_entr<T: Float>(x: T, y: T) -> T {
    if x.is_nan() || y.is_nan() {
        return T::NAN;
    }
    if x > T::ZERO && y > T::ZERO {
        let r = x / y;
        let l = if r > T::HALF && r < T::TWO {
            ((x - y) / y).ln_1p()
        } else if r.is_finite() && r > T::MIN_POSITIVE {
            r.ln()
        } else {
            x.ln() - y.ln()
        };
        x * l
    } else if x == T::ZERO && y >= T::ZERO {
        T::ZERO
    } else {
        T::INFINITY
    }
}

/// `sin(x) / x` with `sinc(0) = 1` (`x` in radian). This is not the `NumPy` `sinc`: that one is
/// [`sinc_pi`].
///
/// # Usage
///
/// Call `sinc` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::sinc;
/// assert_eq!(sinc(0.0_f64), 1.0);
/// assert!((sinc(1.0_f64) - 0.8414709848078965).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`sinc_pi`]: the normalized form.
///
/// # References
///
/// Method: `docs/methods/stable.md#sinc`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn sinc<T: Float>(x: T) -> T {
    if x == T::ZERO {
        T::ONE
    } else if x.is_nan() {
        T::NAN
    } else if !x.is_finite() {
        T::ZERO
    } else {
        x.sin() / x
    }
}

/// `sin(pi x) / (pi x)` with `sinc_pi(0) = 1` and exact zeros at the whole numbers other than 0
/// (`x` in half turns; this is the `NumPy` `sinc`).
///
/// # Usage
///
/// Call `sinc_pi` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::sinc_pi;
/// assert_eq!(sinc_pi(3.0_f64), 0.0);
/// assert_eq!(sinc_pi(0.0_f64), 1.0);
/// assert!((sinc_pi(0.5_f64) - 2.0 / core::f64::consts::PI).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`sinc`]: the form without pi.
///
/// # References
///
/// Method: `docs/methods/stable.md#sinc_pi`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn sinc_pi<T: Float>(x: T) -> T {
    if x == T::ZERO {
        return T::ONE;
    }
    if x.is_nan() {
        return T::NAN;
    }
    if !x.is_finite() {
        return T::ZERO;
    }
    // Reduce before the multiplication by pi: r = x - 2 round(x / 2) is exact, sin(pi r) = sin(pi x).
    let r = x - T::TWO * (x / T::TWO).round();
    let a = r.abs();
    if a == T::ZERO || a == T::ONE {
        return T::ZERO;
    }
    // sin(pi a) = sin(pi (1 - a)); 1 - a is exact for a >= 1/2.
    let t = if a > T::HALF {
        (T::ONE - a).copysign(r)
    } else {
        r
    };
    (T::PI * t).sin() / (T::PI * x)
}

/// `cos(x) - 1 = -2 sin^2(x / 2)` without cancellation (`x` in radian).
///
/// # Usage
///
/// Call `cosm1` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::cosm1;
/// assert!((cosm1(1e-5_f64) + 4.9999999999583333e-11).abs() < 1e-25);
/// ```
///
/// # See also
///
/// - [`exprel`]: a similar cancellation-free form.
///
/// # References
///
/// Method: `docs/methods/stable.md#cosm1`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn cosm1<T: Float>(x: T) -> T {
    let s = (x * T::HALF).sin();
    -(T::TWO * s * s)
}

/// `(e^x - 1) / x` with `exprel(0) = 1`. `exprel(+infinity)` is `+infinity`; NaN gives NaN.
///
/// # Usage
///
/// Call `exprel` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::exprel;
/// assert!((exprel(1e-10_f64) - 1.00000000005).abs() < 1e-15);
/// assert_eq!(exprel(0.0_f64), 1.0);
/// ```
///
/// # See also
///
/// - [`powm1`]: a similar cancellation-free form.
///
/// # References
///
/// Method: `docs/methods/stable.md#exprel`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn exprel<T: Float>(x: T) -> T {
    if x == T::ZERO {
        return T::ONE;
    }
    if x.is_nan() {
        return T::NAN;
    }
    if x == T::INFINITY {
        return x;
    }
    // Above ln(MAX) the quotient e^x / x can still be finite: split the exponential in two.
    let big = T::from_f64(if T::MANTISSA_DIGITS > 24 { 700.0 } else { 80.0 });
    if x > big {
        let h = (x * T::HALF).exp();
        return h / x * h;
    }
    x.exp_m1() / x
}

/// `x^y - 1` without cancellation. For `x < 0` the exponent `y` must be a whole number.
///
/// # Usage
///
/// Call `powm1` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// `InvalidInput` for NaN, and for `x < 0` with a `y` that is not a whole number.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::powm1;
/// assert!((powm1(2.0_f64, 0.5).unwrap() - 0.414_213_562_373_095_03).abs() < 1e-15);
/// assert!(powm1(-2.0_f64, 0.5).is_err());
/// ```
///
/// # See also
///
/// - [`exprel`]: a similar cancellation-free form.
///
/// # References
///
/// Method: `docs/methods/stable.md#powm1`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn powm1<T: Float>(x: T, y: T) -> Result<T, Error> {
    if x.is_nan() || y.is_nan() {
        return Err(bad("x", "must not be NaN"));
    }
    if y == T::ZERO || x == T::ONE {
        return Ok(T::ZERO);
    }
    if x < T::ZERO {
        if y.is_finite() && y == y.floor() {
            return Ok(x.powf(y) - T::ONE);
        }
        return Err(bad("x", "must not be negative unless y is a whole number"));
    }
    if x > T::ZERO && x.is_finite() && y.is_finite() {
        let l = y * x.ln();
        if l.abs() < T::HALF {
            return Ok(l.exp_m1());
        }
    }
    Ok(x.powf(y) - T::ONE)
}

/// `sqrt(1 + x) - 1 = x / (sqrt(1 + x) + 1)` for `x >= -1`.
///
/// # Usage
///
/// Call `sqrt1pm1` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// `InvalidInput` for NaN and for `x < -1`.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::sqrt1pm1;
/// assert!((sqrt1pm1(1e-10_f64).unwrap() - 4.9999999998750e-11).abs() < 1e-24);
/// assert!(sqrt1pm1(-2.0_f64).is_err());
/// ```
///
/// # See also
///
/// - [`log1pmx`]: a similar cancellation-free form.
///
/// # References
///
/// Method: `docs/methods/stable.md#sqrt1pm1`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn sqrt1pm1<T: Float>(x: T) -> Result<T, Error> {
    if x.is_nan() || x < -T::ONE {
        return Err(bad("x", "must be at least -1"));
    }
    if x == T::INFINITY {
        return Ok(x);
    }
    Ok(x / ((T::ONE + x).sqrt() + T::ONE))
}

/// `ln(1 + x) - x` for `x > -1`, from the series `-x^2/2 + x^3/3 - ...` for `|x| < 1/2`.
///
/// # Usage
///
/// Call `log1pmx` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// `InvalidInput` for NaN and for `x <= -1`. `x = +infinity` gives `-infinity`.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::log1pmx;
/// assert!((log1pmx(1e-4_f64).unwrap() + 4.9996666916646668e-9).abs() < 1e-24);
/// assert!(log1pmx(-1.0_f64).is_err());
/// ```
///
/// # See also
///
/// - [`sqrt1pm1`]: a similar cancellation-free form.
///
/// # References
///
/// Method: `docs/methods/stable.md#log1pmx`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn log1pmx<T: Float>(x: T) -> Result<T, Error> {
    if x.is_nan() || x <= -T::ONE {
        return Err(bad("x", "must be above -1"));
    }
    if x == T::INFINITY {
        return Ok(-x);
    }
    if x.abs() < T::HALF {
        // ln(1 + x) - x = -x^2 (1/2 - x/3 + x^2/4 - ...), summed by Horner's rule from the term
        // where |x|^n is below eps/100 of the first term.
        let ax = x.abs();
        let stop = T::EPSILON * T::from_f64(0.01);
        let (mut n, mut p) = (0_u32, ax);
        while p > stop && n < 200 {
            p = p * ax;
            n += 1;
        }
        let mut acc = T::ZERO;
        let mut k = n + 2;
        while k >= 2 {
            acc = T::ONE / T::from_f64(f64::from(k)) - x * acc;
            k -= 1;
        }
        return Ok(-(x * x * acc));
    }
    Ok(x.ln_1p() - x)
}

/// `sqrt(x^2 + y^2 + z^2)` without overflow or underflow.
///
/// # Usage
///
/// Call `hypot3` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::hypot3;
/// assert_eq!(hypot3(2.0_f64, 3.0, 6.0), 7.0);
/// assert!(hypot3(1e200_f64, 1e200, 1e200).is_finite());
/// ```
///
/// # See also
///
/// - [`logsumexp`]: a similar overflow-free sum.
///
/// # References
///
/// Method: `docs/methods/stable.md#hypot3`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn hypot3<T: Float>(x: T, y: T, z: T) -> T {
    let (a, b, c) = (x.abs(), y.abs(), z.abs());
    if a == T::INFINITY || b == T::INFINITY || c == T::INFINITY {
        return T::INFINITY;
    }
    if a.is_nan() || b.is_nan() || c.is_nan() {
        return T::NAN;
    }
    let m = a.max(b).max(c);
    if m == T::ZERO {
        return T::ZERO;
    }
    let four = T::TWO * T::TWO;
    if m < T::MAX.sqrt() / four && m > T::MIN_POSITIVE.sqrt() * four / T::EPSILON {
        return (a * a + b * b + c * c).sqrt();
    }
    let (p, q, r) = (a / m, b / m, c / m);
    m * (p * p + q * q + r * r).sqrt()
}

// Uncertain forms for the functions with a useful first-order rule: `log1pexp`, `logit`, `expit`,
// `xlogy`, `sinc` and `exprel`. The other functions have none: the multi-input log-sum functions
// take slices, the clamped or switching ones (`entr`, `rel_entr`, `xlog1py`, `log1mexp`,
// `logaddexp`, `logsubexp`, `cosm1`, `powm1`, `sqrt1pm1`, `log1pmx`, `hypot3`, `sinc_pi`) are
// left to a later row.

const LOG1PEXP_RULE: Rule = Rule {
    plain64: |x| Ok(log1pexp(x)),
    deriv: |x, _y| expit(x),
    range: None,
    poles: false,
};
const LOGIT_RULE: Rule = Rule {
    plain64: logit::<f64>,
    deriv: |p, _y| 1.0 / (p * (1.0 - p)),
    range: None,
    poles: false,
};
const EXPIT_RULE: Rule = Rule {
    plain64: |x| Ok(expit(x)),
    deriv: |_x, y| y * (1.0 - y),
    range: None,
    poles: false,
};
const SINC_RULE: Rule = Rule {
    plain64: |x| Ok(sinc(x)),
    deriv: |x, y| if x == 0.0 { 0.0 } else { (x.cos() - y) / x },
    range: None,
    poles: false,
};
const EXPREL_RULE: Rule = Rule {
    plain64: |x| Ok(exprel(x)),
    deriv: |x, y| {
        if x.abs() < 1e-3 {
            0.5 + x / 3.0
        } else {
            (x.exp() - y) / x
        }
    },
    range: None,
    poles: false,
};
const XLOGY_RULE: NRule<2> = NRule {
    names: ["x", "y"],
    lo: [f64::NEG_INFINITY, f64::NEG_INFINITY],
    hi: [f64::INFINITY, f64::INFINITY],
    plain64: |v| Ok(xlogy(v[0], v[1])),
    grad: |v, _y| [if v[0] == 0.0 { 0.0 } else { v[1].ln() }, v[0] / v[1]],
};

/// [`log1pexp`] for a measured input; the slope is `expit(x)`.
///
/// # Usage
///
/// Call `log1pexp_u` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::log1pexp_u;
/// use ricemath_special::uncertain::Measured;
/// let r = log1pexp_u(Measured::new(0.0_f64, 0.1).unwrap()).unwrap();
/// assert!((r.std_dev - 0.05).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`log1pexp`]: the plain call.
///
/// # References
///
/// Same method and sources as [`log1pexp`]; method: `docs/methods/stable.md#log1pexp`.
pub fn log1pexp_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, |v| Ok(log1pexp(v)), &LOG1PEXP_RULE)
}

/// [`log1pexp`] with arrays and the gradient.
///
/// # Usage
///
/// Call `log1pexp_propagate` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// As [`log1pexp_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::log1pexp_propagate;
/// let p = log1pexp_propagate([0.0_f64], [0.1], None).unwrap();
/// assert!((p.gradient[0] - 0.5).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`log1pexp`]: the plain call.
///
/// # References
///
/// Same method and sources as [`log1pexp`]; method: `docs/methods/stable.md#log1pexp`.
pub fn log1pexp_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(
        value,
        std_dev,
        correlation,
        |v| Ok(log1pexp(v)),
        &LOG1PEXP_RULE,
    )
}

/// [`logit`] for a measured input; the slope is `1 / (p (1 - p))`.
///
/// # Usage
///
/// Call `logit_u` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// The plain error of [`logit`], `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::logit_u;
/// use ricemath_special::uncertain::Measured;
/// let r = logit_u(Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!((r.std_dev - 0.04).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`logit`]: the plain call.
///
/// # References
///
/// Same method and sources as [`logit`]; method: `docs/methods/stable.md#logit`.
pub fn logit_u<T: Float>(p: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(p, logit::<T>, &LOGIT_RULE)
}

/// [`logit`] with arrays and the gradient.
///
/// # Usage
///
/// Call `logit_propagate` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// As [`logit_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::logit_propagate;
/// let p = logit_propagate([0.5_f64], [0.01], None).unwrap();
/// assert!((p.gradient[0] - 4.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`logit`]: the plain call.
///
/// # References
///
/// Same method and sources as [`logit`]; method: `docs/methods/stable.md#logit`.
pub fn logit_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, logit::<T>, &LOGIT_RULE)
}

/// [`expit`] for a measured input; the slope is `expit(x) (1 - expit(x))`.
///
/// # Usage
///
/// Call `expit_u` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::expit_u;
/// use ricemath_special::uncertain::Measured;
/// let r = expit_u(Measured::new(0.0_f64, 0.4).unwrap()).unwrap();
/// assert!((r.std_dev - 0.1).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`expit`]: the plain call.
///
/// # References
///
/// Same method and sources as [`expit`]; method: `docs/methods/stable.md#expit`.
pub fn expit_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, |v| Ok(expit(v)), &EXPIT_RULE)
}

/// [`expit`] with arrays and the gradient.
///
/// # Usage
///
/// Call `expit_propagate` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// As [`expit_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::expit_propagate;
/// let p = expit_propagate([0.0_f64], [0.4], None).unwrap();
/// assert!((p.gradient[0] - 0.25).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`expit`]: the plain call.
///
/// # References
///
/// Same method and sources as [`expit`]; method: `docs/methods/stable.md#expit`.
pub fn expit_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, |v| Ok(expit(v)), &EXPIT_RULE)
}

/// [`sinc`] for a measured input; the slope is `(cos x - sinc x) / x`, 0 at 0.
///
/// # Usage
///
/// Call `sinc_u` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::sinc_u;
/// use ricemath_special::uncertain::Measured;
/// let r = sinc_u(Measured::new(0.0_f64, 0.1).unwrap()).unwrap();
/// assert_eq!(r.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - [`sinc`]: the plain call.
///
/// # References
///
/// Same method and sources as [`sinc`]; method: `docs/methods/stable.md#sinc`.
pub fn sinc_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, |v| Ok(sinc(v)), &SINC_RULE)
}

/// [`sinc`] with arrays and the gradient.
///
/// # Usage
///
/// Call `sinc_propagate` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// As [`sinc_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::sinc_propagate;
/// let p = sinc_propagate([0.0_f64], [0.1], None).unwrap();
/// assert_eq!(p.gradient[0], 0.0);
/// ```
///
/// # See also
///
/// - [`sinc`]: the plain call.
///
/// # References
///
/// Same method and sources as [`sinc`]; method: `docs/methods/stable.md#sinc`.
pub fn sinc_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, |v| Ok(sinc(v)), &SINC_RULE)
}

/// [`exprel`] for a measured input; the slope is `(e^x - exprel(x)) / x`, 1/2 at 0.
///
/// # Usage
///
/// Call `exprel_u` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::exprel_u;
/// use ricemath_special::uncertain::Measured;
/// let r = exprel_u(Measured::new(0.0_f64, 0.2).unwrap()).unwrap();
/// assert!((r.std_dev - 0.1).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`exprel`]: the plain call.
///
/// # References
///
/// Same method and sources as [`exprel`]; method: `docs/methods/stable.md#exprel`.
pub fn exprel_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, |v| Ok(exprel(v)), &EXPREL_RULE)
}

/// [`exprel`] with arrays and the gradient.
///
/// # Usage
///
/// Call `exprel_propagate` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// As [`exprel_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::exprel_propagate;
/// let p = exprel_propagate([0.0_f64], [0.2], None).unwrap();
/// assert!((p.gradient[0] - 0.5).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`exprel`]: the plain call.
///
/// # References
///
/// Same method and sources as [`exprel`]; method: `docs/methods/stable.md#exprel`.
pub fn exprel_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, |v| Ok(exprel(v)), &EXPREL_RULE)
}

/// [`xlogy`] for measured inputs; the slopes are `ln y` (0 when `x = 0`) and `x / y`.
///
/// # Usage
///
/// Call `xlogy_u` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// `BadStdDev`, `OutOfRange`-style errors of the rule, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::xlogy_u;
/// use ricemath_special::uncertain::Measured;
/// let x = Measured::new(2.0_f64, 0.0).unwrap();
/// let y = Measured::new(1.0_f64, 0.1).unwrap();
/// assert!((xlogy_u(x, y).unwrap().std_dev - 0.2).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`xlogy`]: the plain call.
///
/// # References
///
/// Same method and sources as [`xlogy`]; method: `docs/methods/stable.md#xlogy`.
pub fn xlogy_u<T: Float>(x: Measured<T>, y: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u([x, y], |v| Ok(xlogy(v[0], v[1])), &XLOGY_RULE)
}

/// [`xlogy`] with arrays and the gradient.
///
/// # Usage
///
/// Call `xlogy_propagate` with the arguments of its signature; the module doc gives the units and the accuracy.
///
/// # Errors
///
/// As [`xlogy_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::stable::xlogy_propagate;
/// let p = xlogy_propagate([2.0_f64, 1.0], [0.0, 0.1], None).unwrap();
/// assert_eq!(p.gradient[0], 0.0);
/// ```
///
/// # See also
///
/// - [`xlogy`]: the plain call.
///
/// # References
///
/// Same method and sources as [`xlogy`]; method: `docs/methods/stable.md#xlogy`.
pub fn xlogy_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| Ok(xlogy(v[0], v[1])),
        &XLOGY_RULE,
    )
}

fn measured_work<'a, T: Float>(
    xs: &[Measured<T>],
    work: &'a mut [T],
    name: &'static str,
) -> Result<&'a [T], UncertainError> {
    let work = work
        .get_mut(..xs.len())
        .ok_or_else(|| bad(name, "work slice is shorter than the input"))?;
    for (x, slot) in xs.iter().zip(work.iter_mut()) {
        if !x.value().is_finite() {
            return Err(bad(name, "measured values must be finite").into());
        }
        *slot = x.value();
    }
    Ok(work)
}

fn sum_uncertain<T: Float>(value: T, sd: f64) -> Result<Uncertain<T>, UncertainError> {
    let std_dev = T::from_f64(sd);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "the log-sum has no finite representable standard deviation",
        }));
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning: None,
    })
}

/// [`logsumexp`] for independent measured, finite, dimensionless inputs.
///
/// # Usage
/// Supply a work slice with at least `xs.len()` elements; its prefix holds the
/// nominal inputs on return. No allocation is performed. The derivative for
/// input `i` is `exp(x_i) / sum exp(x_j)`.
///
/// Precision: the value has the bits of the plain call, for both float types;
/// slopes and the sum of squares are evaluated in f64. Propagation is first order.
///
/// # Errors
/// A short work slice or a nonfinite input gives a plain input error. An empty
/// list or a nonrepresentable standard deviation gives `Unavailable`.
///
/// # Examples
/// ```
/// use ricemath_special::{stable::logsumexp_u, uncertain::Measured};
/// let xs = [Measured::new(1000.0_f64, 0.02).unwrap(); 2];
/// let r = logsumexp_u(&xs, &mut [0.0; 2]).unwrap();
/// assert!((r.std_dev - 0.02 / 2.0_f64.sqrt()).abs() < 1e-15);
/// ```
///
/// # See also
/// [`logsumexp_weighted_u`].
///
/// # References
///
/// Method: `docs/methods/stable.md#logsumexp_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn logsumexp_u<T: Float>(
    xs: &[Measured<T>],
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let values = measured_work(xs, work, "xs")?;
    let value = logsumexp(values);
    if xs.is_empty() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "an empty log-sum has no finite value or slope",
        }));
    }
    let max = xs
        .iter()
        .fold(f64::NEG_INFINITY, |m, x| m.max(x.value().to_f64()));
    let sum = xs
        .iter()
        .fold(0.0, |s, x| s + libm::exp(x.value().to_f64() - max));
    let log_sum = libm::log(sum);
    let sd = xs
        .iter()
        .filter(|x| x.std_dev() != T::ZERO)
        .fold(0.0, |s, x| {
            let part =
                libm::exp((x.value().to_f64() - max) - log_sum + libm::log(x.std_dev().to_f64()));
            libm::hypot(s, part)
        });
    sum_uncertain(value, sd)
}

/// [`logsumexp_weighted`] for independent measured inputs and weights.
///
/// # Usage
/// Each work slice needs at least as many elements as its input and receives
/// that input's nominal values in its prefix. Returns `(log_magnitude, sign)`;
/// sign is an exact class, and only the logarithm has a standard deviation.
/// The derivatives are `w_i exp(x_i)/S` and `exp(x_i)/S`, where `S = sum w_i exp(x_i)`.
/// All inputs are finite and dimensionless. No allocation is performed.
///
/// Precision: nominal logarithm and sign keep the plain call's bits. Slopes are
/// calculated in f64. This first-order local model does not describe sign changes;
/// `NearLimit` warns when the linearized spread of S reaches half its magnitude.
///
/// # Errors
/// Plain input errors for unequal lengths, short work slices or nonfinite inputs;
/// `Unavailable` at cancellation or when a standard deviation cannot be represented.
///
/// # Examples
/// ```
/// use ricemath_special::{stable::logsumexp_weighted_u, uncertain::Measured};
/// let xs = [Measured::exact(0.0_f64); 2];
/// let ws = [Measured::new(1.0_f64, 0.01).unwrap(); 2];
/// let (r, sign) = logsumexp_weighted_u(&xs, &ws, &mut [0.0; 2], &mut [0.0; 2]).unwrap();
/// assert_eq!(sign, 1.0);
/// assert!((r.std_dev - 0.01 / 2.0_f64.sqrt()).abs() < 1e-15);
/// ```
///
/// # See also
/// [`logsumexp_u`].
///
/// # References
///
/// Method: `docs/methods/stable.md#logsumexp_weighted_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn logsumexp_weighted_u<T: Float>(
    xs: &[Measured<T>],
    weights: &[Measured<T>],
    work: &mut [T],
    weight_work: &mut [T],
) -> Result<(Uncertain<T>, T), UncertainError> {
    let values = measured_work(xs, work, "xs")?;
    let ws = measured_work(weights, weight_work, "weights")?;
    let (value, sign) = logsumexp_weighted(values, ws)?;
    if !value.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "the plain weighted log-sum has no finite logarithm or slope",
        }));
    }
    let max = xs
        .iter()
        .zip(weights)
        .filter(|(_, w)| w.value() != T::ZERO)
        .fold(f64::NEG_INFINITY, |m, (x, _)| m.max(x.value().to_f64()));
    let sum = xs
        .iter()
        .zip(weights)
        .filter(|(_, w)| w.value() != T::ZERO)
        .fold(0.0, |s, (x, w)| {
            s + w.value().to_f64() * libm::exp(x.value().to_f64() - max)
        });
    let log_sum = libm::log(sum.abs());
    let mut sd = 0.0;
    for (x, w) in xs.iter().zip(weights) {
        let exponent = (x.value().to_f64() - max) - log_sum;
        if x.std_dev() != T::ZERO && w.value() != T::ZERO {
            let part = libm::exp(
                exponent + libm::log(w.value().to_f64().abs()) + libm::log(x.std_dev().to_f64()),
            );
            sd = libm::hypot(sd, part);
        }
        if w.std_dev() != T::ZERO {
            let part = libm::exp(exponent + libm::log(w.std_dev().to_f64()));
            sd = libm::hypot(sd, part);
        }
    }
    let mut result = sum_uncertain(value, sd)?;
    if sd >= 1.0 / 2.0 {
        result.warning = Some(crate::uncertain::Warning {
            kind: crate::uncertain::WarningKind::NearLimit,
            input: "weights",
        });
    }
    Ok((result, sign))
}

#[rustfmt::skip]
#[path = "generated/stable.rs"]
mod forms;
pub use forms::*;
