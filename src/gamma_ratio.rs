//! The gamma ratio `Gamma(a) / Gamma(b)` and the rising factorial (Pochhammer symbol)
//! `(x)_n = Gamma(x + n) / Gamma(x)`, without overflow of the parts.
//!
//! Status: implemented. Row `GAMMA-RATIO-AND-POCHHAMMER` writes this module and its test file
//! `tests/gamma_ratio.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn gamma_ratio<T: Float>(a: T, b: T) -> Result<T, Error>
//! pub fn pochhammer<T: Float>(x: T, n: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/gamma_ratio.yaml` | `gamma_ratio`, `pochhammer` | `values.tsv gamma_ratio`, `values.tsv pochhammer` |
//!
//! Input rules: `gamma_ratio`: `crate::error::check_positive("a", a)`, then
//! `check_positive("b", b)`. `pochhammer`: `check_positive("x", x)`, then
//! `crate::error::check_non_negative("n", n)` (`n` is real, not only an integer). Release 0.1
//! takes these arguments only. The result through `crate::error::value`.
//!
//! Method (design point C5 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `limit =
//! crate::gamma::gamma_limit::<T>() - 2` (170 or 34: Gamma is finite below it); the helpers
//! are those of `crate::gamma`:
//!
//! ```text
//! gamma_ratio:
//!   a < limit and b < limit:  gamma_core(a) / gamma_core(b)
//!   otherwise:                exp(ln_gamma_core(a) - ln_gamma_core(b))
//! pochhammer:
//!   n == 0:  1
//!   k = shift(x); w = x + n; y = x + k
//!   p = product over i = 1 .. k-1 of ((x + i) / (w + i))
//!   v = p * exp(ln_gamma_difference(y, n))
//!   pochhammer = v * (x / w)   when k > 0 (the factor i = 0, multiplied last);  v when k = 0
//! ```
//!
//! `gamma_ratio(x + n, x)` is not a correct `pochhammer`: the rounding of `x + n` costs
//! `|(x + n) digamma(x + n)|` units, far above the bound when `n` is small next to `x`; the
//! fixtures have such rows.

use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::gamma::{self, gamma_core, gamma_limit, ln_gamma_core, ln_gamma_difference, shift};

/// `exp(ln Gamma(a) - ln Gamma(b))` for positive `a` and `b` of which at least one is at or
/// above the direct-gamma limit.
///
/// When both arguments are in the Stirling range the difference is
/// [`ln_gamma_difference`]: `ln_gamma_core(a) - ln_gamma_core(b)` cancels for `a ≈ b`, and
/// `Gamma(a + 1) / Gamma(a) = a` would miss its bound. Below the Stirling threshold one
/// logarithm is not large, so the two cores are subtracted.
fn exp_ln_gamma_ratio<T: Float>(a: T, b: T) -> T {
    let xs = T::from_f64(gamma::XS);
    if a < xs || b < xs {
        return (ln_gamma_core(a) - ln_gamma_core(b)).exp();
    }
    let d = if a >= b {
        ln_gamma_difference(b, a - b)
    } else {
        -ln_gamma_difference(a, b - a)
    };
    d.exp()
}

/// The ratio of two gamma values, `Gamma(a) / Gamma(b)`.
///
/// # Usage
///
/// Use for `Gamma(a) / Gamma(b)` when separate gamma values could overflow;
/// use [`pochhammer`] for `Gamma(x + n) / Gamma(x)`.
/// Both inputs are dimensionless, finite and strictly positive; negative
/// nonintegers accepted by `gamma` are not accepted here.
/// Avoid forming `x + n` for a tiny increment next to a large `x`: the sum
/// can lose the increment, so pass `x` and `n` to `pochhammer` instead.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"a"`: `a` is not finite and greater than 0.
/// - [`Error::InvalidInput`] `"b"`: `b` is not finite and greater than 0.
/// - [`Error::NoValue`]: the result is above the largest finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_ratio;
/// let one = gamma_ratio(2.5_f64, 2.5).unwrap();
/// assert_eq!(one, 1.0);
/// let v = gamma_ratio(5.0_f64, 4.0).unwrap();
/// assert!((v - 4.0).abs() <= 64.0 * f64::EPSILON * 4.0);
/// ```
///
/// # See also
///
/// - [`gamma`](crate::gamma()): single gamma value.
/// - [`pochhammer`]: rising factorial preserving a separate increment.
pub fn gamma_ratio<T: Float>(a: T, b: T) -> Result<T, Error> {
    check_positive("a", a)?;
    check_positive("b", b)?;
    let limit = gamma_limit::<T>() - T::TWO;
    let r = if a < limit && b < limit {
        gamma_core(a) / gamma_core(b)
    } else {
        exp_ln_gamma_ratio(a, b)
    };
    value(r)
}

