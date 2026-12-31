//! The polylogarithm `Li_s(x)` of real order, and the Fermi-Dirac and Bose-Einstein integrals.
//!
//! The specification is in `spec/polylog.yaml` and the tests are in `tests/polylog.rs`.
//!
//! ```text
//! pub fn polylog<T: Float>(s: T, x: T) -> Result<T, Error>
//! pub fn fermi_dirac<T: Float>(s: T, x: T) -> Result<T, Error>
//! pub fn fermi_dirac_minus_half<T: Float>(x: T) -> Result<T, Error>
//! pub fn fermi_dirac_half<T: Float>(x: T) -> Result<T, Error>
//! pub fn fermi_dirac_three_halves<T: Float>(x: T) -> Result<T, Error>
//! pub fn bose_einstein<T: Float>(s: T, x: T) -> Result<T, Error>
//! ```
//!
//! # Definitions
//!
//! The definitions are those of DLMF section 25.12 (read: via the task text, which quotes
//! 25.12.10, 25.12.14, 25.12.15 and 25.12.16):
//!
//! - `Li_s(z) = sum_{n>=1} z^n / n^s` (25.12.10);
//! - `F_s(x) = 1/Gamma(s+1) * integral_0^inf t^s / (e^(t-x) + 1) dt`, `s > -1` (25.12.14);
//! - `G_s(x) = 1/Gamma(s+1) * integral_0^inf t^s / (e^(t-x) - 1) dt` (25.12.15);
//! - `F_s(x) = -Li_{s+1}(-e^x)` and `G_s(x) = Li_{s+1}(e^x)` (25.12.16).
//!
//! The factor `1/Gamma(s+1)` is part of `F_s` and `G_s` here. Some physics texts leave it out:
//! multiply by `Gamma(s+1)` to get their integral.
//!
//! # Method
//!
//! Every formula below is derived here from the definitions (read: none); the tests compare the
//! results with mpmath reference values.
//!
//! - `|x| <= 1/2`: the series 25.12.10.
//! - `s = 1`, `s = 0` and negative whole `s`: `-ln(1-x)`, `x/(1-x)`, and `x A_n(x) / (1-x)^(n+1)`
//!   with the Eulerian polynomial `A_n` (term-by-term use of `x d/dx Li_s = Li_{s-1}`);
//!   `Li_{-n}(x) = (-1)^(n+1) Li_{-n}(1/x)`. `s = 2` calls `dilog`.
//! - `1/2 < x < 1`, with `x = e^mu`: the Mellin-transform expansion (residues of
//!   `Gamma(w) zeta(s+w) (-mu)^(-w)`) `Li_s = Gamma(1-s) (-mu)^(s-1) + sum_k zeta(s-k) mu^k / k!`,
//!   and for whole `s = m >= 3` the log form `mu^(m-1)/(m-1)! (H_(m-1) - ln(-mu))` replaces the
//!   `k = m-1` term. A non-integer `s` within 0.01 of a whole number loses digits there: it is
//!   not supported.
//! - `-1 <= x < -1/2`, `s <= 0`, not whole: `Li_s(-y) = 2^(1-s) Li_s(y^2) - Li_s(y)`.
//! - `x < -1/2`, `s > 0`: `Li_s(x) = -F_{s-1}(ln(-x))`.
//! - `F_s(x)`, `x <= -ln 2`: the series with `z = -e^x`. Larger `x`: fixed tanh-sinh quadrature of
//!   25.12.14 (nodes from `exp` at run time, no stored constant), split at the knee `t = x`. The
//!   endpoint `t = 0` is handled by subtracting `g(0) t^s`, which is integrated by hand.
//! - `G_s(x)`, `x <= -ln 2`: the series; else the expansion in `mu = x`.
//!
//! # Not supported
//!
//! `polylog` for non-integer `s < 0` with `x < -1`; non-integer `s` within 0.01 of a whole number
//! for `1/2 < x < 1` (and for `G_s` with `-ln 2 < x < 0`); whole `s < -15`.

