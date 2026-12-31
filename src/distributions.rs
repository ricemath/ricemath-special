//! Probability, tail and quantile functions of the chi-square, gamma, Poisson, Student t, F,
//! binomial and negative binomial distributions.
//!
//! Every function is a thin call of the incomplete gamma and beta functions of the crate:
//! `P` and `Q` are the regularized lower and upper incomplete gamma functions and `I_x(a, b)`
//! is the regularized incomplete beta function. The identities are the definitions of the
//! distributions; no source text was read (derived, `read: none`).
//!
//! ```text
//! pub fn chi2_cdf<T: Float>(x: T, k: T) -> Result<T, Error>
//! pub fn chi2_sf<T: Float>(x: T, k: T) -> Result<T, Error>
//! pub fn chi_square_quantile<T: Float>(p: T, k: T) -> Result<T, Error>
//! pub fn chi_square_quantile_upper<T: Float>(q: T, k: T) -> Result<T, Error>
//! pub fn gamma_dist_cdf<T: Float>(x: T, shape: T, scale: T) -> Result<T, Error>
//! pub fn gamma_dist_sf<T: Float>(x: T, shape: T, scale: T) -> Result<T, Error>
//! pub fn gamma_dist_quantile<T: Float>(p: T, shape: T, scale: T) -> Result<T, Error>
//! pub fn poisson_cdf<T: Float>(k: T, mean: T) -> Result<T, Error>
//! pub fn poisson_sf<T: Float>(k: T, mean: T) -> Result<T, Error>
//! pub fn student_t_sf<T: Float>(t: T, df: T) -> Result<T, Error>
//! pub fn student_t_ppf<T: Float>(p: T, df: T) -> Result<T, Error>
//! pub fn student_t_two_sided_quantile<T: Float>(confidence: T, df: T) -> Result<T, Error>
//! pub fn f_quantile<T: Float>(p: T, d1: T, d2: T) -> Result<T, Error>
//! pub fn f_quantile_upper<T: Float>(q: T, d1: T, d2: T) -> Result<T, Error>
//! pub fn binomial_sf<T: Float>(k: T, n: T, p: T) -> Result<T, Error>
//! pub fn neg_binomial_cdf<T: Float>(k: T, r: T, p: T) -> Result<T, Error>
//! ```
//!
//! `student_t_ppf` is the `student_t_quantile` of the task text (the name of the draft spec is
//! kept). `chi2_cdf` and `chi2_sf` are `chi_square_cdf` and `chi_square_sf` of the task text.
//! The beta distribution has `beta_inc` (cdf), `beta_inc_c` (sf) and `beta_inc_inv` (quantile)
//! in the crate: no second name is added.

use crate::beta_inc_inv::beta_inc_inv;
use crate::error::{Error, check_finite, check_non_negative, check_positive, check_range, value};
use crate::float::Float;
use crate::gamma_inv::{gamma_p_inv, gamma_q_inv};
use crate::incomplete_beta::{beta_inc, student_t_cdf};
use crate::incomplete_gamma::{gamma_p, gamma_q};

fn check_whole<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_non_negative(name, v)?;
    check_range(name, v, v.floor(), v.floor())
}

/// Chi-square cumulative probability `P(X <= x) = P(k/2, x/2)` for `x >= 0` and `k > 0`.
///
/// # Usage
///
/// Use it for a chi-square p-value from the lower side (dimensionless, `x >= 0`, degrees of freedom `k > 0`).
///
/// # Errors
/// `InvalidInput` for `x < 0` or not finite, and for `k <= 0` or not finite (`k` is checked first).
///
/// # Examples
/// `chi2_cdf(2.0, 2.0)` is `1 - exp(-1)`.
///
/// ```
/// let v = ricemath_special::distributions::chi2_cdf(2.0_f64, 2.0).unwrap();
/// assert!((v - (1.0 - (-1.0_f64).exp())).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`chi2_sf`].
pub fn chi2_cdf<T: Float>(x: T, k: T) -> Result<T, Error> {
    check_positive("k", k)?;
    check_non_negative("x", x)?;
    gamma_p(k / T::TWO, x / T::TWO)
}

/// Chi-square survival probability `P(X > x) = Q(k/2, x/2)`; keeps a tiny tail (a p-value).
///
/// # Usage
///
/// Use it for a chi-square p-value (upper tail); it keeps a tiny tail that `1 - cdf` would lose.
///
/// # Errors
/// As [`chi2_cdf`].
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::chi2_sf(100.0_f64, 3.0).unwrap();
/// assert!((v / 1.5541594313896049e-21 - 1.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`chi2_cdf`].
pub fn chi2_sf<T: Float>(x: T, k: T) -> Result<T, Error> {
    check_positive("k", k)?;
    check_non_negative("x", x)?;
    gamma_q(k / T::TWO, x / T::TWO)
}

