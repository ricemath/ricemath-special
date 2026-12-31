//! The regularized incomplete beta function
//! `I_x(a, b) = (1 / B(a, b)) * integral from 0 to x of t^(a-1) (1 - t)^(b-1) dt`.
//!
//! The module and its test file
//! `tests/incomplete_beta.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/incomplete_beta.yaml`.
pub fn beta_inc<T: Float>(a: T, b: T, x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/incomplete_beta.yaml` | `beta_inc` | `values.tsv beta_inc` |
//!
//! Input rules: `crate::error::check_positive("a", a)`, `check_positive("b", b)`, then
//! `crate::error::check_range("x", x, 0, 1)`. `I_0 = 0`, `I_1 = 1`. A result below the
//! smallest normal value is returned rounded (possibly 0).
//!
//! Method (design point C7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `ln_gamma_core` is the
//! crate-internal helper of `crate::gamma` (the row of `ln_beta` runs at the same time; do not
//! call it):
//!
//! ```text
//! lnb = ln_gamma_core(a) + ln_gamma_core(b) - ln_gamma_core(a + b)
//! x < (a + 1) / (a + b + 2):            (no swap)
//!   pre = exp(a ln x + b ln_1p(-x) - lnb - ln a);  (p, q, y) = (a, b, x)
//! otherwise:                            (swap: I_x(a, b) = 1 - I_(1-x)(b, a))
//!   pre = exp(b ln_1p(-x) + a ln x - lnb - ln b);  (p, q, y) = (b, a, 1 - x)
//! f = crate::cf::continued_fraction(1, |j| (d_j, 1), 200_000) with, for m >= 0,
//!   d_(2m+1) = -(p + m)(p + q + m) y / ((p + 2m)(p + 2m + 1))
//!   d_(2m)   = m (q - m) y / ((p + 2m - 1)(p + 2m))
//! v = pre / f;  I = v (no swap) or 1 - v (swap)
//! ```
//!
//! In the swapped case the prefactor uses `ln x` and `ln_1p(-x)` of the exact `x`, not of
//! the rounded `1 - x`.

use crate::cf::continued_fraction;
use crate::error::{Error, check_finite, check_non_negative, check_positive, check_range, value};
use crate::float::Float;
use crate::gamma::ln_gamma_core;
use crate::uncertain::{Measured, NRule, Propagated, Uncertain, UncertainError, nary, nary_u};

/// The regularized incomplete beta function
/// `I_x(a, b) = integral_0^x t^(a-1) (1-t)^(b-1) dt / B(a, b)`.
/// It gives the chance that a beta-distributed random value is at most `x`: use it for rates and
/// fractions, and for t, F and binomial tests.
///
/// # Usage
///
/// Use for a beta-distribution cumulative probability, already divided by
/// [`beta`](crate::beta()); use [`beta_inc_inv`](crate::beta_inc_inv()) for a quantile.
/// All inputs are dimensionless: finite shapes `a > 0`, `b > 0`, and finite
/// coordinate `x` in `[0, 1]`. The endpoints return exactly 0 and 1.
/// Do not confuse this regularized value with the unnormalized integral.
/// Use [`beta_inc_c`] for the complement without losing a small upper tail
/// to subtraction. Underflow returns a rounded value.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: invalid `a`, `b`, or `x`, checked in that order.
/// - [`Error::NoConvergence`]: the continued fraction exceeds its term limit.
/// - [`Error::NoValue`]: the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_special::beta_inc;
/// assert_eq!(beta_inc(2.0_f64, 3.0, 0.0).unwrap(), 0.0);
/// assert_eq!(beta_inc(2.0_f64, 3.0, 1.0).unwrap(), 1.0);
/// // I_x(1, 1) = x, within 16 machine epsilons here.
/// assert!((beta_inc(1.0_f64, 1.0, 0.25).unwrap() - 0.25).abs()
///     <= 16.0 * f64::EPSILON * 0.25);
/// ```
///
/// # How it fits
///
/// [`beta_inc_c`] gives the upper tail, and
/// [`beta_inc_inv`](crate::beta_inc_inv::beta_inc_inv) runs it backward.
/// [`student_t_cdf`],
/// [`f_cdf`] and
/// [`binomial_cdf`] build on it. See the [incomplete beta
/// function](https://en.wikipedia.org/wiki/Beta_function#Incomplete_beta_function).
///
/// # See also
///
/// - [`beta_inc_inv`](crate::beta_inc_inv()): inverse in the coordinate x.
/// - [`beta`](crate::beta()): complete normalization integral.
///
/// # References
///
/// Method: `docs/methods/incomplete_beta.md#beta_inc`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/incomplete_beta.yaml`.
pub fn beta_inc<T: Float>(a: T, b: T, x: T) -> Result<T, Error> {
    let (v, swap) = beta_inc_parts(a, b, x)?;
    value(if swap { T::ONE - v } else { v })
}

/// The complement `1 - I_x(a, b)` of the regularized incomplete beta function.
///
/// # Usage
///
/// Use this function for the upper beta tail, especially when [`beta_inc`] is near 1.
/// All arguments and the returned probability are dimensionless.
///
/// Both shapes must be finite and positive, and `x` finite and in `[0, 1]`.
/// The endpoints return exactly 1 and 0. The upper tail is evaluated directly
/// on the swapped side, avoiding cancellation when `I_x` is near 1.
/// Results below the smallest normal value are rounded, possibly to 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: invalid `a`, `b`, or `x`, checked in that order.
/// - [`Error::NoConvergence`]: the continued fraction exceeds its term limit.
/// - [`Error::NoValue`]: the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_special::incomplete_beta::beta_inc_c;
/// assert_eq!(beta_inc_c(2.0_f64, 3.0, 0.0).unwrap(), 1.0);
/// assert_eq!(beta_inc_c(2.0_f64, 3.0, 1.0).unwrap(), 0.0);
/// assert!((beta_inc_c(1.0_f64, 3.0, 0.9).unwrap() - 0.001).abs()
///     <= 64.0 * f64::EPSILON * 0.001);
/// ```
///
/// # How it fits
///
/// It is the upper tail that goes with [`beta_inc`].
/// [`beta_inc_inv`](crate::beta_inc_inv::beta_inc_inv) inverts the lower tail. See the [incomplete
/// beta function](https://en.wikipedia.org/wiki/Beta_function#Incomplete_beta_function).
///
/// # See also
///
/// [`beta_inc`] gives the lower tail; [`crate::beta_inc_inv::beta_inc_inv`]
/// inverts the lower-tail probability.
///
/// # References
///
/// Method: `docs/methods/incomplete_beta.md#beta_inc_c`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/beta_inc_c.yaml`.
pub fn beta_inc_c<T: Float>(a: T, b: T, x: T) -> Result<T, Error> {
    let (v, swap) = beta_inc_parts(a, b, x)?;
    value(if swap { v } else { T::ONE - v })
}

fn beta_inc_parts<T: Float>(a: T, b: T, x: T) -> Result<(T, bool), Error> {
    check_positive("a", a)?;
    check_positive("b", b)?;
    check_range("x", x, T::ZERO, T::ONE)?;
    if x == T::ZERO {
        return Ok((T::ZERO, false));
    }
    if x == T::ONE {
        return Ok((T::ZERO, true));
    }

    // Symmetry fixes this value exactly, avoiding prefactor rounding at the midpoint.
    if a == b && x == T::HALF {
        return Ok((T::HALF, false));
    }

    let lnb = ln_gamma_core(a) + ln_gamma_core(b) - ln_gamma_core(a + b);
    let swap = x >= (a + T::ONE) / (a + b + T::TWO);
    let (pre, p, q, y) = if swap {
        (
            (b * (-x).ln_1p() + a * x.ln() - lnb - b.ln()).exp(),
            b,
            a,
            T::ONE - x,
        )
    } else {
        (
            (a * x.ln() + b * (-x).ln_1p() - lnb - a.ln()).exp(),
            a,
            b,
            x,
        )
    };
    let f = continued_fraction(
        T::ONE,
        |j| {
            let m = T::from_f64(f64::from(j / 2));
            let twice_m = T::TWO * m;
            let d = if j % 2 == 1 {
                -(p + m) * (p + q + m) * y / ((p + twice_m) * (p + twice_m + T::ONE))
            } else {
                m * (q - m) * y / ((p + twice_m - T::ONE) * (p + twice_m))
            };
            (d, T::ONE)
        },
        200_000,
    )?;
    let v = pre / f;
    Ok((v, swap))
}

/// Student t cumulative probability with finite `df > 0` and finite `t`.
/// # Usage
/// Returns `P(T <= t)` using the smaller beta coordinate.
/// # Errors
/// Invalid inputs are checked in signature order; beta evaluation errors propagate.
/// # Examples
/// `ricemath_special::incomplete_beta::student_t_cdf(2.0, 0.0)` returns `Ok(0.5)`.
///
/// # How it fits
///
/// It is built on [`beta_inc`] and
/// [`beta_inc_c`]. See the [Student's
/// t-distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution).
///
/// # See also
/// [`beta_inc`], [`beta_inc_c`].
///
/// # References
///
/// Method: `docs/methods/incomplete_beta.md#student_t_cdf`. Sources (a locator is written only if it was read):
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
/// Formula, domain and citation record: `spec/beta_distributions.yaml`.
pub fn student_t_cdf<T: Float>(df: T, t: T) -> Result<T, Error> {
    check_positive("df", df)?;
    check_finite("t", t)?;
    let s = t.abs() / df.sqrt();
    let h = if s < T::ONE {
        let r = s * s;
        beta_inc_c(T::HALF, df / T::TWO, r / (T::ONE + r))? / T::TWO
    } else {
        let r = (T::ONE / s) * (T::ONE / s);
        beta_inc(df / T::TWO, T::HALF, r / (T::ONE + r))? / T::TWO
    };
    Ok(if t <= T::ZERO { h } else { T::ONE - h })
}

/// F distribution cumulative probability for finite positive degrees and finite `x >= 0`.
/// # Usage
/// Returns `P(F <= x)` using the beta coordinate away from one.
/// # Errors
/// Invalid inputs are checked in signature order; beta evaluation errors propagate.
/// # Examples
/// `ricemath_special::incomplete_beta::f_cdf(2.0, 3.0, 0.0)` returns `Ok(0.0)`.
///
/// # How it fits
///
/// It is built on [`beta_inc`] and
/// [`beta_inc_c`]. [`f_sf`] gives the upper tail. See the
/// [F-distribution](https://en.wikipedia.org/wiki/F-distribution).
///
/// # See also
/// [`f_sf`].
///
/// # References
///
/// Method: `docs/methods/incomplete_beta.md#f_cdf`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/beta_distributions.yaml`.
pub fn f_cdf<T: Float>(d1: T, d2: T, x: T) -> Result<T, Error> {
    let (a, b, z, swap) = f_coordinate(d1, d2, x)?;
    if swap {
        beta_inc_c(b, a, z)
    } else {
        beta_inc(a, b, z)
    }
}

/// F distribution survival probability for finite positive degrees and finite `x >= 0`.
/// # Usage
/// Returns `P(F > x)` directly, preserving a small upper tail.
/// # Errors
/// Invalid inputs are checked in signature order; beta evaluation errors propagate.
/// # Examples
/// `ricemath_special::incomplete_beta::f_sf(2.0, 3.0, 0.0)` returns `Ok(1.0)`.
///
/// # How it fits
///
/// It is built on [`beta_inc`] and
/// [`beta_inc_c`]. [`f_cdf`] gives the lower tail. See the
/// [F-distribution](https://en.wikipedia.org/wiki/F-distribution).
///
/// # See also
/// [`f_cdf`].
///
/// # References
///
/// Method: `docs/methods/incomplete_beta.md#f_sf`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/beta_distributions.yaml`.
pub fn f_sf<T: Float>(d1: T, d2: T, x: T) -> Result<T, Error> {
    let (a, b, z, swap) = f_coordinate(d1, d2, x)?;
    if swap {
        beta_inc(b, a, z)
    } else {
        beta_inc_c(a, b, z)
    }
}

fn f_coordinate<T: Float>(d1: T, d2: T, x: T) -> Result<(T, T, T, bool), Error> {
    check_positive("d1", d1)?;
    check_positive("d2", d2)?;
    check_non_negative("x", x)?;
    let mut r = if x <= T::ONE {
        (d1 * x) / d2
    } else {
        d1 / (d2 / x)
    };
    if x > T::ZERO && (r == T::ZERO || !r.is_finite()) {
        r = (d1.ln() + x.ln() - d2.ln()).exp();
    }
    let swap = r > T::ONE;
    if swap {
        r = T::ONE / r;
    }
    Ok((d1 / T::TWO, d2 / T::TWO, r / (T::ONE + r), swap))
}

/// Binomial cumulative probability for whole finite `k`, whole finite `n >= 0`, and `p` in `[0,1]`.
/// # Usage
/// Returns `P(X <= k)`, including zero below the support and one at or above `n`.
/// # Errors
/// Invalid inputs are checked in signature order; beta evaluation errors propagate.
/// # Examples
/// `ricemath_special::incomplete_beta::binomial_cdf(10.0, 10.0, 0.5)` returns `Ok(1.0)`.
///
/// # How it fits
///
/// It is built on [`beta_inc_c`]. See the [binomial
/// distribution](https://en.wikipedia.org/wiki/Binomial_distribution).
///
/// # See also
/// [`beta_inc_c`].
///
/// # References
///
/// Method: `docs/methods/incomplete_beta.md#binomial_cdf`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/beta_distributions.yaml`.
pub fn binomial_cdf<T: Float>(k: T, n: T, p: T) -> Result<T, Error> {
    check_finite("k", k)?;
    check_range("k", k, k.floor(), k.floor())?;
    check_non_negative("n", n)?;
    check_range("n", n, n.floor(), n.floor())?;
    check_range("p", p, T::ZERO, T::ONE)?;
    if k < T::ZERO {
        return Ok(T::ZERO);
    }
    if k >= n {
        return Ok(T::ONE);
    }
    beta_inc_c(k + T::ONE, n - k, p)
}

// Uncertain forms: `_u` takes `Measured` numbers; `_propagate` takes arrays and gives the gradient.
// The slopes in `a` and `b` come from forward-mode derivatives of the same continued fraction
// that the plain call uses, evaluated from the tail. The slope in `x` is the beta density.

const INF: f64 = f64::INFINITY;

#[derive(Clone, Copy)]
struct Dual {
    v: f64,
    d: [f64; 2],
}

impl Dual {
    fn var(v: f64, i: usize) -> Self {
        let mut d = [0.0; 2];
        if let Some(s) = d.get_mut(i) {
            *s = 1.0;
        }
        Self { v, d }
    }
    fn cst(v: f64) -> Self {
        Self { v, d: [0.0; 2] }
    }
    fn lift(self, v: f64, slope: f64) -> Self {
        let [a, b] = self.d;
        Self {
            v,
            d: [slope * a, slope * b],
        }
    }
    fn ln(self) -> Self {
        self.lift(self.v.ln(), 1.0 / self.v)
    }
    fn exp(self) -> Self {
        let e = self.v.exp();
        self.lift(e, e)
    }
}

impl core::ops::Add for Dual {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let ([a, b], [c, d]) = (self.d, o.d);
        Self {
            v: self.v + o.v,
            d: [a + c, b + d],
        }
    }
}