use crate::error::{Error, check_finite, value};
use crate::float::Float;
use crate::gamma::gamma;
use crate::polygamma::{dilog, dirichlet_eta, zeta};
use crate::uncertain::{Measured, NRule, Propagated, Uncertain, UncertainError, nary, nary_u};

const NOT_SUPPORTED: Error = Error::NoValue {
    reason: "not supported: no method reaches the stated tolerance for these arguments",
};
const NO_CONVERGENCE: Error = Error::NoConvergence {
    reason: "series or quadrature did not meet its stop rule",
};

fn lit<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

fn ln2<T: Float>() -> T {
    lit(core::f64::consts::LN_2)
}

/// A sum whose largest term is more than this many times its value has lost too many digits.
const CANCELLATION_LIMIT: f64 = 512.0;
/// The same for sums of terms that carry their own rounding error (values of `zeta`, `Gamma`).
const CANCELLATION_LIMIT_INEXACT: f64 = 16.0;

/// `Err` when the terms of a sum cancel so much that the result misses the stated tolerance.
fn check_cancellation<T: Float>(largest: T, sum: T, limit: f64) -> Result<T, Error> {
    if largest > lit::<T>(limit) * sum.abs() {
        Err(NOT_SUPPORTED)
    } else {
        Ok(sum)
    }
}

/// `sum_{n>=1} z^n / n^sigma` for `|z| <= 1/2`.
fn series<T: Float>(sigma: T, z: T) -> Result<T, Error> {
    let mut sum = z;
    let mut power = z;
    let mut largest = z.abs();
    for n in 2_u32..=1000 {
        power = power * z;
        let term = power / lit::<T>(f64::from(n)).powf(sigma);
        largest = largest.max(term.abs());
        let next = sum + term;
        if next == sum {
            return check_cancellation(largest, sum, CANCELLATION_LIMIT);
        }
        sum = next;
    }
    Err(NO_CONVERGENCE)
}

/// The whole number `s` when it is one in the supported window.
fn small_integer<T: Float>(s: T) -> Option<i32> {
    (-15_i32..=64).find(|&i| s == lit::<T>(f64::from(i)))
}

/// The Eulerian numbers of row `n` (`n <= 15`): `row[m]` counts the permutations with `m` descents.
fn eulerian_row(n: i32) -> [f64; 16] {
    let mut row = [0.0_f64; 16];
    if let Some(first) = row.first_mut() {
        *first = 1.0;
    }
    for r in 2..=n {
        let rf = f64::from(r);
        let mut older = 0.0_f64;
        let mut mf = 0.0_f64;
        for slot in &mut row {
            let current = *slot;
            *slot = (mf + 1.0) * current + (rf - mf) * older;
            older = current;
            mf += 1.0;
        }
    }
    row
}

/// `Li_{-n}(x)` for `1 <= n <= 15`.
fn polylog_negative_integer<T: Float>(n: i32, x: T) -> T {
    if x.abs() > T::ONE {
        // Li_{-n}(x) = (-1)^(n+1) Li_{-n}(1/x).
        let sign = if n % 2 == 0 { -T::ONE } else { T::ONE };
        return sign * polylog_negative_integer(n, T::ONE / x);
    }
    let row = eulerian_row(n);
    let poly = row
        .iter()
        .rev()
        .fold(T::ZERO, |acc, &c| acc * x + lit::<T>(c));
    let mut denominator = T::ONE;
    for _ in 0..=n {
        denominator = denominator * (T::ONE - x);
    }
    x * poly / denominator
}

