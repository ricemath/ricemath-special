//! Modified Bessel functions `I` and `K` of real order (part 1 of the real-order row).
//!
//! Signatures: `bessel_i_nu(nu, x)`, `bessel_k_nu(nu, x)`, `bessel_i_nu_scaled(nu, x)`
//! (`e^(-x) I_nu(x)`), `bessel_k_nu_scaled(nu, x)` (`e^(x) K_nu(x)`) and `bessel_ik_nu(nu, x)`
//! (the pair `(I, K)`). Order `nu` and argument `x` are dimensionless reals.
//!
//! Method (the formulas are in `docs/expansion/bessel-real-order-rs.md`):
//!
//! - `K` of the two base orders `mu` and `mu + 1` (`mu = nu - round(nu)`, `|mu| <= 1/2`): the
//!   trapezoid rule on `e^x K_v(x) = int_0^inf exp(-x (cosh t - 1)) cosh(v t) dt` (derived, not
//!   read; the generator confirms it). The terms are positive: no cancellation.
//! - `K` of order `nu`: the upward three-term recurrence `K_{v+1} = K_{v-1} + (2 v / x) K_v`.
//! - `I` for `x <= 2`: the power series DLMF 10.25.2 (its terms are positive for `nu >= 0`).
//! - `I` for `x > 2`: the continued fraction of the ratio `I_{v+1} / I_v` (from the recurrence)
//!   and the Wronskian `I_v K_{v+1} + I_{v+1} K_v = 1 / x` (derived, not read; confirmed by the
//!   generator).
//! - `I` of negative non-whole order for `x > 2`: DLMF 10.27.2.
//!
//! Part 2 adds `bessel_j_nu(nu, x)`, `bessel_y_nu(nu, x)` and `bessel_jy_nu(nu, x)` (the pair
//! `(J, Y)`). Whole order calls the integer functions of `bessel`. Other order: the power series
//! DLMF 10.2.2 for `J_nu` and `J_-nu`, and `Y_nu` from DLMF 10.2.3. The result is refused with
//! "not supported" when the rounding error bound of the series is above the aim (large `x`, or
//! `nu` near a whole number); the region is in `docs/expansion/bessel-real-order-rs.md`.

use crate::error::Error;
use crate::float::Float;
use crate::gamma::{cos_pi, gamma_core, ln_gamma_1p, ln_gamma_difference, sin_pi};
use crate::uncertain::{Measured, Unavailable, Uncertain, UncertainError};

/// Largest `|nu|` of this part.
pub const MAX_NU: f64 = 200.0;
/// Largest `x` of this part.
pub const MAX_X: f64 = 1.0e5;
/// Largest `x` of the power series of `I`.
const SERIES_X: f64 = 2.0;
const CF_LIMIT: u32 = 400_000;

const NOT_SUPPORTED: Error = Error::NoValue {
    reason: "not supported: negative non-whole order at x = 0",
};
const OVERFLOW: Error = Error::NoValue {
    reason: "the result is not a finite value of the type",
};

fn check(nu: f64, x: f64) -> Result<(), Error> {
    if !(nu.is_finite() && libm::fabs(nu) <= MAX_NU) {
        return Err(Error::InvalidInput {
            name: "nu",
            reason: "must be finite with |nu| <= 200",
        });
    }
    if !(x.is_finite() && (0.0..=MAX_X).contains(&x)) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite with 0 <= x <= 100000",
        });
    }
    Ok(())
}

/// `e^x K_v(x)` for `v >= 0` and `x > 0`, trapezoid rule.
fn k_base(v: f64, x: f64) -> f64 {
    let h = (0.45 / libm::sqrt(x)).min(0.2);
    let f = |t: f64| {
        let s = libm::sinh(0.5 * t);
        libm::exp(-2.0 * x * s * s) * libm::cosh(v * t)
    };
    let mut sum = 0.5 * f(0.0);
    let mut k = 1.0;
    loop {
        let t = k * h;
        let s = libm::sinh(0.5 * t);
        let e = 2.0 * x * s * s;
        let term = libm::exp(-e) * libm::cosh(v * t);
        sum += term;
        if (e > v * t + 3.0 && term < 1e-20 * sum) || k > 1.0e6 {
            break;
        }
        k += 1.0;
    }
    h * sum
}

/// `(e^x K_nu(x), e^x K_{nu+1}(x))` for `nu >= 0` and `x > 0`.
fn k_pair_scaled(nu: f64, x: f64) -> (f64, f64) {
    let n = libm::round(nu);
    let mu = nu - n;
    let mut a = k_base(libm::fabs(mu), x);
    let mut b = k_base(mu + 1.0, x);
    let mut j = 1.0;
    while j <= n {
        let w = 2.0 * (mu + j);
        // a + w b / x with the product w b taken exactly (two-product) before the division
        let p = w * b;
        let pe = libm::fma(w, b, -p);
        let q = p / x;
        let c = a + (q + (libm::fma(-q, x, p) + pe) / x);
        a = b;
        b = c;
        j += 1.0;
    }
    (a, b)
}