impl core::ops::Sub for Dual {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        let ([a, b], [c, d]) = (self.d, o.d);
        Self {
            v: self.v - o.v,
            d: [a - c, b - d],
        }
    }
}

impl core::ops::Mul for Dual {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let ([a, b], [c, d]) = (self.d, o.d);
        Self {
            v: self.v * o.v,
            d: [a * o.v + self.v * c, b * o.v + self.v * d],
        }
    }
}

impl core::ops::Div for Dual {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        let ([a, b], [c, d]) = (self.d, o.d);
        Self {
            v: q,
            d: [(a - q * c) / o.v, (b - q * d) / o.v],
        }
    }
}

fn lg(x: f64) -> f64 {
    crate::gamma::ln_gamma::<f64>(x).unwrap_or(f64::NAN)
}

fn psi(x: f64) -> f64 {
    crate::polygamma::digamma::<f64>(x).unwrap_or(f64::NAN)
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

/// `ln B(a, b)`.
fn ln_b(a: f64, b: f64) -> f64 {
    lg(a) + lg(b) - lg(a + b)
}

/// The beta density at `x` with `xc = 1 - x`, also at the two ends.
pub(crate) fn beta_density(a: f64, b: f64, x: f64, xc: f64) -> f64 {
    if x <= 0.0 {
        return if a < 1.0 {
            INF
        } else if same(a, 1.0) {
            b
        } else {
            0.0
        };
    }
    if xc <= 0.0 {
        return if b < 1.0 {
            INF
        } else if same(b, 1.0) {
            a
        } else {
            0.0
        };
    }
    ((a - 1.0) * x.ln() + (b - 1.0) * xc.ln() - ln_b(a, b)).exp()
}

/// The derivatives of `I_x(a, b)` with respect to `a` and `b` (`xc = 1 - x`).
pub(crate) fn beta_inc_ab(a: f64, b: f64, x: f64, xc: f64) -> [f64; 2] {
    if x <= 0.0 || xc <= 0.0 {
        return [0.0, 0.0];
    }
    let (da, db) = (Dual::var(a, 0), Dual::var(b, 1));
    let (pa, pb, pab) = (psi(a), psi(b), psi(a + b));
    let lnb = Dual {
        v: ln_b(a, b),
        d: [pa - pab, pb - pab],
    };
    let swap = x >= (a + 1.0) / (a + b + 2.0);
    let (p, q, y, pre) = if swap {
        let pre = (db * Dual::cst(xc.ln()) + da * Dual::cst(x.ln()) - lnb - db.ln()).exp();
        (db, da, Dual::cst(xc), pre)
    } else {
        let pre = (da * Dual::cst(x.ln()) + db * Dual::cst(xc.ln()) - lnb - da.ln()).exp();
        (da, db, Dual::cst(x), pre)
    };
    let one = Dual::cst(1.0);
    let zero = Dual::cst(0.0);
    let mut terms = 64_u32;
    let mut last = f64::NAN;
    let mut f = one;
    while terms <= 1 << 17 {
        let mut g = one;
        for j in (1..=terms).rev() {
            let m = Dual::cst(f64::from(j / 2));
            let two_m = m + m;
            let t = if j % 2 == 1 {
                (zero - (p + m) * (p + q + m)) * y / ((p + two_m) * (p + two_m + one))
            } else {
                m * (q - m) * y / ((p + two_m - one) * (p + two_m))
            };
            g = one + t / g;
        }
        f = g;
        if (f.v - last).abs() <= 1e-16 * f.v.abs() {
            break;
        }
        last = f.v;
        terms *= 2;
    }
    let v = pre / f;
    if swap { [-v.d[0], -v.d[1]] } else { v.d }
}

const BETA_INC_RULE: NRule<3> = NRule {
    names: ["a", "b", "x"],
    lo: [0.0, 0.0, 0.0],
    hi: [INF, INF, 1.0],
    plain64: |v| beta_inc::<f64>(v[0], v[1], v[2]),
    grad: |v, _y| {
        let [a, b, x] = *v;
        let [da, db] = beta_inc_ab(a, b, x, 1.0 - x);
        [da, db, beta_density(a, b, x, 1.0 - x)]
    },
};

const BETA_INC_C_RULE: NRule<3> = NRule {
    names: ["a", "b", "x"],
    lo: [0.0, 0.0, 0.0],
    hi: [INF, INF, 1.0],
    plain64: |v| beta_inc_c::<f64>(v[0], v[1], v[2]),
    grad: |v, _y| {
        let [a, b, x] = *v;
        let [da, db] = beta_inc_ab(a, b, x, 1.0 - x);
        [-da, -db, -beta_density(a, b, x, 1.0 - x)]
    },
};

const STUDENT_T_RULE: NRule<2> = NRule {
    names: ["df", "t"],
    lo: [0.0, -INF],
    hi: [INF, INF],
    plain64: |v| student_t_cdf::<f64>(v[0], v[1]),
    grad: |v, _y| {
        let [df, t] = *v;
        let h = df.midpoint(1.0);
        let pdf = (lg(h)
            - lg(df / 2.0)
            - 0.5 * (df * core::f64::consts::PI).ln()
            - h * (t * t / df).ln_1p())
        .exp();
        if same(t.abs(), 0.0) {
            return [0.0, pdf];
        }
        let den = df + t * t;
        let (z, zc) = (df / den, t * t / den);
        let [da, _] = beta_inc_ab(df / 2.0, 0.5, z, zc);
        let dens = beta_density(df / 2.0, 0.5, z, zc);
        let di = 0.5 * da + dens * (t * t) / (den * den);
        let s = if t > 0.0 { -0.5 } else { 0.5 };
        [s * di, pdf]
    },
};

fn f_grad(v: &[f64; 3]) -> [f64; 3] {
    let [d1, d2, x] = *v;
    let (a, b) = (d1 / 2.0, d2 / 2.0);
    let s = d1 * x + d2;
    let (w, wc) = (d1 * x / s, d2 / s);
    let dens = beta_density(a, b, w, wc);
    if x <= 0.0 {
        return [0.0, 0.0, dens * d1 / d2];
    }
    let [da, db] = beta_inc_ab(a, b, w, wc);
    let s2 = s * s;
    [
        0.5 * da + dens * x * d2 / s2,
        0.5 * db - dens * d1 * x / s2,
        dens * d1 * d2 / s2,
    ]
}

const F_CDF_RULE: NRule<3> = NRule {
    names: ["d1", "d2", "x"],
    lo: [0.0, 0.0, 0.0],
    hi: [INF, INF, INF],
    plain64: |v| f_cdf::<f64>(v[0], v[1], v[2]),
    grad: |v, _y| f_grad(v),
};

const F_SF_RULE: NRule<3> = NRule {
    names: ["d1", "d2", "x"],
    lo: [0.0, 0.0, 0.0],
    hi: [INF, INF, INF],
    plain64: |v| f_sf::<f64>(v[0], v[1], v[2]),
    grad: |v, _y| f_grad(v).map(|g| -g),
};

const BINOMIAL_CDF_RULE: NRule<3> = NRule {
    names: ["k", "n", "p"],
    lo: [-INF, -INF, 0.0],
    hi: [INF, INF, 1.0],
    plain64: |v| binomial_cdf::<f64>(v[0], v[1], v[2]),
    grad: |v, _y| {
        let [k, n, p] = *v;
        if k < 0.0 || k >= n {
            return [0.0, 0.0, 0.0];
        }
        [0.0, 0.0, -beta_density(k + 1.0, n - k, p, 1.0 - p)]
    },
};

/// [`beta_inc`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number each for `a`, `b` and `x`. The value has the bits of the plain
/// result. The slope in `x` is the beta density; the slopes in `a` and `b` are exact derivatives
/// of the continued fraction of the plain call.
///
/// The warning `near_limit` names the input when its value plus or minus 2 standard deviations
/// reaches a limit of its range.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::incomplete_beta::{beta_inc, beta_inc_u};
/// let a = Measured::new(2.0_f64, 0.01).unwrap();
/// let b = Measured::new(3.0_f64, 0.01).unwrap();
/// let x = Measured::new(0.4_f64, 0.01).unwrap();
/// let r = beta_inc_u(a, b, x).unwrap();
/// assert_eq!(r.value.to_bits(), beta_inc(2.0_f64, 3.0, 0.4).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`beta_inc`]: the plain call.
/// - [`beta_inc_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`beta_inc`]; method: `docs/methods/incomplete_beta.md#beta_inc`.
pub fn beta_inc_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([a, b, x], |v| beta_inc(v[0], v[1], v[2]), &BETA_INC_RULE)
}