/// The rising factorial (Pochhammer symbol) `(x)_n`.
///
/// # Usage
///
/// Use for the rising factorial `(x)_n = Gamma(x + n) / Gamma(x)`;
/// use [`gamma_ratio`] for two independently known arguments.
/// Inputs are dimensionless: finite `x > 0` and finite real `n >= 0`.
/// For integer `n` this is `x (x + 1) ... (x + n - 1)`; `n = 0` gives 1.
/// This is a rising factorial, not a falling factorial. Negative `x` or `n`
/// is invalid. Keep the increment separate to avoid rounding it away in `x + n`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is not finite and greater than 0.
/// - [`Error::InvalidInput`] `"n"`: `n` is not finite and at least 0.
/// - [`Error::NoValue`]: the result is above the largest finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_special::pochhammer;
/// assert_eq!(
///     pochhammer(2.5_f64, 0.0).unwrap(),
///     1.0
/// );
/// let v = pochhammer(3.0_f64, 4.0).unwrap();
/// // (3)_4 = 3 * 4 * 5 * 6 = 360, within 16 units of f64::EPSILON.
/// assert!((v - 360.0).abs() <= 16.0 * f64::EPSILON * 360.0);
/// ```
///
/// # See also
///
/// - [`gamma_ratio`]: ratio of two independently supplied gamma arguments.
/// - [`gamma`](crate::gamma()): single gamma value.
pub fn pochhammer<T: Float>(x: T, n: T) -> Result<T, Error> {
    check_positive("x", x)?;
    check_non_negative("n", n)?;
    if n == T::ZERO {
        return value(T::ONE);
    }
    let k = shift(x);
    let w = x + n;
    let mut p = T::ONE;
    for i in 1..k {
        let t = T::from_f64(f64::from(i));
        p = p * ((x + t) / (w + t));
    }
    let y = x + T::from_f64(f64::from(k));
    let v = p * ln_gamma_difference(y, n).exp();
    // `x / w` is last: for a tiny `x` that factor underflows if it is multiplied first.
    let r = if k > 0 { v * (x / w) } else { v };
    value(r)
}

// Validate before endpoint shortcuts, including a derived difference outside the domain.
fn check_binomial<T: Float>(n: T, k: T) -> Result<(), Error> {
    crate::error::check_finite("n", n)?;
    crate::error::check_finite("k", k)?;
    if n <= -T::ONE {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "requires n > -1, k > -1 and n - k > -1",
        });
    }
    if k <= -T::ONE || n - k <= -T::ONE {
        return Err(Error::InvalidInput {
            name: "k",
            reason: "requires n > -1, k > -1 and n - k > -1",
        });
    }
    Ok(())
}

/// The real binomial coefficient `C(n, k)`.
///
/// # Usage
/// Use for dimensionless real arguments with `n > -1`, `k > -1`, `n - k > -1`.
/// Evaluates `1 / ((n + 1) B(n - k + 1, k + 1))`; endpoints give exactly 1.
/// Use [`ln_binomial`] when the coefficient would overflow.
///
/// # Errors
/// Nonfinite inputs give [`Error::InvalidInput`] for `"n"` then `"k"`;
/// domain violations give it for `"k"`. Overflow gives [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_special::gamma_ratio::binomial;
/// assert!((binomial(5.0_f64, 2.0).unwrap() - 10.0).abs() < 1e-12);
/// ```
///
/// # See also
/// [`ln_binomial`], [`crate::beta()`], [`pochhammer`].
pub fn binomial<T: Float>(n: T, k: T) -> Result<T, Error> {
    check_binomial(n, k)?;
    if k == T::ZERO || k == n {
        return Ok(T::ONE);
    }
    let b = crate::beta::beta(n - k + T::ONE, k + T::ONE)?;
    let result = if b == T::ZERO {
        ln_binomial(n, k)?.exp()
    } else {
        T::ONE / ((n + T::ONE) * b)
    };
    // Small integer coefficients are exactly representable in f64.
    value(
        if n >= T::ZERO && n <= T::from_f64(30.0) && n == n.floor() && k == k.floor() {
            result.round()
        } else {
            result
        },
    )
}