/// `I_{v+1}(x) / I_v(x)` for `v >= 0`, `x > 0` (modified Lentz).
fn i_ratio(v: f64, x: f64) -> Result<f64, Error> {
    const TINY: f64 = 1e-300;
    let mut f = TINY;
    let mut c = f;
    let mut d = 0.0;
    for j in 1..=CF_LIMIT {
        let b = 2.0 * (v + f64::from(j)) / x;
        d += b;
        if d == 0.0 {
            d = TINY;
        }
        c = b + 1.0 / c;
        if c == 0.0 {
            c = TINY;
        }
        d = 1.0 / d;
        let delta = c * d;
        f *= delta;
        if libm::fabs(delta - 1.0) < 1e-16 {
            return Ok(f);
        }
    }
    Err(Error::NoConvergence {
        reason: "the continued fraction of the Bessel ratio",
    })
}

/// `I_nu(x)` by the power series, `0 < x <= 2`, `nu` not a negative whole number (not scaled).
fn i_series(nu: f64, x: f64) -> f64 {
    let half = 0.5 * x;
    let (mut t, first) = if nu >= 0.0 {
        let n = libm::floor(nu);
        let mu = nu - n;
        let mut t = libm::pow(half, mu) / gamma_core(1.0 + mu);
        let mut j = 1.0;
        while j <= n {
            t *= half / (mu + j);
            j += 1.0;
        }
        (t, 1.0)
    } else {
        (libm::pow(half, nu) / gamma_core(1.0 + nu), 1.0)
    };
    if !t.is_finite() || t == 0.0 {
        return t;
    }
    let q = half * half;
    let mut sum = t;
    let mut k = first;
    loop {
        t *= q / (k * (nu + k));
        sum += t;
        if (k > -nu && libm::fabs(t) < 1e-18 * libm::fabs(sum)) || k > 200.0 {
            break;
        }
        k += 1.0;
    }
    sum
}

fn is_whole(v: f64) -> bool {
    libm::fabs(libm::floor(v) - v) < f64::MIN_POSITIVE
}

/// `(e^-x I_nu(x), e^x K_nu(x))` for `0 < x`; `I` is skipped when `want_i` is false.
fn ik_scaled(nu: f64, x: f64, want_i: bool) -> Result<(f64, f64), Error> {
    let a = libm::fabs(nu);
    if is_whole(nu) {
        // whole order: the integer functions of `bessel` (same result by construction)
        let (mut n, mut t) = (0_i32, 0.0);
        while t < a {
            t += 1.0;
            n += 1;
        }
        let ks = crate::bessel::bessel_kne::<f64>(n, x).unwrap_or(f64::INFINITY);
        let is = if want_i {
            crate::bessel::bessel_ine::<f64>(n, x)?
        } else {
            0.0
        };
        return Ok((is, ks));
    }
    let (ks, ks1) = k_pair_scaled(a, x);
    if !want_i {
        return Ok((0.0, ks));
    }
    let neg = nu < 0.0 && !is_whole(nu);
    let is = if !neg && x <= SERIES_X {
        i_series(a, x) * libm::exp(-x)
    } else if neg && x <= SERIES_X {
        i_series(nu, x) * libm::exp(-x)
    } else {
        let r = i_ratio(a, x)?;
        let ip = 1.0 / (x * (ks1 + r * ks));
        if neg {
            ip + (2.0 / core::f64::consts::PI) * sin_pi(a) * libm::exp(-2.0 * x) * ks
        } else {
            ip
        }
    };
    Ok((is, ks))
}

fn finite(v: f64) -> Result<f64, Error> {
    if v.is_finite() { Ok(v) } else { Err(OVERFLOW) }
}

fn up(v: f64, x: f64) -> f64 {
    let h = libm::exp(0.5 * x);
    v * h * h
}

fn down(v: f64, x: f64) -> f64 {
    let h = libm::exp(-0.5 * x);
    v * h * h
}

/// `I_nu(0)`: the limit.
fn i_at_zero(nu: f64) -> Result<f64, Error> {
    if nu == 0.0 {
        Ok(1.0)
    } else if nu > 0.0 || is_whole(nu) {
        Ok(0.0)
    } else {
        Err(NOT_SUPPORTED)
    }
}

/// Modified Bessel function of the first kind `I_nu(x)` of real order.
///
/// # Usage
///
/// `nu` is the order (dimensionless, `|nu| <= 200`) and `x` is a dimensionless real with
/// `0 <= x <= 100000`. At `x = 0` the limits are `I_0 = 1` and `I_nu = 0` for `nu > 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for NaN or infinite arguments, `|nu| > 200`, `x < 0` or `x > 100000`;
/// [`Error::NoValue`] for `x = 0` with negative non-whole `nu` (not supported) and when the
/// result is above the largest finite value (`x` above about 713 for small `nu`; use
/// [`bessel_i_nu_scaled`]).
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel_real::bessel_i_nu(0.5_f64, 1.0_f64).unwrap();
/// assert!((y - 0.937_674_888_245_487_65).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_k_nu`]: `K` of real order.
/// - [`bessel_ik_nu`]: `I` and `K` in one call.
///
/// # References
///
/// Method: `docs/methods/bessel_real.md#bessel_i_nu`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 10.25.2, 10.27.2, 10.27.3; read through another work; role: formula)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_i_nu<T: Float>(nu: T, x: T) -> Result<T, Error> {
    let (n, xf) = (nu.to_f64(), x.to_f64());
    check(n, xf)?;
    if xf == 0.0 {
        return i_at_zero(n).map(T::from_f64);
    }
    let (is, _) = ik_scaled(n, xf, true)?;
    finite(up(is, xf)).map(T::from_f64)
}