/// [`beta_inc`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`beta_inc_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::incomplete_beta::beta_inc_propagate;
/// let p = beta_inc_propagate([1.0_f64, 1.0, 0.25], [0.0; 3], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!((p.gradient[2] - 1.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`beta_inc_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`beta_inc`]; method: `docs/methods/incomplete_beta.md#beta_inc`.
pub fn beta_inc_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| beta_inc(v[0], v[1], v[2]),
        &BETA_INC_RULE,
    )
}

/// [`beta_inc_c`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number each for `a`, `b` and `x`. The value has the bits of the plain
/// result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::incomplete_beta::{beta_inc_c, beta_inc_c_u};
/// let a = Measured::new(2.0_f64, 0.01).unwrap();
/// let b = Measured::new(3.0_f64, 0.01).unwrap();
/// let x = Measured::new(0.4_f64, 0.01).unwrap();
/// let r = beta_inc_c_u(a, b, x).unwrap();
/// assert_eq!(r.value.to_bits(), beta_inc_c(2.0_f64, 3.0, 0.4).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`beta_inc_c`]: the plain call.
/// - [`beta_inc_c_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`beta_inc_c`]; method: `docs/methods/incomplete_beta.md#beta_inc_c`.
pub fn beta_inc_c_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u(
        [a, b, x],
        |v| beta_inc_c(v[0], v[1], v[2]),
        &BETA_INC_C_RULE,
    )
}