/// Chi-square quantile: the `x` with `P(X <= x) = p`, `2 * P^-1(k/2, p)`, `p` in `[0, 1]`.
///
/// # Usage
///
/// Use it for a chi-square critical value from a lower-tail probability `p`.
///
/// # Errors
/// `InvalidInput` for `k <= 0` (checked first) or `p` outside `[0, 1]`; `NoValue` at `p = 1`.
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::chi_square_quantile(0.95_f64, 9.0).unwrap();
/// assert!((v - 16.918977604620447).abs() < 1e-11);
/// ```
///
/// # See also
///
/// [`chi_square_quantile_upper`].
pub fn chi_square_quantile<T: Float>(p: T, k: T) -> Result<T, Error> {
    check_positive("k", k)?;
    check_range("p", p, T::ZERO, T::ONE)?;
    value(gamma_p_inv(k / T::TWO, p)? * T::TWO)
}

/// Chi-square upper quantile: the `x` with `P(X > x) = q`, `2 * Q^-1(k/2, q)`; a small `q`
/// keeps its digits.
///
/// # Usage
///
/// Use it for a chi-square critical value from an upper-tail probability `q`, such as a significance level.
///
/// # Errors
/// As [`chi_square_quantile`], with `q` for `p`.
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::chi_square_quantile_upper(0.05_f64, 9.0).unwrap();
/// assert!((v - 16.918977604620447).abs() < 1e-11);
/// ```
///
/// # See also
///
/// [`chi_square_quantile`].
pub fn chi_square_quantile_upper<T: Float>(q: T, k: T) -> Result<T, Error> {
    check_positive("k", k)?;
    check_range("q", q, T::ZERO, T::ONE)?;
    value(gamma_q_inv(k / T::TWO, q)? * T::TWO)
}

fn gamma_args<T: Float>(shape: T, scale: T) -> Result<(), Error> {
    check_positive("shape", shape)?;
    check_positive("scale", scale)
}

/// Gamma distribution cumulative probability `P(shape, x/scale)`, `x >= 0`, `shape, scale > 0`.
///
/// # Usage
///
/// Use it for a gamma distribution lower-tail probability; `x` and `scale` share one unit.
///
/// # Errors
/// `InvalidInput` for `shape`, `scale` (checked first) or `x`.
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::gamma_dist_cdf(4.0_f64, 2.0, 3.0).unwrap();
/// assert!((v - 0.3849400110633042).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`gamma_dist_sf`].
pub fn gamma_dist_cdf<T: Float>(x: T, shape: T, scale: T) -> Result<T, Error> {
    gamma_args(shape, scale)?;
    check_non_negative("x", x)?;
    gamma_p(shape, x / scale)
}

/// Gamma distribution survival probability `Q(shape, x/scale)`.
///
/// # Usage
///
/// Use it for a gamma distribution upper-tail probability; `x` and `scale` share one unit.
///
/// # Errors
/// As [`gamma_dist_cdf`].
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::gamma_dist_sf(4.0_f64, 2.0, 3.0).unwrap();
/// assert!((v - 0.6150599889366958).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`gamma_dist_cdf`].
pub fn gamma_dist_sf<T: Float>(x: T, shape: T, scale: T) -> Result<T, Error> {
    gamma_args(shape, scale)?;
    check_non_negative("x", x)?;
    gamma_q(shape, x / scale)
}

/// Gamma distribution quantile `scale * P^-1(shape, p)`, `p` in `[0, 1]`.
///
/// # Usage
///
/// Use it for the `x` of a gamma distribution for a lower-tail probability; the result has the unit of `scale`.
///
/// # Errors
/// `InvalidInput` for `shape`, `scale` or `p`; `NoValue` when the result overflows.
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::gamma_dist_quantile(0.3849400110633042_f64, 2.0, 3.0)
///     .unwrap();
/// assert!((v - 4.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`gamma_dist_cdf`].
pub fn gamma_dist_quantile<T: Float>(p: T, shape: T, scale: T) -> Result<T, Error> {
    gamma_args(shape, scale)?;
    check_range("p", p, T::ZERO, T::ONE)?;
    value(gamma_p_inv(shape, p)? * scale)
}

/// Poisson cumulative probability `P(X <= k) = Q(k + 1, mean)`, whole `k >= 0`, `mean >= 0`.
///
/// # Usage
///
/// Use it for `P(X <= k)` for a count `k` (a whole number) and a mean count `mean > 0`.
///
/// # Errors
/// `InvalidInput` for `k` (negative or not whole) or `mean` (negative or not finite).
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::poisson_cdf(3.0_f64, 2.5).unwrap();
/// assert!((v - 0.75757613313306596).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`poisson_sf`].
pub fn poisson_cdf<T: Float>(k: T, mean: T) -> Result<T, Error> {
    check_whole("k", k)?;
    check_non_negative("mean", mean)?;
    gamma_q(k + T::ONE, mean)
}