/// Tanh-sinh quadrature of `f` over `[a, b]` with halving of the step until two levels agree to
/// `64 eps` of `max(|value|, scale)`. A `scale` above 0 admits the rounding noise of a subtracted
/// integrand.
fn tanh_sinh<T: Float, F: Fn(T) -> T>(a: T, b: T, scale: T, f: F) -> Result<T, Error> {
    let len = b - a;
    let half = len * T::HALF;
    let quarter_pi = T::PI * T::HALF;
    let tau_max: T = if T::MANTISSA_DIGITS > 24 {
        lit(6.0)
    } else {
        lit(4.0)
    };
    let mut total = half * quarter_pi * f(a + half);
    let mut h = T::ONE;
    let mut previous = T::NAN;
    for level in 0_u32..=9 {
        let (mut j, step) = if level == 0 {
            (T::ONE, T::ONE)
        } else {
            (T::ONE, T::TWO)
        };
        loop {
            let tau = h * j;
            if tau > tau_max {
                break;
            }
            let (e_pos, e_neg) = (tau.exp(), (-tau).exp());
            let u = T::PI * (e_pos - e_neg) * T::HALF;
            let ei = (-u).exp();
            let denominator = T::ONE + ei;
            let dist = len * ei / denominator;
            if dist <= T::ZERO {
                break;
            }
            let weight = half * quarter_pi * (e_pos + e_neg) * T::HALF * lit::<T>(4.0) * ei
                / (denominator * denominator);
            let pair = f(a + dist) + f(b - dist);
            if !pair.is_finite() {
                break;
            }
            total = total + weight * pair;
            j = j + step;
        }
        let current = total * h;
        if level >= 3
            && (current - previous).abs() <= lit::<T>(64.0) * T::EPSILON * current.abs().max(scale)
        {
            return Ok(current);
        }
        previous = current;
        h = h * T::HALF;
    }
    Err(NO_CONVERGENCE)
}

/// `F_s(x)` by the integral 25.12.14 for `x > -ln 2`.
fn fermi_dirac_integral<T: Float>(s: T, x: T) -> Result<T, Error> {
    let one_plus_s = s + T::ONE;
    let g = |t: T| T::ONE / ((t - x).exp() + T::ONE);
    let g0 = g(T::ZERO);
    // [0, 1]: t^s (g(t) - g(0)) is integrated; g(0) t^s over [0, 1] is g(0)/(s+1).
    let analytic = g0 / one_plus_s;
    let mut acc = analytic + tanh_sinh(T::ZERO, T::ONE, analytic, |t| t.powf(s) * (g(t) - g0))?;
    // The pieces from t = 1 on use the offset v = t - x, so that e^v has no rounding error from `t`.
    let weighted = |v: T| (x + v).powf(s) / (v.exp() + T::ONE);
    let knee_lo = x - lit::<T>(12.0);
    // Geometric pieces keep the branch point t = 0 at a fixed relative distance.
    let mut p = T::ONE;
    while p < knee_lo {
        let q = (p * lit::<T>(4.0)).min(knee_lo);
        // Far left of the knee `t` is exact and `e^(t-x)` is tiny: integrate in `t`.
        acc = acc + tanh_sinh(p, q, T::ZERO, |t| t.powf(s) * g(t))?;
        p = q;
    }
    // Short pieces on both sides of the knee t = x: the poles of g are at x + i pi (2k + 1).
    while p < x {
        let q = (p + lit::<T>(4.0)).min(x);
        if q.partial_cmp(&p) != Some(core::cmp::Ordering::Greater) {
            // `p + 4` rounds to `p` in `T` (the spacing of `T` at `x` is above 4): the rest
            // `[p, x]` is shorter than one spacing. Its midpoint rule term is exact to the
            // rounding of `T`, and the loop could not advance.
            acc = acc + (x - p) * weighted(lit::<T>(0.5) * (p - x));
            p = x;
            break;
        }
        acc = acc + tanh_sinh(p - x, q - x, T::ZERO, weighted)?;
        p = q;
    }
    let upper = p + lit::<T>(45.0) + lit::<T>(4.0) * s.max(T::ZERO);
    let mut length = lit::<T>(4.0);
    while p < upper {
        let q = (p + length).min(upper);
        acc = acc + tanh_sinh(p - x, q - x, T::ZERO, weighted)?;
        p = q;
        length = length * T::TWO;
    }
    value(acc / gamma(one_plus_s)?)
}