/// [`beta_inc_c`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`beta_inc_c_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::incomplete_beta::beta_inc_c_propagate;
/// let p = beta_inc_c_propagate([1.0_f64, 1.0, 0.25], [0.0; 3], None).unwrap();
/// assert!((p.gradient[2] + 1.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`beta_inc_c_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`beta_inc_c`]; method: `docs/methods/incomplete_beta.md#beta_inc_c`.
pub fn beta_inc_c_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| beta_inc_c(v[0], v[1], v[2]),
        &BETA_INC_C_RULE,
    )
}

/// [`student_t_cdf`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number each for `df` and `t`. The value has the bits of the plain result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::incomplete_beta::{student_t_cdf, student_t_cdf_u};
/// let df = Measured::new(5.0_f64, 0.1).unwrap();
/// let t = Measured::new(1.0_f64, 0.05).unwrap();
/// let r = student_t_cdf_u(df, t).unwrap();
/// assert_eq!(r.value.to_bits(), student_t_cdf(5.0_f64, 1.0).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`student_t_cdf`]: the plain call.
/// - [`student_t_cdf_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`student_t_cdf`]; method: `docs/methods/incomplete_beta.md#student_t_cdf`.
pub fn student_t_cdf_u<T: Float>(
    df: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([df, t], |v| student_t_cdf(v[0], v[1]), &STUDENT_T_RULE)
}