/// Poisson survival probability `P(X > k) = P(k + 1, mean)`.
///
/// # Usage
///
/// Use it for `P(X > k)` for a count `k` (a whole number) and a mean count `mean > 0`.
///
/// # Errors
/// As [`poisson_cdf`].
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::poisson_sf(3.0_f64, 2.5).unwrap();
/// assert!((v - 0.24242386686693404).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`poisson_cdf`].
pub fn poisson_sf<T: Float>(k: T, mean: T) -> Result<T, Error> {
    check_whole("k", k)?;
    check_non_negative("mean", mean)?;
    gamma_p(k + T::ONE, mean)
}

/// Student t survival probability `P(T > t)` for finite `t` and `df > 0`.
///
/// # Usage
///
/// Use it for a one-sided Student t p-value `P(T > t)` with `df > 0` degrees of freedom.
///
/// # Errors
/// `InvalidInput` for `df` (checked first) or `t`.
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::student_t_sf(0.0_f64, 5.0).unwrap();
/// assert_eq!(v, 0.5);
/// ```
///
/// # See also
///
/// [`student_t_ppf`].
pub fn student_t_sf<T: Float>(t: T, df: T) -> Result<T, Error> {
    check_positive("df", df)?;
    check_finite("t", t)?;
    student_t_cdf(df, -t)
}

/// Student t quantile: the `t` with `P(T <= t) = p`, `0 < p < 1`, `df > 0`.
///
/// For `df = 1` and `df = 2` the closed forms are used. Otherwise, with `s` the smaller tail,
/// `I_{df/(df + t^2)}(df/2, 1/2) = 2 s` is inverted with [`beta_inc_inv`]; when `2 s` is above
/// one half the complement `I_{t^2/(df + t^2)}(1/2, df/2) = 1 - 2 s` is inverted instead.
///
/// # Usage
///
/// Use it for a Student t critical value from a probability `p`; `df > 0` need not be a whole number.
///
/// # Errors
/// `InvalidInput` for `df` (checked first) or `p` outside `[0, 1]`; `NoValue` at `p = 0` or `1`.
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::student_t_ppf(0.975_f64, 326.0).unwrap();
/// assert!((v - 1.9672675222597707).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`student_t_sf`].
pub fn student_t_ppf<T: Float>(p: T, df: T) -> Result<T, Error> {
    check_positive("df", df)?;
    check_range("p", p, T::ZERO, T::ONE)?;
    if p == T::ZERO || p == T::ONE {
        return Err(Error::NoValue {
            reason: "the quantile is infinite at p = 0 and p = 1",
        });
    }
    if p == T::HALF {
        return Ok(T::ZERO);
    }
    let upper = p > T::HALF;
    let s = if upper { T::ONE - p } else { p };
    let pi = T::from_f64(core::f64::consts::PI);
    let two_s = T::TWO * s;
    let t = if df == T::ONE {
        let a = pi * s;
        a.cos() / a.sin()
    } else if df == T::TWO {
        (T::ONE - two_s) / (two_s * (T::ONE - s)).sqrt()
    } else if two_s <= T::HALF {
        let x = beta_inc_inv(df / T::TWO, T::HALF, two_s)?;
        (df * ((T::ONE - x) / x)).sqrt()
    } else {
        let z = beta_inc_inv(T::HALF, df / T::TWO, T::ONE - two_s)?;
        (df * (z / (T::ONE - z))).sqrt()
    };
    value(if upper { t } else { -t })
}

/// Two-sided Student t critical value `student_t_ppf((1 + confidence)/2, df)`; `confidence` in `(0, 1)`.
///
/// # Usage
///
/// Use it for the half width factor of a two-sided confidence interval (`confidence` in `[0, 1]`).
///
/// # Errors
/// `InvalidInput` for `df` (first) or `confidence` outside `[0, 1]`; `NoValue` at `confidence = 1`.
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::student_t_two_sided_quantile(0.95_f64, 326.0).unwrap();
/// assert!((v - 1.9672675222597707).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`student_t_ppf`].
pub fn student_t_two_sided_quantile<T: Float>(confidence: T, df: T) -> Result<T, Error> {
    check_positive("df", df)?;
    check_range("confidence", confidence, T::ZERO, T::ONE)?;
    student_t_ppf((T::ONE + confidence) / T::TWO, df)
}

fn f_from_y<T: Float>(y: T, y_c: T, d1: T, d2: T) -> Result<T, Error> {
    value(d2 * y / (d1 * y_c))
}