/// Scaled `e^(-x) I_nu(x)`; see [`bessel_i_nu`]. It does not overflow for large `x`.
///
/// # Usage
///
/// As [`bessel_i_nu`]. The result is dimensionless.
///
/// # Errors
///
/// As [`bessel_i_nu`], without the overflow for large `x`.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel_real::bessel_i_nu_scaled(0.5_f64, 1.0_f64).unwrap();
/// assert!((y - 0.344_951_313_888_244_6).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`bessel_i_nu`]: the plain form.
///
/// # References
///
/// Method: `docs/methods/bessel_real.md#bessel_i_nu_scaled`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 10.25.2, 10.27.2, 10.27.3; read through another work; role: formula)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_i_nu_scaled<T: Float>(nu: T, x: T) -> Result<T, Error> {
    let (n, xf) = (nu.to_f64(), x.to_f64());
    check(n, xf)?;
    if xf == 0.0 {
        return i_at_zero(n).map(T::from_f64);
    }
    let (is, _) = ik_scaled(n, xf, true)?;
    finite(is).map(T::from_f64)
}

/// Modified Bessel function of the second kind `K_nu(x)` of real order; `K_{-nu} = K_nu`.
///
/// # Usage
///
/// `nu` is the order (dimensionless, `|nu| <= 200`) and `x` is a dimensionless real with
/// `0 <= x <= 100000`. At `x = 0` the result is `+infinity` (the limit).
///
/// # Errors
///
/// [`Error::InvalidInput`] for NaN or infinite arguments, `|nu| > 200`, `x < 0` or `x > 100000`;
/// [`Error::NoValue`] when the result is above the largest finite value (small `x`, large `nu`).
/// The result underflows to 0 or a subnormal value for `x` above about 700.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel_real::bessel_k_nu(1.0_f64 / 3.0, 2.0_f64).unwrap();
/// assert!((y - 0.116_544_961_296_165_25).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_i_nu`]: `I` of real order.
/// - [`bessel_ik_nu`]: `I` and `K` in one call.
///
/// # References
///
/// Method: `docs/methods/bessel_real.md#bessel_k_nu`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 10.25.2, 10.27.2, 10.27.3; read through another work; role: formula)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_k_nu<T: Float>(nu: T, x: T) -> Result<T, Error> {
    let (n, xf) = (nu.to_f64(), x.to_f64());
    check(n, xf)?;
    if xf == 0.0 {
        return Ok(T::INFINITY);
    }
    let (_, ks) = ik_scaled(n, xf, false)?;
    finite(down(ks, xf)).map(T::from_f64)
}

/// Scaled `e^(x) K_nu(x)`; see [`bessel_k_nu`]. It does not underflow for large `x`.
///
/// # Usage
///
/// As [`bessel_k_nu`]. The result is dimensionless.
///
/// # Errors
///
/// As [`bessel_k_nu`], without the underflow for large `x`.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel_real::bessel_k_nu_scaled(0.5_f64, 1.0_f64).unwrap();
/// assert!((y - 1.253_314_137_315_500_3).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_k_nu`]: the plain form.
///
/// # References
///
/// Method: `docs/methods/bessel_real.md#bessel_k_nu_scaled`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 10.25.2, 10.27.2, 10.27.3; read through another work; role: formula)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_k_nu_scaled<T: Float>(nu: T, x: T) -> Result<T, Error> {
    let (n, xf) = (nu.to_f64(), x.to_f64());
    check(n, xf)?;
    if xf == 0.0 {
        return Ok(T::INFINITY);
    }
    let (_, ks) = ik_scaled(n, xf, false)?;
    finite(ks).map(T::from_f64)
}

/// The pair `(I_nu(x), K_nu(x))` in one call.
///
/// # Usage
///
/// As [`bessel_i_nu`]. One shared computation of `K` gives both values.
///
/// # Errors
///
/// As [`bessel_i_nu`] and [`bessel_k_nu`]; when `I` overflows the call gives the error (use the
/// scaled forms for large `x`).
///
/// # Examples
///
/// ```
/// let (i, k) = ricemath_special::bessel_real::bessel_ik_nu(0.5_f64, 1.0_f64).unwrap();
/// assert!((i - 0.937_674_888_245_487_65).abs() < 1e-14);
/// assert!((k - 0.461_068_504_447_894_56).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_i_nu`]: `I` alone.
/// - [`bessel_k_nu`]: `K` alone.
///
/// # References
///
/// Method: `docs/methods/bessel_real.md#bessel_ik_nu`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 10.25.2, 10.27.2, 10.27.3; read through another work; role: formula)
pub fn bessel_ik_nu<T: Float>(nu: T, x: T) -> Result<(T, T), Error> {
    let (n, xf) = (nu.to_f64(), x.to_f64());
    check(n, xf)?;
    if xf == 0.0 {
        return Ok((T::from_f64(i_at_zero(n)?), T::INFINITY));
    }
    let (is, ks) = ik_scaled(n, xf, true)?;
    let i = finite(up(is, xf))?;
    let k = finite(down(ks, xf))?;
    Ok((T::from_f64(i), T::from_f64(k)))
}