/// [`student_t_cdf`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`student_t_cdf_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::incomplete_beta::student_t_cdf_propagate;
/// let p = student_t_cdf_propagate([5.0_f64, 0.0], [0.0; 2], None).unwrap();
/// assert_eq!(p.output.value, 0.5);
/// ```
///
/// # See also
///
/// - [`student_t_cdf_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`student_t_cdf`]; method: `docs/methods/incomplete_beta.md#student_t_cdf`.
pub fn student_t_cdf_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| student_t_cdf(v[0], v[1]),
        &STUDENT_T_RULE,
    )
}

/// [`f_cdf`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number each for `d1`, `d2` and `x`. The value has the bits of the plain
/// result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::incomplete_beta::{f_cdf, f_cdf_u};
/// let d1 = Measured::new(4.0_f64, 0.1).unwrap();
/// let d2 = Measured::new(6.0_f64, 0.1).unwrap();
/// let x = Measured::new(2.0_f64, 0.05).unwrap();
/// let r = f_cdf_u(d1, d2, x).unwrap();
/// assert_eq!(r.value.to_bits(), f_cdf(4.0_f64, 6.0, 2.0).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`f_cdf`]: the plain call.
/// - [`f_cdf_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`f_cdf`]; method: `docs/methods/incomplete_beta.md#f_cdf`.
pub fn f_cdf_u<T: Float>(
    d1: Measured<T>,
    d2: Measured<T>,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([d1, d2, x], |v| f_cdf(v[0], v[1], v[2]), &F_CDF_RULE)
}