/// F quantile: the `x` with `P(F <= x) = p`. With `y = I^-1(d1/2, d2/2, p)`, `x = d2 y / (d1 (1 - y))`.
///
/// # Usage
///
/// Use it for an F critical value from a lower-tail probability `p`; `d1` and `d2` are degrees of freedom.
///
/// # Errors
/// `InvalidInput` for `d1`, `d2` (checked first) or `p`; `NoValue` at `p = 1` (infinite).
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::f_quantile(0.95_f64, 2.0, 12.0).unwrap();
/// assert!((v - 3.8852938346523928).abs() < 1e-11);
/// ```
///
/// # See also
///
/// [`f_quantile_upper`].
pub fn f_quantile<T: Float>(p: T, d1: T, d2: T) -> Result<T, Error> {
    check_positive("d1", d1)?;
    check_positive("d2", d2)?;
    check_range("p", p, T::ZERO, T::ONE)?;
    if p == T::ZERO {
        return Ok(T::ZERO);
    }
    let (a, b) = (d1 / T::TWO, d2 / T::TWO);
    if p <= T::HALF {
        let y = beta_inc_inv(a, b, p)?;
        f_from_y(y, T::ONE - y, d1, d2)
    } else {
        let yc = beta_inc_inv(b, a, T::ONE - p)?;
        f_from_y(T::ONE - yc, yc, d1, d2)
    }
}

/// F upper quantile: the `x` with `P(F > x) = q`; the complement inverse keeps the digits of a small `q`.
///
/// # Usage
///
/// Use it for an F critical value from an upper-tail probability `q`; a small `q` keeps its digits.
///
/// # Errors
/// As [`f_quantile`], with `q` for `p`; `NoValue` at `q = 0`.
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::f_quantile_upper(0.05_f64, 2.0, 12.0).unwrap();
/// assert!((v - 3.8852938346523928).abs() < 1e-11);
/// ```
///
/// # See also
///
/// [`f_quantile`].
pub fn f_quantile_upper<T: Float>(q: T, d1: T, d2: T) -> Result<T, Error> {
    check_positive("d1", d1)?;
    check_positive("d2", d2)?;
    check_range("q", q, T::ZERO, T::ONE)?;
    if q == T::ONE {
        return Ok(T::ZERO);
    }
    let (a, b) = (d1 / T::TWO, d2 / T::TWO);
    if q <= T::HALF {
        let yc = beta_inc_inv(b, a, q)?;
        f_from_y(T::ONE - yc, yc, d1, d2)
    } else {
        let y = beta_inc_inv(a, b, T::ONE - q)?;
        f_from_y(y, T::ONE - y, d1, d2)
    }
}

/// Binomial survival probability `P(X > k) = I_p(k + 1, n - k)` for whole `k`, whole `n >= 0`,
/// `p` in `[0, 1]`; one below the support and zero at or above `n`.
///
/// # Usage
///
/// Use it for `P(X > k)` for `n` trials with success probability `p`; `k` is a whole number below `n`.
///
/// # Errors
/// `InvalidInput` for `k`, `n` or `p`, checked in signature order.
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::binomial_sf(7.0_f64, 10.0, 0.5).unwrap();
/// assert!((v - 0.0546875).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`binomial_sf`].
pub fn binomial_sf<T: Float>(k: T, n: T, p: T) -> Result<T, Error> {
    check_finite("k", k)?;
    check_range("k", k, k.floor(), k.floor())?;
    check_whole("n", n)?;
    check_range("p", p, T::ZERO, T::ONE)?;
    if k < T::ZERO {
        return Ok(T::ONE);
    }
    if k >= n {
        return Ok(T::ZERO);
    }
    beta_inc(k + T::ONE, n - k, p)
}

/// Negative binomial cumulative probability `P(X <= k) = I_p(r, k + 1)`: `k` failures before the
/// `r`-th success, success probability `p`; whole `k >= 0`, `r > 0`, `p` in `[0, 1]`.
///
/// # Usage
///
/// Use it for `P(X <= k)` for `k` failures before the `r`-th success with success probability `p`.
///
/// # Errors
/// `InvalidInput` for `k`, `r` or `p`, checked in signature order.
///
/// # Examples
/// ```
/// let v = ricemath_special::distributions::neg_binomial_cdf(2.0_f64, 3.0, 0.5).unwrap();
/// assert!((v - 0.5).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`binomial_sf`].
pub fn neg_binomial_cdf<T: Float>(k: T, r: T, p: T) -> Result<T, Error> {
    check_whole("k", k)?;
    check_positive("r", r)?;
    check_range("p", p, T::ZERO, T::ONE)?;
    beta_inc(r, k + T::ONE, p)
}

#[rustfmt::skip]
#[path = "generated/distributions.rs"]
mod forms;
pub use forms::*;