// ---------------------------------------------------------------------------------------------
// Part 2: J and Y of real order.
// ---------------------------------------------------------------------------------------------

const JY_NOT_SUPPORTED: Error = Error::NoValue {
    reason: "not supported: the series loses digits here (x large, or nu near a whole number)",
};
const JY_ZERO_NOT_SUPPORTED: Error = Error::NoValue {
    reason: "not supported: negative non-whole order at x = 0",
};

/// `Gamma(1 + a)` for `0 <= a < 1`, more accurate than `gamma_core` here. Near 1 the exponential of
/// the series `ln Gamma(1 + a)`; otherwise `Gamma(1 + a) = Gamma(20 + a) / prod_{j=1}^{19} (a + j)`
/// with `Gamma(20 + a) = 19! exp(L(20, a))` (the difference of the crate, no cancellation) and the
/// factors `j / (a + j)` multiplied in double-double.
fn gamma_1p(a: f64) -> f64 {
    if a <= 0.25 {
        return libm::exp(ln_gamma_1p(a));
    }
    let mut r = (1.0, 0.0);
    let mut j = 1.0;
    while j < 20.0 {
        r = dd_mul(r, dd_mul((j, 0.0), dd_inv(two_sum(a, j))));
        j += 1.0;
    }
    (r.0 + r.1) * libm::exp(ln_gamma_difference(20.0, a))
}

fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

/// Product of two double-double numbers.
fn dd_mul(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let p = a.0 * b.0;
    let e = libm::fma(a.0, b.0, -p) + (a.0 * b.1 + a.1 * b.0);
    let s = p + e;
    (s, e - (s - p))
}

/// Reciprocal of a double-double number.
fn dd_inv(a: (f64, f64)) -> (f64, f64) {
    let q = 1.0 / a.0;
    let r = libm::fma(-q, a.0, 1.0) - q * a.1;
    (q, r * q)
}

/// Power series DLMF 10.2.2 of `J_o(x)` for `o` not a negative whole number, `x > 0`.
/// Returns `(sum, largest |term|)`. The first term is made by a product, so large `|o|` does not
/// overflow in the gamma function.
fn j_series(o: f64, x: f64) -> (f64, f64) {
    let h = 0.5 * x;
    let ih = dd_inv((h, 0.0));
    let mut t: (f64, f64);
    if o >= 0.0 {
        let n = libm::floor(o);
        let mu = o - n;
        t = (libm::pow(h, mu) / gamma_1p(mu), 0.0);
        let mut j = 1.0;
        while j <= n {
            t = dd_mul(t, dd_mul((h, 0.0), dd_inv(two_sum(mu, j))));
            j += 1.0;
        }
    } else {
        // o = -(n + f), 0 < f < 1: 1 / Gamma(1 + o) = -sin(pi o) Gamma(n + f) / pi (reflection)
        let a = -o;
        let n = libm::floor(a);
        let f = a - n;
        let mut g = libm::pow(h, -f) * gamma_1p(f) * (-sin_pi(o) / core::f64::consts::PI);
        if n < 1.0 {
            g /= f;
        }
        t = (g, 0.0);
        let mut j = 1.0;
        while j < n {
            t = dd_mul(t, dd_mul(two_sum(f, j), ih));
            j += 1.0;
        }
        if n >= 1.0 {
            t = dd_mul(t, ih);
        }
    }
    let t = t.0 + t.1;
    let mut t = t;
    if !t.is_finite() || t == 0.0 {
        return (t, libm::fabs(t));
    }
    let q = -h * h;
    let mut sum = t;
    let mut big = libm::fabs(t);
    let mut k = 1.0;
    loop {
        t *= q / (k * (o + k));
        sum += t;
        big = big.max(libm::fabs(t));
        if (k > -o && libm::fabs(t) < 1e-18 * big) || k > 500.0 {
            break;
        }
        k += 1.0;
    }
    (sum, big)
}

/// Unit rounding error of the series sums, times a margin for the gamma function and `pow`.
const SERIES_ERR: f64 = 2.0 * f64::EPSILON;

fn whole_index(nu: f64) -> i32 {
    // |nu| <= 200 here: a counting loop avoids a cast
    let a = libm::fabs(nu);
    let (mut n, mut t) = (0_i32, 0.0);
    while t < a {
        t += 1.0;
        n += 1;
    }
    if nu < 0.0 { -n } else { n }
}

/// `(J, Y)` at `x > 0`; `Y` is skipped when `want_y` is false.
fn jy_core(nu: f64, x: f64, want_y: bool) -> Result<(f64, f64), Error> {
    if is_whole(nu) {
        let n = whole_index(nu);
        let j = crate::bessel::bessel_jn::<f64>(n, x)?;
        let y = if want_y {
            crate::bessel::bessel_yn::<f64>(n, x)?
        } else {
            0.0
        };
        return Ok((j, y));
    }
    let (j, jbig) = j_series(nu, x);
    // J: the error bound is relative 1e-15 of the value, or absolute 1e-15 (zeros of J)
    let jerr = SERIES_ERR * jbig;
    if !(j.is_finite() && (jerr <= 2.0e-15 * libm::fabs(j) || jerr <= 2.0e-15)) {
        return Err(JY_NOT_SUPPORTED);
    }
    if !want_y {
        return Ok((j, 0.0));
    }
    let (jneg, jnegbig) = j_series(-nu, x);
    let s = sin_pi(nu);
    let y = (j * cos_pi(nu) - jneg) / s;
    if !y.is_finite() {
        return Err(OVERFLOW);
    }
    let yerr = SERIES_ERR * (jbig * libm::fabs(cos_pi(nu)) + jnegbig) / libm::fabs(s);
    if !(yerr <= 2.0e-15 * libm::fabs(y) || yerr <= 2.0e-15) {
        return Err(JY_NOT_SUPPORTED);
    }
    Ok((j, y))
}