/// [`f_cdf`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`f_cdf_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::incomplete_beta::f_cdf_propagate;
/// let p = f_cdf_propagate([4.0_f64, 6.0, 2.0], [0.0; 3], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - [`f_cdf_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`f_cdf`]; method: `docs/methods/incomplete_beta.md#f_cdf`.
pub fn f_cdf_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| f_cdf(v[0], v[1], v[2]),
        &F_CDF_RULE,
    )
}

/// [`f_sf`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number each for `d1`, `d2` and `x`. The value has the bits of the plain
/// result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::incomplete_beta::{f_sf, f_sf_u};
/// let d1 = Measured::new(4.0_f64, 0.1).unwrap();
/// let d2 = Measured::new(6.0_f64, 0.1).unwrap();
/// let x = Measured::new(2.0_f64, 0.05).unwrap();
/// let r = f_sf_u(d1, d2, x).unwrap();
/// assert_eq!(r.value.to_bits(), f_sf(4.0_f64, 6.0, 2.0).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`f_sf`]: the plain call.
/// - [`f_sf_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`f_sf`]; method: `docs/methods/incomplete_beta.md#f_sf`.
pub fn f_sf_u<T: Float>(
    d1: Measured<T>,
    d2: Measured<T>,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([d1, d2, x], |v| f_sf(v[0], v[1], v[2]), &F_SF_RULE)
}