/// The natural logarithm of the real binomial coefficient.
///
/// # Usage
/// Use for finite dimensionless `n > -1`, `k > -1`, `n - k > -1`.
/// Evaluates `-ln(n + 1) - ln B(n - k + 1, k + 1)` without coefficient overflow.
/// Endpoints `k = 0` and `k = n` give exactly 0.
///
/// # Errors
/// Nonfinite inputs give [`Error::InvalidInput`] for `"n"` then `"k"`;
/// domain violations give it for `"k"`. Nonfinite results give [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_special::gamma_ratio::ln_binomial;
/// assert_eq!(ln_binomial(1000000.0_f64, 0.0).unwrap(), 0.0);
/// ```
///
/// # See also
/// [`binomial`], [`crate::ln_beta()`], [`ln_pochhammer`].
pub fn ln_binomial<T: Float>(n: T, k: T) -> Result<T, Error> {
    check_binomial(n, k)?;
    if k == T::ZERO || k == n {
        return Ok(T::ZERO);
    }
    value(-(n + T::ONE).ln() - crate::beta::ln_beta(n - k + T::ONE, k + T::ONE)?)
}

/// The natural logarithm of the rising factorial `(x)_n`.
///
/// # Usage
/// Use for finite dimensionless `x > 0` and real `n >= 0`, preserving the increment.
/// Recurrence shifts `x` to the Stirling range before `ln_gamma_difference`.
/// This avoids overflow of the rising factorial; `n = 0` gives exactly 0.
///
/// # Errors
/// [`Error::InvalidInput`] for `"x"` then `"n"` on nonfinite or out-of-domain inputs.
/// [`Error::NoValue`] if the logarithm is not finite in the type.
///
/// # Examples
/// ```
/// use ricemath_special::gamma_ratio::ln_pochhammer;
/// assert_eq!(ln_pochhammer(0.5_f64, 0.0).unwrap(), 0.0);
/// ```
///
/// # See also
/// [`pochhammer`], [`gamma_ratio`], [`ln_binomial`].
pub fn ln_pochhammer<T: Float>(x: T, n: T) -> Result<T, Error> {
    check_positive("x", x)?;
    check_non_negative("n", n)?;
    if n == T::ZERO {
        return Ok(T::ZERO);
    }
    let k = shift(x);
    let mut result = ln_gamma_difference(x + T::from_f64(f64::from(k)), n);
    for i in 0..k {
        let base = x + T::from_f64(f64::from(i));
        let ratio = n / base;
        let correction = if ratio.is_finite() {
            ratio.ln_1p()
        } else {
            (base + n).ln() - base.ln()
        };
        result = result - correction;
    }
    value(result)
}

#[cfg(test)]
mod mutant_tests {
    use super::*;

    // At exactly the Stirling threshold the difference path is used, not the two-core path.
    #[test]
    fn threshold_uses_difference_path() {
        let xs = gamma::XS;
        let mut numerator_differs = 0;
        let mut denominator_differs = 0;
        for i in 0..60 {
            let big = 60.0_f64 + 1.37 * f64::from(i);
            let c1 = (ln_gamma_core(xs) - ln_gamma_core(big)).exp();
            let c2 = (ln_gamma_core(big) - ln_gamma_core(xs)).exp();
            if exp_ln_gamma_ratio(xs, big).to_bits() != c1.to_bits() {
                numerator_differs += 1;
            }
            if exp_ln_gamma_ratio(big, xs).to_bits() != c2.to_bits() {
                denominator_differs += 1;
            }
        }
        assert!(numerator_differs > 0);
        assert!(denominator_differs > 0);
    }
}

#[cfg(test)]
mod threshold_exact_tests {
    use super::exp_ln_gamma_ratio;

    #[test]
    fn threshold_ratio_obeys_integer_recurrence() {
        // Gamma(11) / Gamma(10) = 10, and the reverse ratio is 1/10.
        for (a, b, expected) in [(11.0_f64, 10.0, 10.0), (10.0, 11.0, 1.0 / 10.0)] {
            let actual = exp_ln_gamma_ratio(a, b);
            assert!(
                libm::fabs(actual - expected) <= 4.0 * f64::EPSILON * expected,
                "a={a}, b={b}, actual={actual}, expected={expected}"
            );
        }
    }
}
