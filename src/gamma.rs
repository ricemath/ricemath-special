//! The gamma function, `ln |Gamma|` and the sign of Gamma (seed), and the crate-internal
//! helpers of the gamma family that the other modules use.
//!
//! Method (design point C5 of `PLAN.md`; the tolerance factors of the fixture rows were
//! measured for it). `XS = 10`; `limit` is 172 for `f64` and 36 for `f32` (Gamma overflows
//! above 171.62 and 35.04).
//!
//! - Stirling for `x >= XS`: `ln Gamma(x) = x (ln x - 1) - ln(x) / 2 + ln sqrt(2 pi) + S(x)`
//!   with `S(x) = sum of STIRLING[k-1] / x^(2k-1)`, k = 1 to 8 (`B_2k / (2k (2k - 1))`,
//!   `src/generated/consts.rs`; the first term left out is below 2e-18 at `x = 10`).
//!   `Gamma(x) = h * exp(-x) * h * sqrt(2 pi) * exp(S(x))` with `h = x^((x - 1/2) / 2)`:
//!   `x` is exact in the power, and the split keeps the parts in range up to the overflow.
//! - `0 < x < XS`: the recurrence up, `Gamma(x) = Gamma(x + n) / (x (x + 1) ... (x + n - 1))`
//!   with the smallest `n` that gives `x + n >= XS`.
//! - `x < 0`: the reflection `Gamma(x) = pi / (sin_pi(x) Gamma(1 - x))`; when `Gamma(1 - x)`
//!   overflows, `|Gamma(x)| = exp(ln pi - ln |sin_pi(x)| - ln Gamma(1 - x))`.
//! - `ln_gamma`: Stirling for `x >= XS`; `-ln x - gamma_E x` for `0 < x < EPSILON`;
//!   `ln_gamma_1p` near 1 and 2 (`|x - 1| <= 1/4`, `|x - 2| <= 1/4`, where the zeros are);
//!   `ln(Gamma(x))` for the other `0 < x < XS`; the reflection for `x < 0`.
//! - `sin_pi(x) = sin(pi x)` with the exact reduction `r = x - 2 round(x / 2)` to `[-1, 1]`
//!   and then to `[-1/2, 1/2]`, so the zeros at the integers are exact.

use crate::error::{Error, POLE, check_finite, value};
use crate::float::Float;
use crate::generated::consts as k;
use crate::uncertain::{
    Measured, Propagated, Rule, Uncertain, UncertainError, unary, unary_propagate,
};

/// From here up the Stirling series and the asymptotic series of the crate are used.
pub(crate) const XS: f64 = 10.0;

/// The argument above which Gamma has no finite value in the type.
pub(crate) fn gamma_limit<T: Float>() -> T {
    if T::MANTISSA_DIGITS == 53 {
        T::from_f64(172.0)
    } else {
        T::from_f64(36.0)
    }
}

/// True at the poles of Gamma: 0 and the negative integers (`-0.0` included).
pub(crate) fn is_pole<T: Float>(x: T) -> bool {
    x <= T::ZERO && x.floor() == x
}

/// `sin(pi x)`, exact at the integers and accurate near them.
pub(crate) fn sin_pi<T: Float>(x: T) -> T {
    let mut r = x - T::TWO * (x * T::HALF).round();
    if r > T::HALF {
        r = T::ONE - r;
    } else if r < -T::HALF {
        r = -T::ONE - r;
    }
    (T::PI * r).sin()
}

/// `cos(pi x)`, exact at the half-integers and accurate near them.
pub(crate) fn cos_pi<T: Float>(x: T) -> T {
    let r = (x - T::TWO * (x * T::HALF).round()).abs();
    (T::PI * (T::HALF - r)).sin()
}

/// `c[0] + c[1] r + c[2] r^2 + ...` (Horner).
pub(crate) fn poly<T: Float>(c: &[f64], r: T) -> T {
    c.iter()
        .rev()
        .fold(T::ZERO, |acc, &ci| acc * r + T::from_f64(ci))
}