/// `Y_nu(0+)` limit: `Err` when the text gives none.
fn y_at_zero(nu: f64) -> Result<f64, Error> {
    if is_whole(nu) {
        // Y_n -> -infinity for n >= 0; Y_{-n} = (-1)^n Y_n
        let odd = libm::fabs(libm::fmod(libm::fabs(nu), 2.0)) > 0.5;
        return Ok(if nu < 0.0 && odd {
            f64::INFINITY
        } else {
            f64::NEG_INFINITY
        });
    }
    if nu > 0.0 {
        Ok(f64::NEG_INFINITY)
    } else {
        Err(JY_ZERO_NOT_SUPPORTED)
    }
}

/// `J_nu(0+)` limit.
fn j_at_zero(nu: f64) -> Result<f64, Error> {
    if nu == 0.0 {
        Ok(1.0)
    } else if nu > 0.0 || is_whole(nu) {
        Ok(0.0)
    } else {
        Err(JY_ZERO_NOT_SUPPORTED)
    }
}

/// Bessel function of the first kind `J_nu(x)` of real order.
///
/// # Usage
///
/// `nu` is the order (dimensionless, `|nu| <= 200`) and `x` is a dimensionless real with
/// `0 <= x <= 100000`. At `x = 0` the limits are `J_0 = 1` and `J_nu = 0` for `nu > 0` and for
/// whole negative `nu`. A whole `nu` gives the result of `bessel_jn`. Other `nu`: the power series
/// (accurate for about `x <= 2 sqrt(|nu| + 1)`).
///
/// # Errors
///
/// [`Error::InvalidInput`] for NaN or infinite arguments, `|nu| > 200`, `x < 0` or `x > 100000`;
/// [`Error::NoValue`] ("not supported") for `x = 0` with negative non-whole `nu`, and where the
/// series would lose digits (non-whole `nu` and larger `x`).
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel_real::bessel_j_nu(0.5_f64, 1.0_f64).unwrap();
/// assert!((y - 0.671_396_707_141_803_1).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`bessel_y_nu`]: `Y` of real order.
/// - [`bessel_jy_nu`]: `J` and `Y` in one call.
///
/// # References
///
/// Method: `docs/methods/bessel_real.md#bessel_j_nu`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 10.2.2, 10.2.3; read through another work; role: formula)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_j_nu<T: Float>(nu: T, x: T) -> Result<T, Error> {
    let (n, xf) = (nu.to_f64(), x.to_f64());
    check(n, xf)?;
    if xf == 0.0 {
        return j_at_zero(n).map(T::from_f64);
    }
    jy_core(n, xf, false).map(|(j, _)| T::from_f64(j))
}

/// Bessel function of the second kind `Y_nu(x)` of real order.
///
/// # Usage
///
/// As [`bessel_j_nu`]. At `x = 0` the result is `-infinity` for `nu >= 0` (and for negative whole
/// `nu` the sign is `(-1)^nu` times that). Non-whole `nu` uses DLMF 10.2.3 on the two series; the
/// call is refused where that loses digits (`nu` within about 0.25 of a whole number, or larger `x`).
///
/// # Errors
///
/// As [`bessel_j_nu`]; [`Error::NoValue`] also when the result is outside the range of `f64`
/// (small `x`, large `nu`), as for `bessel_yn`.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel_real::bessel_y_nu(0.5_f64, 1.0_f64).unwrap();
/// assert!((y + 0.431_098_868_018_376_08).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`bessel_j_nu`]: `J` of real order.
/// - [`bessel_jy_nu`]: `J` and `Y` in one call.
///
/// # References
///
/// Method: `docs/methods/bessel_real.md#bessel_y_nu`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 10.2.2, 10.2.3; read through another work; role: formula)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_y_nu<T: Float>(nu: T, x: T) -> Result<T, Error> {
    let (n, xf) = (nu.to_f64(), x.to_f64());
    check(n, xf)?;
    if xf == 0.0 {
        return y_at_zero(n).map(T::from_f64);
    }
    jy_core(n, xf, true).map(|(_, y)| T::from_f64(y))
}