/// `Li_sigma(e^mu)` for `-ln 2 <= mu <= 0`.
fn polylog_log_form<T: Float>(sigma: T, mu: T) -> Result<T, Error> {
    if mu == T::ZERO {
        return zeta(sigma);
    }
    let whole = small_integer(sigma);
    if whole == Some(1) {
        return value(-(-mu.exp_m1()).ln());
    }
    if let Some(m) = whole.filter(|&m| m <= 0) {
        let z = mu.exp();
        return if m == 0 {
            value(z / -mu.exp_m1())
        } else {
            value(polylog_negative_integer(-m, z))
        };
    }
    if whole.is_none() && (sigma - sigma.round()).abs() < lit::<T>(0.01) {
        return Err(NOT_SUPPORTED);
    }
    let mut sum = T::ZERO;
    let mut power = T::ONE;
    let mut small = 0_u32;
    let mut largest = T::ZERO;
    for k in 0_i32..80 {
        let kf = f64::from(k);
        let term = match whole {
            Some(m) if m - 1 == k => {
                let mut harmonic = 0.0_f64;
                for i in 1..m {
                    harmonic += 1.0 / f64::from(i);
                }
                power * (lit::<T>(harmonic) - (-mu).ln())
            }
            _ => power * zeta(sigma - lit::<T>(kf))?,
        };
        sum = sum + term;
        largest = largest.max(term.abs());
        if term.abs() <= T::EPSILON * T::HALF * sum.abs() {
            small += 1;
            if small >= 2 {
                break;
            }
        } else {
            small = 0;
        }
        power = power * mu / lit::<T>(kf + 1.0);
    }
    if whole.is_none() {
        let singular = gamma(T::ONE - sigma)? * (-mu).powf(sigma - T::ONE);
        largest = largest.max(singular.abs());
        sum = sum + singular;
    }
    value(check_cancellation(
        largest,
        sum,
        CANCELLATION_LIMIT_INEXACT,
    )?)
}

/// `Li_s(x)` for `x` in `[-1, -1/2)` by the series in `mu = ln(-x)`:
/// `Li_s(-e^mu) = -sum_k mu^k / k! * eta(s - k)` (term-by-term from 25.12.10).
fn polylog_negative_log_form<T: Float>(s: T, x: T) -> Result<T, Error> {
    let mu = (-x).ln();
    let mut sum = T::ZERO;
    let mut power = T::ONE;
    let mut largest = T::ZERO;
    let mut small = 0_u32;
    for k in 0_i32..80 {
        let kf = f64::from(k);
        let term = power * dirichlet_eta(s - lit::<T>(kf))?;
        sum = sum + term;
        largest = largest.max(term.abs());
        if term.abs() <= T::EPSILON * T::HALF * sum.abs() {
            small += 1;
            if small >= 2 {
                break;
            }
        } else {
            small = 0;
        }
        power = power * mu / lit::<T>(kf + 1.0);
    }
    value(check_cancellation(
        largest,
        -sum,
        CANCELLATION_LIMIT_INEXACT,
    )?)
}

/// `Li_s(x)` for `x` in `(-1, 0)`, whole `s <= 0` excluded, `s <= 0`: duplication formula.
fn polylog_by_duplication<T: Float>(s: T, x: T) -> Result<T, Error> {
    let y = -x;
    let at = |u: T| -> Result<T, Error> {
        if u <= T::HALF {
            series(s, u)
        } else {
            polylog_log_form(s, u.ln())
        }
    };
    let squared = y * y;
    let twice = if squared <= T::HALF {
        series(s, squared)?
    } else {
        polylog_log_form(s, T::TWO * y.ln())?
    };
    let scaled = T::TWO.powf(T::ONE - s) * twice;
    let single = at(y)?;
    value(check_cancellation(
        scaled.abs().max(single.abs()),
        scaled - single,
        CANCELLATION_LIMIT_INEXACT,
    )?)
}