/// The Stirling series `S(x) = ln Gamma(x) - (x - 1/2) ln x + x - ln sqrt(2 pi)`, `x >= XS`.
pub(crate) fn stirling_series<T: Float>(x: T) -> T {
    poly(&k::STIRLING, T::ONE / (x * x)) / x
}

fn stirling_gamma<T: Float>(x: T) -> T {
    let h = x.powf((x - T::HALF) * T::HALF);
    h * (-x).exp() * h * T::from_f64(k::SQRT_2PI) * stirling_series(x).exp()
}

/// The number of steps `n` of the recurrence up: the smallest `n` with `x + n >= XS`
/// (`x > 0`; 0 when `x >= XS`).
pub(crate) fn shift<T: Float>(x: T) -> u32 {
    let xs = T::from_f64(XS);
    if x >= xs {
        0
    } else {
        let steps = (xs - x).ceil().to_f64();
        // On the documented domain x > 0, steps is an exact integer in 1..=10.
        (1_u32..=10)
            .find(|&n| f64::from(n).to_bits() == steps.to_bits())
            .unwrap_or(0)
    }
}

/// `ln Gamma(1 + a)` for `a > -1/4`: the series `-gamma_E a + sum of LN_GAMMA_1P[k-2] a^k`
/// for `|a| <= 1/4` (accurate also for a tiny `a`, where `1 + a` rounds), else
/// `ln Gamma(1 + a)` of the usual method.
pub(crate) fn ln_gamma_1p<T: Float>(a: T) -> T {
    if a.abs() <= T::from_f64(0.25) {
        a * (-T::from_f64(k::EULER_GAMMA) + a * poly(&k::LN_GAMMA_1P, a))
    } else {
        ln_gamma_core(T::ONE + a)
    }
}

/// `L(y, n) = ln Gamma(y + n) - ln Gamma(y)` for `y >= XS` and `n > -y`, without the
/// cancellation of the two large logarithms:
/// `(y - 1/2) ln_1p(n / y) + n (ln(y + n) - 1) + S(y + n) - S(y)`.
pub(crate) fn ln_gamma_difference<T: Float>(y: T, n: T) -> T {
    let w = y + n;
    (y - T::HALF) * (n / y).ln_1p() + n * (w.ln() - T::ONE) + stirling_series(w)
        - stirling_series(y)
}

/// Gamma at a finite argument that is not a pole; an overflow gives an infinite value and an
/// underflow a value below the smallest normal value or 0.
pub(crate) fn gamma_core<T: Float>(x: T) -> T {
    let limit = gamma_limit::<T>();
    if x >= limit {
        return T::INFINITY;
    }
    if x >= T::from_f64(XS) {
        return stirling_gamma(x);
    }
    if x > T::ZERO {
        let n = shift(x);
        let mut p = x;
        for i in 1..n {
            p = p * (x + T::from_f64(f64::from(i)));
        }
        return stirling_gamma(x + T::from_f64(f64::from(n))) / p;
    }
    let y = T::ONE - x;
    let s = sin_pi(x);
    if y < limit {
        T::PI / (s * gamma_core(y))
    } else {
        (T::from_f64(k::LN_PI) - s.abs().ln() - ln_gamma_core(y))
            .exp()
            .copysign(s)
    }
}

/// `ln |Gamma(x)|` at a finite argument that is not a pole.
pub(crate) fn ln_gamma_core<T: Float>(x: T) -> T {
    if x >= T::from_f64(XS) {
        let lx = x.ln();
        return x * (lx - T::ONE) - T::HALF * lx + T::from_f64(k::LN_SQRT_2PI) + stirling_series(x);
    }
    if x > T::ZERO {
        let quarter = T::from_f64(0.25);
        let two = T::TWO;
        if x < T::EPSILON {
            return -x.ln() - T::from_f64(k::EULER_GAMMA) * x;
        }
        if (x - T::ONE).abs() <= quarter {
            return ln_gamma_1p(x - T::ONE);
        }
        if (x - two).abs() <= quarter {
            return (x - two).ln_1p() + ln_gamma_1p(x - two);
        }
        return gamma_core(x).ln();
    }
    T::from_f64(k::LN_PI) - sin_pi(x).abs().ln() - ln_gamma_core(T::ONE - x)
}

