//! The gamma ratio `Gamma(a) / Gamma(b)` and the rising factorial (Pochhammer symbol)
//! `(x)_n = Gamma(x + n) / Gamma(x)`, without overflow of the parts.
//!
//! The module and its test file
//! `tests/gamma_ratio.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/gamma_ratio.yaml`.
pub fn gamma_ratio<T: Float>(a: T, b: T) -> Result<T, Error>
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/gamma_ratio.yaml`.
pub fn pochhammer<T: Float>(x: T, n: T) -> Result<T, Error>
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
use crate::polygamma::digamma;
use crate::uncertain::{Measured, NRule, Propagated, Uncertain, UncertainError, nary, nary_u};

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
/// It divides two gamma values without storing them: use it when `a` and `b` are large and close to
/// each other.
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
/// # How it fits
///
/// For a rising product, call [`pochhammer`]. Do not use a gamma
/// ratio of `x` plus `n` over `x` for it. The code is the same as that of
/// [`gamma`](crate::gamma::gamma) and [`ln_gamma`](crate::gamma::ln_gamma). See the [gamma
/// function](https://en.wikipedia.org/wiki/Gamma_function).
///
/// # See also
///
/// - [`gamma`](crate::gamma()): single gamma value.
/// - [`pochhammer`]: rising factorial preserving a separate increment.
///
/// # References
///
/// Method: `docs/methods/gamma_ratio.md#gamma_ratio`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 5.2.1; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/gamma_ratio.yaml`.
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
/// It gives the product x (x + 1) (x + 2) ... for `n` factors, and `n` need not be a whole number:
/// use it in series and counting formulas.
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
/// # How it fits
///
/// It is the safe form of [`gamma_ratio`] when `n` is small next
/// to `x`. [`ln_pochhammer`] gives its logarithm. See the
/// [rising factorial](https://en.wikipedia.org/wiki/Falling_and_rising_factorials).
///
/// # See also
///
/// - [`gamma_ratio`]: ratio of two independently supplied gamma arguments.
/// - [`gamma`](crate::gamma()): single gamma value.
///
/// # References
///
/// Method: `docs/methods/gamma_ratio.md#pochhammer`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 5.2.4, 5.2.5; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/gamma_ratio.yaml`.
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
/// # How it fits
///
/// It is built from [`beta`](crate::beta::beta). [`ln_binomial`]
/// gives the logarithm, and [`pochhammer`] is a related product.
/// See the [binomial coefficient](https://en.wikipedia.org/wiki/Binomial_coefficient).
///
/// # See also
/// [`ln_binomial`], [`crate::beta()`], [`pochhammer`].
///
/// # References
///
/// Method: `docs/methods/gamma_ratio.md#binomial`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/binomial.yaml`.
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
/// # How it fits
///
/// It is built from [`ln_beta`](crate::beta::ln_beta). [`binomial`]
/// gives the plain value, and [`ln_pochhammer`] is a related
/// logarithm.
///
/// # See also
/// [`binomial`], [`crate::ln_beta()`], [`ln_pochhammer`].
///
/// # References
///
/// Method: `docs/methods/gamma_ratio.md#ln_binomial`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/binomial.yaml`.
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
/// # How it fits
///
/// It is the logarithm of [`pochhammer`].
/// [`gamma_ratio`] and
/// [`ln_binomial`] are related. See the [rising
/// factorial](https://en.wikipedia.org/wiki/Falling_and_rising_factorials).
///
/// # See also
/// [`pochhammer`], [`gamma_ratio`], [`ln_binomial`].
///
/// # References
///
/// Method: `docs/methods/gamma_ratio.md#ln_pochhammer`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/binomial.yaml`.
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

// Uncertain forms: `_u` takes `Measured` numbers; `_propagate` takes arrays and gives the gradient.

fn psi(x: f64) -> f64 {
    digamma::<f64>(x).unwrap_or(f64::NAN)
}

const INF: f64 = f64::INFINITY;

const GAMMA_RATIO_RULE: NRule<2> = NRule {
    names: ["a", "b"],
    lo: [0.0, 0.0],
    hi: [INF, INF],
    plain64: |v| gamma_ratio::<f64>(v[0], v[1]),
    grad: |v, y| [y * psi(v[0]), -y * psi(v[1])],
};

const POCHHAMMER_RULE: NRule<2> = NRule {
    names: ["x", "n"],
    lo: [0.0, 0.0],
    hi: [INF, INF],
    plain64: |v| pochhammer::<f64>(v[0], v[1]),
    grad: |v, y| {
        let top = psi(v[0] + v[1]);
        [y * (top - psi(v[0])), y * top]
    },
};