/// The polylogarithm `Li_s(x) = sum_{n>=1} x^n / n^s` for real order `s` and real `x <= 1`.
///
/// # Usage
///
/// `s` is a real number without unit. `x` is a real number without unit. At `x = 1` the value is
/// `zeta(s)` and needs `s > 1`. For `x > 1` the value is complex: this is an error.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite `s` or `x`, for `x > 1`, and for `x = 1` with
/// `s <= 1`. [`Error::NoValue`] with the text "not supported" where no method reaches the stated
/// tolerance (see the module notes), or for an overflow.
///
/// # Accuracy
///
/// Relative error `1e-13` for `-10 <= s <= 30` and `-1e300 <= x <= 1` where it is supported;
/// the measured worst case is in `docs/expansion/polylog-and-fermi-dirac-rs.md`.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::polylog::polylog(3.0_f64, 0.5).unwrap();
/// assert!((y - 0.5372131936080402).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`fermi_dirac`], [`bose_einstein`] and `dilog` (order 2).
///
/// # References
///
/// Method: `docs/methods/polylog.md#polylog`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 25.12.10; read through another work; role: formula)
pub fn polylog<T: Float>(s: T, x: T) -> Result<T, Error> {
    check_finite("s", s)?;
    check_finite("x", x)?;
    if x > T::ONE {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be at most 1 (the value is complex above 1)",
        });
    }
    if x == T::ONE {
        if s > T::ONE {
            return zeta(s);
        }
        return Err(Error::InvalidInput {
            name: "s",
            reason: "must be above 1 when x is 1",
        });
    }
    if x == T::ZERO {
        return Ok(T::ZERO);
    }
    if x == -T::ONE {
        return Ok(-dirichlet_eta(s)?);
    }
    match small_integer(s) {
        Some(1) => return value(-(-x).ln_1p()),
        Some(0) => return value(x / (T::ONE - x)),
        Some(m) if m < 0 => return value(polylog_negative_integer(-m, x)),
        Some(2) if x > T::HALF => return dilog(x),
        _ => {}
    }
    if x.abs() <= T::HALF {
        return series(s, x);
    }
    if x > T::ZERO {
        return polylog_log_form(s, x.ln());
    }
    if s > T::ZERO {
        return Ok(-fermi_dirac(s - T::ONE, (-x).ln())?);
    }
    if x >= -T::ONE && s.round() != s {
        return polylog_negative_log_form(s, x).or_else(|_| polylog_by_duplication(s, x));
    }
    Err(NOT_SUPPORTED)
}

/// The Fermi-Dirac integral `F_s(x) = 1/Gamma(s+1) integral_0^inf t^s / (e^(t-x) + 1) dt`.
///
/// # Usage
///
/// `s > -1` is a real number without unit; `x` is a real number without unit (the reduced
/// chemical potential). The factor `1/Gamma(s+1)` is part of the value. Some physics texts leave
/// it out: multiply by `Gamma(s+1)` to get their integral. `F_s(x) = -Li_{s+1}(-e^x)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite argument or `s <= -1`. [`Error::NoValue`] for an
/// overflow, [`Error::NoConvergence`] when the quadrature does not settle.
///
/// # Accuracy
///
/// Relative error `1e-13` for `-1 < s <= 30` and `-700 <= x <= 1e5`.
///
/// For large `x` the integral is cut into pieces that are short compared with `x`. When `x` is so
/// large that a piece of length 4 rounds to zero in `T` (`f32` near `9e7`), the last piece is one
/// midpoint term, so the call returns at once instead of looping; see the `CHANGELOG.md` entry.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::polylog::fermi_dirac(0.5_f64, 0.0).unwrap();
/// assert!((y - 0.765147024625408).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`polylog`], [`fermi_dirac_half`].
///
/// # References
///
/// Method: `docs/methods/polylog.md#fermi_dirac`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 25.12.14, 25.12.16; read through another work; role: formula)
pub fn fermi_dirac<T: Float>(s: T, x: T) -> Result<T, Error> {
    check_finite("s", s)?;
    check_finite("x", x)?;
    if s <= -T::ONE {
        return Err(Error::InvalidInput {
            name: "s",
            reason: "must be above -1",
        });
    }
    if x <= -ln2::<T>() {
        return value(-series(s + T::ONE, -x.exp())?);
    }
    fermi_dirac_integral(s, x)
}