/// The gamma function `Gamma(x)`.
///
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/gamma.yaml`.
///
/// It is the smooth version of the factorial: use it when you need a factorial of a number that is
/// not whole.
///
/// # Usage
///
/// Use for the real extension of factorials: `Gamma(n) = (n - 1)!`.
/// The input is dimensionless and finite, excluding 0 and negative integers.
/// Use [`ln_gamma`] for log magnitudes that avoid gamma overflow.
/// Positive arguments above about 171.62 (`f64`) or 35.04 (`f32`) overflow;
/// prefer `f64` for the wider range. Negative nonintegers are allowed.
/// Underflow returns a rounded value, possibly 0; poles are errors.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
/// - [`Error::NoValue`]: `x` is a pole, or `|Gamma(x)|` is above the largest finite value of
///   the type (`x > 171.62` for `f64`, `x > 35.04` for `f32`, or `x` very near a pole or 0).
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma;
/// assert!((gamma(5.0_f64).unwrap() - 24.0).abs() < 1e-13);
/// let half = gamma(0.5_f64).unwrap(); // sqrt(pi)
/// assert!((half - core::f64::consts::PI.sqrt()).abs() < 4.0 * f64::EPSILON);
/// assert!(gamma(-2.0_f64).is_err());
/// ```
///
/// # How it fits
///
/// Call [`ln_gamma`] and [`gamma_sign`] when the
/// value is too big to store. [`beta`](crate::beta::beta),
/// [`gamma_ratio`](crate::gamma_ratio::gamma_ratio) and
/// [`pochhammer`](crate::gamma_ratio::pochhammer) build on it. The method is the [Stirling
/// series](https://en.wikipedia.org/wiki/Stirling%27s_approximation) with a recurrence for small
/// `x` and a reflection formula for negative `x`.
///
/// # See also
///
/// - [`ln_gamma`]: natural logarithm of the absolute value.
/// - [`gamma_sign`]: sign without evaluating the magnitude.
/// - [`gamma_ratio`](crate::gamma_ratio()): ratio without overflow of separate gamma values.
///
/// # References
///
/// Method: `docs/methods/gamma.md#gamma`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 5.2.1, 5.11.1; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn gamma<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    if is_pole(x) {
        return Err(POLE);
    }
    value(gamma_core(x))
}

/// The natural logarithm of the absolute value of the gamma function, `ln |Gamma(x)|`.
///
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/gamma.yaml`.
///
/// It gives the size of gamma as a logarithm: use it when gamma itself is too big to store.
///
/// # Usage
///
/// Use for log factorials or gamma magnitudes that would overflow;
/// use [`gamma`] when the unlogged value is needed.
/// The input is dimensionless and finite, excluding 0 and negative integers.
/// The result is `ln |Gamma(x)|`, not a signed gamma value or a base-10 logarithm.
/// For negative nonintegers, use [`gamma_sign`] for the sign.
/// Poles remain errors even though this function avoids gamma overflow.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
/// - [`Error::NoValue`]: `x` is a pole, or the result is above the largest finite value of
///   the type (`x` above about `2.5e305` for `f64`).
///
/// # Examples
///
/// ```
/// use ricemath_special::ln_gamma;
/// assert_eq!(ln_gamma(1.0_f64).unwrap(), 0.0);
/// let v = ln_gamma(100.0_f64).unwrap(); // ln(99!)
/// assert!((v - 359.134_205_369_575_4).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Pair it with [`gamma_sign`] to get the signed value that
/// [`gamma`] would give. [`ln_beta`](crate::beta::ln_beta) is the same idea
/// for two shapes. The method is the [Stirling
/// series](https://en.wikipedia.org/wiki/Stirling%27s_approximation) for large `x`.
///
/// # See also
///
/// - [`gamma`]: unlogged signed value.
/// - [`gamma_sign`]: sign omitted by the absolute logarithm.
/// - [`ln_beta`](crate::ln_beta()): combined beta logarithm without large-log subtraction.
///
/// # References
///
/// Method: `docs/methods/gamma.md#ln_gamma`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 5.2.1, 5.11.1; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn ln_gamma<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    if is_pole(x) {
        return Err(POLE);
    }
    value(ln_gamma_core(x))
}