/// [`f_sf`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`f_sf_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::incomplete_beta::f_sf_propagate;
/// let p = f_sf_propagate([4.0_f64, 6.0, 2.0], [0.0; 3], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - [`f_sf_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`f_sf`]; method: `docs/methods/incomplete_beta.md#f_sf`.
pub fn f_sf_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| f_sf(v[0], v[1], v[2]),
        &F_SF_RULE,
    )
}

/// [`binomial_cdf`] for a measured probability `p`; `k` and `n` are whole numbers and stay exact.
///
/// # Usage
///
/// `k` and `n` are plain. One [`Measured`] number for `p`. The value has the bits of the plain
/// result. A `k` below 0 or at least `n` gives `std_dev` 0.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::incomplete_beta::{binomial_cdf, binomial_cdf_u};
/// let p = Measured::new(0.3_f64, 0.01).unwrap();
/// let r = binomial_cdf_u(3.0_f64, 10.0, p).unwrap();
/// assert_eq!(r.value.to_bits(), binomial_cdf(3.0_f64, 10.0, 0.3).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`binomial_cdf`]: the plain call.
/// - [`binomial_cdf_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`binomial_cdf`]; method: `docs/methods/incomplete_beta.md#binomial_cdf`.
pub fn binomial_cdf_u<T: Float>(
    k: T,
    n: T,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u(
        [Measured::exact(k), Measured::exact(n), p],
        |v| binomial_cdf(v[0], v[1], v[2]),
        &BINOMIAL_CDF_RULE,
    )
}