const LN_POCHHAMMER_RULE: NRule<2> = NRule {
    names: ["x", "n"],
    lo: [0.0, 0.0],
    hi: [INF, INF],
    plain64: |v| ln_pochhammer::<f64>(v[0], v[1]),
    grad: |v, _y| {
        let top = psi(v[0] + v[1]);
        [top - psi(v[0]), top]
    },
};

const BINOMIAL_RULE: NRule<2> = NRule {
    names: ["n", "k"],
    lo: [-1.0, -1.0],
    hi: [INF, INF],
    plain64: |v| binomial::<f64>(v[0], v[1]),
    grad: |v, y| {
        let rest = psi(v[0] - v[1] + 1.0);
        [y * (psi(v[0] + 1.0) - rest), y * (rest - psi(v[1] + 1.0))]
    },
};

const LN_BINOMIAL_RULE: NRule<2> = NRule {
    names: ["n", "k"],
    lo: [-1.0, -1.0],
    hi: [INF, INF],
    plain64: |v| ln_binomial::<f64>(v[0], v[1]),
    grad: |v, _y| {
        let rest = psi(v[0] - v[1] + 1.0);
        [psi(v[0] + 1.0) - rest, rest - psi(v[1] + 1.0)]
    },
};

/// [`gamma_ratio`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for `a` and one for `b`. The value has the bits of the plain result.
/// The warning `near_limit` names the input when its value plus or minus 2 standard deviations
/// reaches 0.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::gamma_ratio::{gamma_ratio, gamma_ratio_u};
/// let a = Measured::new(5.0_f64, 0.01).unwrap();
/// let b = Measured::new(4.0_f64, 0.02).unwrap();
/// let r = gamma_ratio_u(a, b).unwrap();
/// assert_eq!(r.value.to_bits(), gamma_ratio(5.0_f64, 4.0).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`gamma_ratio`]: the plain call.
/// - [`gamma_ratio_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`gamma_ratio`]; method: `docs/methods/gamma_ratio.md#gamma_ratio`.
pub fn gamma_ratio_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([a, b], |v| gamma_ratio(v[0], v[1]), &GAMMA_RATIO_RULE)
}

/// [`gamma_ratio`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`gamma_ratio_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_ratio::gamma_ratio_propagate;
/// let p = gamma_ratio_propagate([5.0_f64, 4.0], [0.0, 0.0], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - [`gamma_ratio_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`gamma_ratio`]; method: `docs/methods/gamma_ratio.md#gamma_ratio`.
pub fn gamma_ratio_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| gamma_ratio(v[0], v[1]),
        &GAMMA_RATIO_RULE,
    )
}

/// [`pochhammer`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for `x` and one for `n`. The value has the bits of the plain result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::gamma_ratio::{pochhammer, pochhammer_u};
/// let x = Measured::new(2.0_f64, 0.01).unwrap();
/// let n = Measured::new(3.0_f64, 0.02).unwrap();
/// let r = pochhammer_u(x, n).unwrap();
/// assert_eq!(r.value.to_bits(), pochhammer(2.0_f64, 3.0).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`pochhammer`]: the plain call.
/// - [`pochhammer_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`pochhammer`]; method: `docs/methods/gamma_ratio.md#pochhammer`.
pub fn pochhammer_u<T: Float>(
    x: Measured<T>,
    n: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([x, n], |v| pochhammer(v[0], v[1]), &POCHHAMMER_RULE)
}

/// [`pochhammer`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// As [`gamma_ratio_propagate`].
///
/// # Errors
///
/// As [`pochhammer_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_ratio::pochhammer_propagate;
/// let p = pochhammer_propagate([2.0_f64, 3.0], [0.1, 0.1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`pochhammer_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`pochhammer`]; method: `docs/methods/gamma_ratio.md#pochhammer`.
pub fn pochhammer_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| pochhammer(v[0], v[1]),
        &POCHHAMMER_RULE,
    )
}

/// [`ln_pochhammer`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// As [`pochhammer_u`], for the logarithm.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::gamma_ratio::{ln_pochhammer, ln_pochhammer_u};
/// let x = Measured::new(2.0_f64, 0.01).unwrap();
/// let n = Measured::new(3.0_f64, 0.02).unwrap();
/// let r = ln_pochhammer_u(x, n).unwrap();
/// assert_eq!(r.value.to_bits(), ln_pochhammer(2.0_f64, 3.0).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`ln_pochhammer`]: the plain call.
/// - [`ln_pochhammer_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`ln_pochhammer`]; method: `docs/methods/gamma_ratio.md#ln_pochhammer`.
pub fn ln_pochhammer_u<T: Float>(
    x: Measured<T>,
    n: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([x, n], |v| ln_pochhammer(v[0], v[1]), &LN_POCHHAMMER_RULE)
}