/// `F_{-1/2}(x)`: [`fermi_dirac`] of order `-1/2`.
///
/// # Usage
///
/// `x` is a real number without unit. The value includes the factor `1/Gamma(1/2)`.
///
/// # Errors
///
/// As [`fermi_dirac`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::polylog::fermi_dirac_minus_half(-50.0_f64).unwrap();
/// assert!((y / (-50.0_f64).exp() - 1.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`fermi_dirac`].
///
/// # References
///
/// Same method and sources as [`fermi_dirac`]; method: `docs/methods/polylog.md#fermi_dirac`.
pub fn fermi_dirac_minus_half<T: Float>(x: T) -> Result<T, Error> {
    fermi_dirac(-T::HALF, x)
}

/// `F_{1/2}(x)`: [`fermi_dirac`] of order `1/2`.
///
/// # Usage
///
/// `x` is a real number without unit. The value includes the factor `1/Gamma(3/2)`.
///
/// # Errors
///
/// As [`fermi_dirac`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::polylog::fermi_dirac_half(5.0_f64).unwrap();
/// assert!((y - 8.844208895242954).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`fermi_dirac`].
///
/// # References
///
/// Same method and sources as [`fermi_dirac`]; method: `docs/methods/polylog.md#fermi_dirac`.
pub fn fermi_dirac_half<T: Float>(x: T) -> Result<T, Error> {
    fermi_dirac(T::HALF, x)
}

/// `F_{3/2}(x)`: [`fermi_dirac`] of order `3/2`.
///
/// # Usage
///
/// `x` is a real number without unit. The value includes the factor `1/Gamma(5/2)`.
///
/// # Errors
///
/// As [`fermi_dirac`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::polylog::fermi_dirac_three_halves(0.0_f64).unwrap();
/// assert!(y > 0.0);
/// ```
///
/// # See also
///
/// [`fermi_dirac`].
///
/// # References
///
/// Same method and sources as [`fermi_dirac`]; method: `docs/methods/polylog.md#fermi_dirac`.
pub fn fermi_dirac_three_halves<T: Float>(x: T) -> Result<T, Error> {
    fermi_dirac(T::HALF + T::ONE, x)
}

/// The Bose-Einstein integral `G_s(x) = 1/Gamma(s+1) integral_0^inf t^s / (e^(t-x) - 1) dt`.
///
/// # Usage
///
/// `s > -1` and `x < 0`, or `x = 0` with `s > 0`; both are real numbers without unit. The factor
/// `1/Gamma(s+1)` is part of the value. `G_s(x) = Li_{s+1}(e^x)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite argument, `s <= -1`, `x > 0`, or `x = 0` with
/// `s <= 0`. [`Error::NoValue`] where "not supported" (non-integer `s + 1` within 0.01 of a whole
/// number for `-ln 2 < x < 0`).
///
/// # Examples
///
/// ```
/// let y = ricemath_special::polylog::bose_einstein(0.5_f64, -1.0).unwrap();
/// assert!((y - 0.428440734599838).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`polylog`], [`fermi_dirac`].
///
/// # References
///
/// Method: `docs/methods/polylog.md#bose_einstein`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 25.12.15, 25.12.16; read through another work; role: formula)
pub fn bose_einstein<T: Float>(s: T, x: T) -> Result<T, Error> {
    check_finite("s", s)?;
    check_finite("x", x)?;
    if s <= -T::ONE {
        return Err(Error::InvalidInput {
            name: "s",
            reason: "must be above -1",
        });
    }
    if x > T::ZERO {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be at most 0",
        });
    }
    if x == T::ZERO {
        if s > T::ZERO {
            return zeta(s + T::ONE);
        }
        return Err(Error::InvalidInput {
            name: "s",
            reason: "must be above 0 when x is 0",
        });
    }
    if x <= -ln2::<T>() {
        return series(s + T::ONE, x.exp());
    }
    polylog_log_form(s + T::ONE, x)
}