/// [`binomial_cdf`] with one-element arrays for `p`, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// `k` and `n` are plain. The gradient holds the full derivative in `p`, also when `p` is exact.
///
/// # Errors
///
/// As [`binomial_cdf_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::incomplete_beta::binomial_cdf_propagate;
/// let r = binomial_cdf_propagate(3.0_f64, 10.0, [0.3], [0.0], None).unwrap();
/// assert_eq!(r.output.std_dev, 0.0);
/// assert!(r.gradient[0] < 0.0);
/// ```
///
/// # See also
///
/// - [`binomial_cdf_u`]: the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`binomial_cdf`]; method: `docs/methods/incomplete_beta.md#binomial_cdf`.
pub fn binomial_cdf_propagate<T: Float>(
    k: T,
    n: T,
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [p] = value;
    let [s] = std_dev;
    let mut c = [[T::ZERO; 3]; 3];
    for (i, row) in c.iter_mut().enumerate() {
        if let Some(e) = row.get_mut(i) {
            *e = T::ONE;
        }
    }
    if let Some([[r]]) = correlation {
        if let Some(e) = c.get_mut(2).and_then(|row| row.get_mut(2)) {
            *e = r;
        }
    }
    let r = nary(
        [k, n, p],
        [T::ZERO, T::ZERO, s],
        Some(c),
        |v| binomial_cdf(v[0], v[1], v[2]),
        &BINOMIAL_CDF_RULE,
    )?;
    let [_, _, g] = r.gradient;
    Ok(Propagated {
        output: r.output,
        gradient: [g],
    })
}

#[rustfmt::skip]
#[path = "generated/incomplete_beta.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutation_tests {
    use super::f_coordinate;
    use crate::float::Float;

    // Given exact dyadic ratios, when coordinates are formed, then ordinary paths stay exact.
    #[test]
    fn ordinary_coordinates_and_swap_boundary() {
        for (d1, d2, x, z, swap) in [
            (2.0_f64, 2.0, 0.5, 1.0_f64 / 3.0, false),
            (2.0, 2.0, -0.0, -0.0, false),
            (2.0, 2.0, 0.0, 0.0, false),
            (2.0, 2.0, 1.0, 0.5, false),
            (2.0, 2.0, 2.0, 1.0 / 3.0, true),
            (f64::MAX, f64::MAX, 0.5, 1.0_f64 / 3.0, false),
            (f64::MAX, f64::MAX, 2.0, 1.0 / 3.0, true),
        ] {
            let (a, b, coordinate, reflected) = f_coordinate(d1, d2, x).unwrap();
            assert_eq!(a, d1 / 2.0);
            assert_eq!(b, d2 / 2.0);
            assert_eq!(coordinate.to_bits(), z.to_bits());
            assert_eq!(reflected, swap);
        }
    }

    // Given underflow in an intermediate product, when forming the ratio, then logs recover it.
    #[test]
    fn recover_intermediate_underflow() {
        let tiny = f64::from_bits(1);
        let (_, _, z, swap) = f_coordinate(tiny, tiny, 0.25).unwrap();
        assert!(Float::abs(z - 0.2) < 1e-13);
        assert!(!swap);
        let (_, _, z, swap) = f_coordinate(tiny, tiny, 4.0).unwrap();
        assert!(Float::abs(z - 0.2) < 1e-13);
        assert!(swap);
    }
}