/// [`ln_pochhammer`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// As [`gamma_ratio_propagate`].
///
/// # Errors
///
/// As [`ln_pochhammer_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_ratio::ln_pochhammer_propagate;
/// let p = ln_pochhammer_propagate([2.0_f64, 3.0], [0.1, 0.1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ln_pochhammer_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`ln_pochhammer`]; method: `docs/methods/gamma_ratio.md#ln_pochhammer`.
pub fn ln_pochhammer_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| ln_pochhammer(v[0], v[1]),
        &LN_POCHHAMMER_RULE,
    )
}

/// [`binomial`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for `n` and one for `k`. The value has the bits of the plain result.
/// The standard deviation uses the derivative of the real-argument formula.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::gamma_ratio::{binomial, binomial_u};
/// let n = Measured::new(5.5_f64, 0.01).unwrap();
/// let k = Measured::new(2.0_f64, 0.02).unwrap();
/// let r = binomial_u(n, k).unwrap();
/// assert_eq!(r.value.to_bits(), binomial(5.5_f64, 2.0).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`binomial`]: the plain call.
/// - [`binomial_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`binomial`]; method: `docs/methods/gamma_ratio.md#binomial`.
pub fn binomial_u<T: Float>(
    n: Measured<T>,
    k: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([n, k], |v| binomial(v[0], v[1]), &BINOMIAL_RULE)
}

/// [`binomial`] with arrays of value and standard deviation, an optional correlation matrix and
/// the gradient.
///
/// # Usage
///
/// As [`gamma_ratio_propagate`].
///
/// # Errors
///
/// As [`binomial_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_ratio::binomial_propagate;
/// let p = binomial_propagate([5.5_f64, 2.0], [0.1, 0.1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`binomial_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`binomial`]; method: `docs/methods/gamma_ratio.md#binomial`.
pub fn binomial_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| binomial(v[0], v[1]),
        &BINOMIAL_RULE,
    )
}

/// [`ln_binomial`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// As [`binomial_u`], for the logarithm.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::gamma_ratio::{ln_binomial, ln_binomial_u};
/// let n = Measured::new(5.5_f64, 0.01).unwrap();
/// let k = Measured::new(2.0_f64, 0.02).unwrap();
/// let r = ln_binomial_u(n, k).unwrap();
/// assert_eq!(r.value.to_bits(), ln_binomial(5.5_f64, 2.0).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`ln_binomial`]: the plain call.
/// - [`ln_binomial_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`ln_binomial`]; method: `docs/methods/gamma_ratio.md#ln_binomial`.
pub fn ln_binomial_u<T: Float>(
    n: Measured<T>,
    k: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([n, k], |v| ln_binomial(v[0], v[1]), &LN_BINOMIAL_RULE)
}

/// [`ln_binomial`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// As [`gamma_ratio_propagate`].
///
/// # Errors
///
/// As [`ln_binomial_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_ratio::ln_binomial_propagate;
/// let p = ln_binomial_propagate([5.5_f64, 2.0], [0.1, 0.1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ln_binomial_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`ln_binomial`]; method: `docs/methods/gamma_ratio.md#ln_binomial`.
pub fn ln_binomial_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| ln_binomial(v[0], v[1]),
        &LN_BINOMIAL_RULE,
    )
}

#[rustfmt::skip]
#[path = "generated/gamma_ratio.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutant_tests {
    use super::*;

    // At exactly the Stirling threshold the difference path is used, not the two-core path.
    #[test]
    fn threshold_uses_difference_path() {
        let xs = gamma::XS;
        let mut first = 0;
        let mut second = 0;
        for i in 0..60 {
            let big = 60.0_f64 + 1.37 * f64::from(i);
            let c1 = (ln_gamma_core(xs) - ln_gamma_core(big)).exp();
            let c2 = (ln_gamma_core(big) - ln_gamma_core(xs)).exp();
            if exp_ln_gamma_ratio(xs, big).to_bits() != c1.to_bits() {
                first += 1;
            }
            if exp_ln_gamma_ratio(big, xs).to_bits() != c2.to_bits() {
                second += 1;
            }
        }
        assert!(first > 0, "a at the threshold takes the difference path");
        assert!(second > 0, "b at the threshold takes the difference path");
    }
}