fn grad_or_nan(v: Result<f64, Error>) -> f64 {
    v.unwrap_or(f64::NAN)
}

fn polylog_grad(v: &[f64; 2], _y: f64) -> [f64; 2] {
    let slope = if v[1] == 0.0 {
        1.0
    } else {
        grad_or_nan(polylog::<f64>(v[0] - 1.0, v[1])) / v[1]
    };
    [f64::NAN, slope]
}

fn fermi_grad(v: &[f64; 2], _y: f64) -> [f64; 2] {
    [f64::NAN, grad_or_nan(fermi_dirac::<f64>(v[0] - 1.0, v[1]))]
}

fn bose_grad(v: &[f64; 2], _y: f64) -> [f64; 2] {
    [
        f64::NAN,
        grad_or_nan(bose_einstein::<f64>(v[0] - 1.0, v[1])),
    ]
}

const POLYLOG_RULE: NRule<2> = NRule {
    names: ["s", "x"],
    lo: [f64::NEG_INFINITY, f64::NEG_INFINITY],
    hi: [f64::INFINITY, 1.0],
    plain64: |v| polylog::<f64>(v[0], v[1]),
    grad: polylog_grad,
};

const FERMI_RULE: NRule<2> = NRule {
    names: ["s", "x"],
    lo: [-1.0, f64::NEG_INFINITY],
    hi: [f64::INFINITY, f64::INFINITY],
    plain64: |v| fermi_dirac::<f64>(v[0], v[1]),
    grad: fermi_grad,
};

const BOSE_RULE: NRule<2> = NRule {
    names: ["s", "x"],
    lo: [-1.0, f64::NEG_INFINITY],
    hi: [f64::INFINITY, 0.0],
    plain64: |v| bose_einstein::<f64>(v[0], v[1]),
    grad: bose_grad,
};

/// [`polylog`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for `s` and one for `x`. The value has the bits of the plain result.
/// The slope in `x` is `Li_{s-1}(x)/x` (1 at `x = 0`). There is no slope in `s`: give `s` a
/// standard deviation of 0, or the result is `Unavailable`.
///
/// # Errors
///
/// The plain error of [`polylog`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::polylog::{polylog, polylog_u};
/// use ricemath_special::uncertain::Measured;
/// let s = Measured::new(3.0_f64, 0.0).unwrap();
/// let x = Measured::new(0.5_f64, 0.01).unwrap();
/// let r = polylog_u(s, x).unwrap();
/// assert_eq!(r.value.to_bits(), polylog(3.0_f64, 0.5).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`polylog`], [`polylog_propagate`].
///
/// # References
///
/// Same method and sources as [`polylog`]; method: `docs/methods/polylog.md#polylog`.
pub fn polylog_u<T: Float>(s: Measured<T>, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u([s, x], |v| polylog(v[0], v[1]), &POLYLOG_RULE)
}