/// The pair `(J_nu(x), Y_nu(x))` in one call.
///
/// # Usage
///
/// As [`bessel_j_nu`]. The two series are summed once.
///
/// # Errors
///
/// As [`bessel_y_nu`] (the pair fails when `Y` fails).
///
/// # Examples
///
/// ```
/// let (j, y) = ricemath_special::bessel_real::bessel_jy_nu(0.5_f64, 1.0_f64).unwrap();
/// assert!((j - 0.671_396_707_141_803_1).abs() < 1e-15);
/// assert!((y + 0.431_098_868_018_376_08).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`bessel_j_nu`]: `J` alone.
/// - [`bessel_y_nu`]: `Y` alone.
///
/// # References
///
/// Method: `docs/methods/bessel_real.md#bessel_jy_nu`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 10.2.2, 10.2.3; read through another work; role: formula)
pub fn bessel_jy_nu<T: Float>(nu: T, x: T) -> Result<(T, T), Error> {
    let (n, xf) = (nu.to_f64(), x.to_f64());
    check(n, xf)?;
    if xf == 0.0 {
        return Ok((T::from_f64(j_at_zero(n)?), T::from_f64(y_at_zero(n)?)));
    }
    let (j, y) = jy_core(n, xf, true)?;
    Ok((T::from_f64(j), T::from_f64(y)))
}

/// Slope `d/dx` of one of the six functions, from the recurrence in `f` (derived; the generator
/// `tools/oracle/gen_bessel_real.py --check` confirms each form with `mp.diff` at 20 points).
/// `f(nu, x)` is the plain function and `kind` selects the recurrence.
fn slope_nu<T: Float>(
    kind: u8,
    f: fn(T, T) -> Result<T, Error>,
    nu: T,
    x: T,
) -> Result<T, UncertainError> {
    let one = T::ONE;
    let fail = |_| UncertainError::Plain(NOT_SUPPORTED);
    // Outside the region of the plain functions (nu - 1 below -200, x = 0) there is no slope.
    if x <= T::ZERO || nu.to_f64() - 1.0 < -MAX_NU {
        return Err(UncertainError::Plain(NOT_SUPPORTED));
    }
    let a = f(nu, x).map_err(fail)?;
    let b = f(nu - one, x).map_err(fail)?;
    let r = nu / x;
    let g = match kind {
        0 => b - r * a,
        1 => -b - r * a,
        2 => b - (r + one) * a,
        _ => (one - r) * a - b,
    };
    if g.is_finite() {
        Ok(g)
    } else {
        Err(UncertainError::Unavailable(Unavailable {
            reason: "slope of the output with respect to x is not finite",
        }))
    }
}

fn run_u<T: Float>(
    kind: u8,
    f: fn(T, T) -> Result<T, Error>,
    nu: T,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (xv, s) = (x.value(), x.std_dev());
    if !(s >= T::ZERO && s.is_finite()) {
        return Err(UncertainError::BadStdDev { input: "x" });
    }
    let value = f(nu, xv)?;
    let g = slope_nu(kind, f, nu, xv)?;
    Ok(Uncertain {
        value,
        std_dev: g.abs() * s,
        warning: None,
    })
}

/// `J_nu(x)` with a standard uncertainty in `x`: the value of [`bessel_j_nu`] and `|slope| * std_dev`.
///
/// # Usage
///
/// `nu` is exact (no uncertainty in `nu`: the derivative with respect to the order is not
/// written). The slope is `dJ/dx = J_{nu-1}(x) - (nu/x) J_nu(x)` (derived, not read; confirmed by the generator with mpmath).
/// Region: `-199 <= nu <= 200` and `0 < x <= 1e5`; also the plain function must answer at order
/// `nu - 1`. Units: `nu`, `x` and the result are dimensionless; `std_dev` has the unit of `x`.
/// Tolerance: the value is bit for bit that of the plain call; the slope is within 5e-13
/// relative of the mpmath derivative (worst case in `docs/expansion/bessel-real-order-rs.md`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`] for a negative, infinite or NaN `std_dev`; the plain error
/// ([`Error::InvalidInput`]) for `|nu| > 200`, `x < 0`, `x > 1e5`, NaN or infinite;
/// [`Error::NoValue`] ("not supported") when the slope needs `x = 0`, an order below `-200`,
/// or the plain function refuses the order `nu - 1`.
///
/// # Examples
///
/// ```
/// use ricemath_special::bessel_real::{bessel_j_nu, bessel_j_nu_u};
/// use ricemath_special::uncertain::Measured;
/// let r = bessel_j_nu_u(0.5_f64, Measured::new(1.0_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), bessel_j_nu(0.5_f64, 1.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`bessel_j_nu`]: the plain call.
///
/// # References
///
/// Same method and sources as [`bessel_j_nu`]; method: `docs/methods/bessel_real.md#bessel_j_nu`.
pub fn bessel_j_nu_u<T: Float>(nu: T, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(0, bessel_j_nu::<T>, nu, x)
}

/// `Y_nu(x)` with a standard uncertainty in `x`: the value of [`bessel_y_nu`] and `|slope| * std_dev`.
///
/// # Usage
///
/// `nu` is exact (no uncertainty in `nu`: the derivative with respect to the order is not
/// written). The slope is `dY/dx = Y_{nu-1}(x) - (nu/x) Y_nu(x)` (derived, not read; confirmed by the generator with mpmath).
/// Region: `-199 <= nu <= 200` and `0 < x <= 1e5`; also the plain function must answer at order
/// `nu - 1`. Units: `nu`, `x` and the result are dimensionless; `std_dev` has the unit of `x`.
/// Tolerance: the value is bit for bit that of the plain call; the slope is within 5e-13
/// relative of the mpmath derivative (worst case in `docs/expansion/bessel-real-order-rs.md`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`] for a negative, infinite or NaN `std_dev`; the plain error
/// ([`Error::InvalidInput`]) for `|nu| > 200`, `x < 0`, `x > 1e5`, NaN or infinite;
/// [`Error::NoValue`] ("not supported") when the slope needs `x = 0`, an order below `-200`,
/// or the plain function refuses the order `nu - 1`.
///
/// # Examples
///
/// ```
/// use ricemath_special::bessel_real::{bessel_y_nu, bessel_y_nu_u};
/// use ricemath_special::uncertain::Measured;
/// let r = bessel_y_nu_u(0.5_f64, Measured::new(1.0_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), bessel_y_nu(0.5_f64, 1.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`bessel_y_nu`]: the plain call.
///
/// # References
///
/// Same method and sources as [`bessel_y_nu`]; method: `docs/methods/bessel_real.md#bessel_y_nu`.
pub fn bessel_y_nu_u<T: Float>(nu: T, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(0, bessel_y_nu::<T>, nu, x)
}