/// The sign of the gamma function: `1` or `-1`.
///
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/gamma.yaml`.
///
/// It tells you whether gamma is positive or negative at a point.
///
/// # Usage
///
/// Use to obtain the sign separately from [`ln_gamma`],
/// even when the gamma magnitude would overflow or underflow.
/// The input is dimensionless and finite, excluding 0 and negative integers.
/// Positive inputs give 1; negative nonintegers alternate sign between poles.
/// Use [`gamma`] for the magnitude too. A pole returns an error,
/// not a zero sign.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
/// - [`Error::NoValue`]: `x` is a pole.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_sign;
/// assert_eq!(gamma_sign(-0.5_f64).unwrap(), -1.0);
/// assert_eq!(gamma_sign(-1.5_f32).unwrap(), 1.0);
/// ```
///
/// # How it fits
///
/// Use it with [`ln_gamma`] to rebuild the signed value without overflow.
/// [`gamma`] gives the value itself when it fits the type. See [Gamma
/// function](https://en.wikipedia.org/wiki/Gamma_function) for the sign pattern between the poles.
///
/// # See also
///
/// - [`ln_gamma`]: log magnitude to pair with this sign.
/// - [`gamma`]: signed gamma value.
///
/// # References
///
/// Method: `docs/methods/gamma.md#gamma_sign`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 5.2.1; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn gamma_sign<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    if is_pole(x) {
        return Err(POLE);
    }
    if x > T::ZERO || sin_pi(x) > T::ZERO {
        Ok(T::ONE)
    } else {
        Ok(-T::ONE)
    }
}

// Uncertain forms: `_u` takes a `Measured` number; `_propagate` takes arrays and gives the gradient.

const GAMMA_RULE: Rule = Rule {
    plain64: gamma::<f64>,
    deriv: |x, y| match crate::polygamma::digamma::<f64>(x) {
        Ok(d) => y * d,
        Err(_) => f64::NAN,
    },
    range: None,
    poles: true,
};

/// [`gamma`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// Pass one [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// is `|g| * std_dev` with `g` the exact derivative. A warning `near_limit` names the input when
/// the value plus or minus 2 standard deviations leaves its range. An output with no finite slope
/// is an `Unavailable` error with the reason.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::gamma::{gamma, gamma_u};
/// let x = Measured::new(2.5_f64, 0.01).unwrap();
/// let r = gamma_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), gamma(2.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gamma`]: the plain call.
/// - [`gamma_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`gamma`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`gamma`]; method: `docs/methods/gamma.md#gamma`.
pub fn gamma_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, gamma::<T>, &GAMMA_RULE)
}

/// [`gamma`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma::gamma_propagate;
/// let p = gamma_propagate([2.5_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`gamma_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`gamma`]; method: `docs/methods/gamma.md#gamma`.
pub fn gamma_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, gamma::<T>, &GAMMA_RULE)
}

const LN_GAMMA_RULE: Rule = Rule {
    plain64: ln_gamma::<f64>,
    deriv: |x, _y| crate::polygamma::digamma::<f64>(x).unwrap_or(f64::NAN),
    range: None,
    poles: true,
};

/// [`ln_gamma`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// Pass one [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// is `|g| * std_dev` with `g` the exact derivative. A warning `near_limit` names the input when
/// the value plus or minus 2 standard deviations leaves its range. An output with no finite slope
/// is an `Unavailable` error with the reason.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::gamma::{ln_gamma, ln_gamma_u};
/// let x = Measured::new(2.5_f64, 0.01).unwrap();
/// let r = ln_gamma_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), ln_gamma(2.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ln_gamma`]: the plain call.
/// - [`ln_gamma_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`ln_gamma`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`ln_gamma`]; method: `docs/methods/gamma.md#ln_gamma`.
pub fn ln_gamma_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, ln_gamma::<T>, &LN_GAMMA_RULE)
}

/// [`ln_gamma`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma::ln_gamma_propagate;
/// let p = ln_gamma_propagate([2.5_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`ln_gamma_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`ln_gamma`]; method: `docs/methods/gamma.md#ln_gamma`.
pub fn ln_gamma_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, ln_gamma::<T>, &LN_GAMMA_RULE)
}