/// [`polylog`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// Order of inputs: `s`, `x`. The gradient in `s` is NaN.
///
/// # Errors
///
/// As [`polylog_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::polylog::polylog_propagate;
/// let p = polylog_propagate([3.0_f64, 0.5], [0.0, 0.01], None).unwrap();
/// assert!(p.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// [`polylog_u`].
///
/// # References
///
/// Same method and sources as [`polylog`]; method: `docs/methods/polylog.md#polylog`.
pub fn polylog_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| polylog(v[0], v[1]),
        &POLYLOG_RULE,
    )
}

/// [`fermi_dirac`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for `s` and one for `x`. The slope in `x` is `F_{s-1}(x)` and needs
/// `s > 0` (else `Unavailable`). There is no slope in `s`: give `s` a standard deviation of 0.
/// The orders `fermi_dirac_minus_half`, `fermi_dirac_half` and `fermi_dirac_three_halves` have
/// no `_u` form of their own: call this function with the fixed order.
///
/// # Errors
///
/// The plain error of [`fermi_dirac`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::polylog::fermi_dirac_u;
/// use ricemath_special::uncertain::Measured;
/// let s = Measured::new(0.5_f64, 0.0).unwrap();
/// let x = Measured::new(1.0_f64, 0.1).unwrap();
/// assert!(fermi_dirac_u(s, x).unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`fermi_dirac`], [`fermi_dirac_propagate`].
///
/// # References
///
/// Same method and sources as [`fermi_dirac`]; method: `docs/methods/polylog.md#fermi_dirac`.
pub fn fermi_dirac_u<T: Float>(
    s: Measured<T>,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([s, x], |v| fermi_dirac(v[0], v[1]), &FERMI_RULE)
}

/// [`fermi_dirac`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// Order of inputs: `s`, `x`. The gradient in `s` is NaN.
///
/// # Errors
///
/// As [`fermi_dirac_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::polylog::fermi_dirac_propagate;
/// let p = fermi_dirac_propagate([0.5_f64, 1.0], [0.0, 0.1], None).unwrap();
/// assert!(p.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// [`fermi_dirac_u`].
///
/// # References
///
/// Same method and sources as [`fermi_dirac`]; method: `docs/methods/polylog.md#fermi_dirac`.
pub fn fermi_dirac_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| fermi_dirac(v[0], v[1]),
        &FERMI_RULE,
    )
}

/// [`bose_einstein`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for `s` and one for `x`. The slope in `x` is `G_{s-1}(x)` and needs
/// `s > 0` (else `Unavailable`). There is no slope in `s`: give `s` a standard deviation of 0.
///
/// # Errors
///
/// The plain error of [`bose_einstein`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::polylog::bose_einstein_u;
/// use ricemath_special::uncertain::Measured;
/// let s = Measured::new(1.5_f64, 0.0).unwrap();
/// let x = Measured::new(-1.0_f64, 0.1).unwrap();
/// assert!(bose_einstein_u(s, x).unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`bose_einstein`], [`bose_einstein_propagate`].
///
/// # References
///
/// Same method and sources as [`bose_einstein`]; method: `docs/methods/polylog.md#bose_einstein`.
pub fn bose_einstein_u<T: Float>(
    s: Measured<T>,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([s, x], |v| bose_einstein(v[0], v[1]), &BOSE_RULE)
}

/// [`bose_einstein`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// Order of inputs: `s`, `x`. The gradient in `s` is NaN.
///
/// # Errors
///
/// As [`bose_einstein_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::polylog::bose_einstein_propagate;
/// let p = bose_einstein_propagate([1.5_f64, -1.0], [0.0, 0.1], None).unwrap();
/// assert!(p.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// [`bose_einstein_u`].
///
/// # References
///
/// Same method and sources as [`bose_einstein`]; method: `docs/methods/polylog.md#bose_einstein`.
pub fn bose_einstein_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| bose_einstein(v[0], v[1]),
        &BOSE_RULE,
    )
}

#[rustfmt::skip]
#[path = "generated/polylog.rs"]
mod forms;
pub use forms::*;