/// `I_nu(x)` with a standard uncertainty in `x`: the value of [`bessel_i_nu`] and `|slope| * std_dev`.
///
/// # Usage
///
/// `nu` is exact (no uncertainty in `nu`: the derivative with respect to the order is not
/// written). The slope is `dI/dx = I_{nu-1}(x) - (nu/x) I_nu(x)` (derived, not read; confirmed by the generator with mpmath).
/// Region: `-199 <= nu <= 200` and `0 < x <= 1e5`; also the plain function must answer at order
/// `nu - 1`. Units: `nu`, `x` and the result are dimensionless; `std_dev` has the unit of `x`.
/// Tolerance: the value is bit for bit that of the plain call; the slope is within 5e-13
/// relative of the mpmath derivative (worst case in `docs/expansion/bessel-real-order-rs.md`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`] for a negative, infinite or NaN `std_dev`; the plain error
/// ([`Error::InvalidInput`]) for `|nu| > 200`, `x < 0`, `x > 1e5`, NaN or infinite;
/// [`Error::NoValue`] ("not supported") when the slope needs `x = 0`, an order below `-200`,
/// or the plain function refuses the order `nu - 1`.
///
/// # Examples
///
/// ```
/// use ricemath_special::bessel_real::{bessel_i_nu, bessel_i_nu_u};
/// use ricemath_special::uncertain::Measured;
/// let r = bessel_i_nu_u(0.5_f64, Measured::new(1.0_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), bessel_i_nu(0.5_f64, 1.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`bessel_i_nu`]: the plain call.
///
/// # References
///
/// Same method and sources as [`bessel_i_nu`]; method: `docs/methods/bessel_real.md#bessel_i_nu`.
pub fn bessel_i_nu_u<T: Float>(nu: T, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(0, bessel_i_nu::<T>, nu, x)
}

/// `K_nu(x)` with a standard uncertainty in `x`: the value of [`bessel_k_nu`] and `|slope| * std_dev`.
///
/// # Usage
///
/// `nu` is exact (no uncertainty in `nu`: the derivative with respect to the order is not
/// written). The slope is `dK/dx = -K_{nu-1}(x) - (nu/x) K_nu(x)` (derived, not read; confirmed by the generator with mpmath).
/// Region: `-199 <= nu <= 200` and `0 < x <= 1e5`; also the plain function must answer at order
/// `nu - 1`. Units: `nu`, `x` and the result are dimensionless; `std_dev` has the unit of `x`.
/// Tolerance: the value is bit for bit that of the plain call; the slope is within 5e-13
/// relative of the mpmath derivative (worst case in `docs/expansion/bessel-real-order-rs.md`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`] for a negative, infinite or NaN `std_dev`; the plain error
/// ([`Error::InvalidInput`]) for `|nu| > 200`, `x < 0`, `x > 1e5`, NaN or infinite;
/// [`Error::NoValue`] ("not supported") when the slope needs `x = 0`, an order below `-200`,
/// or the plain function refuses the order `nu - 1`.
///
/// # Examples
///
/// ```
/// use ricemath_special::bessel_real::{bessel_k_nu, bessel_k_nu_u};
/// use ricemath_special::uncertain::Measured;
/// let r = bessel_k_nu_u(0.5_f64, Measured::new(1.0_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), bessel_k_nu(0.5_f64, 1.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`bessel_k_nu`]: the plain call.
///
/// # References
///
/// Same method and sources as [`bessel_k_nu`]; method: `docs/methods/bessel_real.md#bessel_k_nu`.
pub fn bessel_k_nu_u<T: Float>(nu: T, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    run_u(1, bessel_k_nu::<T>, nu, x)
}