#[rustfmt::skip]
#[path = "generated/gamma.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{cos_pi, gamma_core, ln_gamma_1p, ln_gamma_core, ln_gamma_difference, sin_pi};
    use crate::float::Float;

    fn close(a: f64, b: f64, ulps: f64) -> bool {
        (a - b).abs() <= ulps * f64::EPSILON * b.abs()
    }

    // Given the recurrence threshold and tiny positive inputs, shift has its exact bounded count.
    #[test]
    fn recurrence_shift_boundaries() {
        for (x, expected) in [
            (10.0_f64, 0),
            (9.5, 1),
            (1.0, 9),
            (0.5, 10),
            (f64::from_bits(1), 10),
        ] {
            assert_eq!(super::shift(x), expected);
        }
        assert_eq!(super::shift(f32::from_bits(1)), 10);
        for n in 0_u32..10 {
            let x = 10.0 - f64::from(n);
            assert_eq!(super::shift(x), n);
            assert_eq!(super::shift(x - 0.5), n + 1);
            assert_eq!(super::shift(<f32 as Float>::from_f64(x)), n);
            assert_eq!(super::shift(<f32 as Float>::from_f64(x - 0.5)), n + 1);
        }
    }

    #[test]
    fn sin_pi_and_cos_pi_are_exact_at_their_zeros() {
        for n in [-7.0_f64, -2.0, -1.0, 0.0, 1.0, 3.0, 1e15] {
            assert_eq!(sin_pi(n), 0.0, "{n}");
            assert_eq!(cos_pi(n + 0.5), 0.0, "{n}");
        }
        assert!(close(sin_pi(0.5_f64), 1.0, 1.0));
        assert!(close(sin_pi(-2.5_f64), -1.0, 1.0));
        assert!(close(
            sin_pi(1e-300_f64),
            core::f64::consts::PI * 1e-300,
            2.0
        ));
        assert!(close(cos_pi(2.0_f64), 1.0, 1.0));
        assert!(close(cos_pi(1.0_f32).to_f64(), -1.0, 1.0));
    }

    #[test]
    fn ln_gamma_1p_matches_the_values_near_zero() {
        // ln Gamma(1 + a) = -gamma_E a + (pi^2 / 12) a^2 + ... for a tiny a.
        let a = 1e-10_f64;
        let v = ln_gamma_1p(a);
        let euler = 0.577_215_664_901_532_9;
        let pi2_12 = 0.822_467_033_424_113_2;
        assert!(close(v, a * (-euler + pi2_12 * a), 4.0));
        // Gamma(3/2) = sqrt(pi)/2 also exercises the series helper's fallback.
        assert!(close(
            ln_gamma_1p(0.5_f64),
            libm::log(0.5 * libm::sqrt(core::f64::consts::PI)),
            32.0
        ));
        assert_eq!(ln_gamma_1p(0.0_f64), 0.0);
        assert!(close(ln_gamma_1p(1.0_f64) + 1.0, 1.0, 2.0)); // ln Gamma(2) = 0
    }

    #[test]
    fn ln_gamma_difference_is_the_difference() {
        for (y, n) in [(10.0_f64, 1.0), (20.0, 0.5), (50.5, -10.25), (1e5, 3.0)] {
            let d = ln_gamma_difference(y, n);
            let want = ln_gamma_core(y + n) - ln_gamma_core(y);
            assert!((d - want).abs() <= 64.0 * f64::EPSILON * ln_gamma_core(y + n).abs());
        }
        // Gamma(11) / Gamma(10) = 10.
        assert!(close(
            ln_gamma_difference(10.0_f64, 1.0),
            10.0_f64.ln(),
            8.0
        ));
    }

    #[test]
    fn small_factorials_are_near_exact() {
        let mut f = 1.0_f64;
        for n in 1..=20 {
            assert!(close(gamma_core(f64::from(n)), f, 16.0), "{n}");
            f *= f64::from(n);
        }
        assert!(gamma_core(171.7_f64).is_infinite());
        assert!(gamma_core(35.1_f32).is_infinite());
    }
}