/// `e^-x I_nu(x)` with a standard uncertainty in `x`: the value of [`bessel_i_nu_scaled`] and `|slope| * std_dev`.
///
/// # Usage
///
/// `nu` is exact (no uncertainty in `nu`: the derivative with respect to the order is not
/// written). The slope is `d/dx = S_{nu-1}(x) - (nu/x + 1) S_nu(x), S = e^-x I` (derived, not read; confirmed by the generator with mpmath).
/// Region: `-199 <= nu <= 200` and `0 < x <= 1e5`; also the plain function must answer at order
/// `nu - 1`. Units: `nu`, `x` and the result are dimensionless; `std_dev` has the unit of `x`.
/// Tolerance: the value is bit for bit that of the plain call; the slope is within 5e-13
/// relative of the mpmath derivative (worst case in `docs/expansion/bessel-real-order-rs.md`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`] for a negative, infinite or NaN `std_dev`; the plain error
/// ([`Error::InvalidInput`]) for `|nu| > 200`, `x < 0`, `x > 1e5`, NaN or infinite;
/// [`Error::NoValue`] ("not supported") when the slope needs `x = 0`, an order below `-200`,
/// or the plain function refuses the order `nu - 1`.
///
/// # Examples
///
/// ```
/// use ricemath_special::bessel_real::{bessel_i_nu_scaled, bessel_i_nu_scaled_u};
/// use ricemath_special::uncertain::Measured;
/// let r = bessel_i_nu_scaled_u(0.5_f64, Measured::new(1.0_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), bessel_i_nu_scaled(0.5_f64, 1.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`bessel_i_nu_scaled`]: the plain call.
///
/// # References
///
/// Same method and sources as [`bessel_i_nu_scaled`]; method: `docs/methods/bessel_real.md#bessel_i_nu_scaled`.
pub fn bessel_i_nu_scaled_u<T: Float>(
    nu: T,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(2, bessel_i_nu_scaled::<T>, nu, x)
}

/// `e^x K_nu(x)` with a standard uncertainty in `x`: the value of [`bessel_k_nu_scaled`] and `|slope| * std_dev`.
///
/// # Usage
///
/// `nu` is exact (no uncertainty in `nu`: the derivative with respect to the order is not
/// written). The slope is `d/dx = (1 - nu/x) S_nu(x) - S_{nu-1}(x), S = e^x K` (derived, not read; confirmed by the generator with mpmath).
/// Region: `-199 <= nu <= 200` and `0 < x <= 1e5`; also the plain function must answer at order
/// `nu - 1`. Units: `nu`, `x` and the result are dimensionless; `std_dev` has the unit of `x`.
/// Tolerance: the value is bit for bit that of the plain call; the slope is within 5e-13
/// relative of the mpmath derivative (worst case in `docs/expansion/bessel-real-order-rs.md`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`] for a negative, infinite or NaN `std_dev`; the plain error
/// ([`Error::InvalidInput`]) for `|nu| > 200`, `x < 0`, `x > 1e5`, NaN or infinite;
/// [`Error::NoValue`] ("not supported") when the slope needs `x = 0`, an order below `-200`,
/// or the plain function refuses the order `nu - 1`.
///
/// # Examples
///
/// ```
/// use ricemath_special::bessel_real::{bessel_k_nu_scaled, bessel_k_nu_scaled_u};
/// use ricemath_special::uncertain::Measured;
/// let r = bessel_k_nu_scaled_u(0.5_f64, Measured::new(1.0_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), bessel_k_nu_scaled(0.5_f64, 1.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`bessel_k_nu_scaled`]: the plain call.
///
/// # References
///
/// Same method and sources as [`bessel_k_nu_scaled`]; method: `docs/methods/bessel_real.md#bessel_k_nu_scaled`.
pub fn bessel_k_nu_scaled_u<T: Float>(
    nu: T,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(3, bessel_k_nu_scaled::<T>, nu, x)
}

#[rustfmt::skip]
#[path = "generated/bessel_real.rs"]
mod forms;
pub use forms::*;

/// [`bessel_ik_nu`] for measured `x`, with an independent uncertainty for each output.
///
/// # Usage
/// Uses the analytic scalar forms. Units and range are those of [`bessel_ik_nu`].
/// The order is exact where present. Outputs share the same uncertain input;
/// their standard deviations do not imply that the outputs are independent.
///
/// # Errors
/// Those of the plain function or its scalar uncertainty forms.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = Measured::new(1.2_f64, 0.0024).unwrap();
/// let r = ricemath_special::bessel_real::bessel_ik_nu_u(0.5_f64, m).unwrap();
/// assert!(r.0.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_ik_nu`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#bessel_ik_nu_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn bessel_ik_nu_u<T: Float>(
    nu: T,
    x: Measured<T>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    let plain = bessel_ik_nu(nu, x.value())?;
    let mut r0 = bessel_i_nu_u(nu, x)?;
    r0.value = plain.0;
    let mut r1 = bessel_k_nu_u(nu, x)?;
    r1.value = plain.1;
    Ok((r0, r1))
}

/// [`bessel_jy_nu`] for measured `x`, with an independent uncertainty for each output.
///
/// # Usage
/// Uses the analytic scalar forms. Units and range are those of [`bessel_jy_nu`].
/// The order is exact where present. Outputs share the same uncertain input;
/// their standard deviations do not imply that the outputs are independent.
///
/// # Errors
/// Those of the plain function or its scalar uncertainty forms.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = Measured::new(1.2_f64, 0.0024).unwrap();
/// let r = ricemath_special::bessel_real::bessel_jy_nu_u(0.5_f64, m).unwrap();
/// assert!(r.0.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_jy_nu`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#bessel_jy_nu_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn bessel_jy_nu_u<T: Float>(
    nu: T,
    x: Measured<T>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    let plain = bessel_jy_nu(nu, x.value())?;
    let mut r0 = bessel_j_nu_u(nu, x)?;
    r0.value = plain.0;
    let mut r1 = bessel_y_nu_u(nu, x)?;
    r1.value = plain.1;
    Ok((r0, r1))
}
