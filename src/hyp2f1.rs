//! Gauss hypergeometric function `F(a, b; c; x)` of real arguments (stage 1: the direct series).
//!
//! Signatures: `hyp2f1(a, b, c, x)` is `F(a, b; c; x)`; `hyp2f1_regularized(a, b, c, x)` is
//! `F(a, b; c; x) / Gamma(c)`. All arguments are real and have no unit.
//!
//! Definitions (NIST DLMF section 15.2): `F(a, b; c; x) = sum_{s>=0} (a)_s (b)_s x^s / ((c)_s s!)`
//! for `|x| < 1` and `c` not `0, -1, -2, ...`; the regularized form has the same series over
//! `Gamma(c + s)`.
//!
//! Method: the terms are made by the ratio `t(s+1) = t(s) (a+s)(b+s) x / ((c+s)(s+1))` and summed in
//! double-double arithmetic (a pair of `f64`). The sum of the absolute values of the terms divided by
//! the size of the sum gives a bound of the lost digits. When the bound is above `1e-15`, or the series
//! does not converge in the step limit, the function returns the error "not supported": an honest
//! smaller region is better than a wrong digit. When `a` or `b` is a whole number `<= 0` the series
//! ends and is summed exactly for every `x`. For `-1 <= x < 0` the transformation
//! `F(a, b; c; x) = (1-x)^(-a) F(a, c-b; c; x/(x-1))` is used, and for `0.3 <= x <= 0.9` the transformation
//! with `1 - x` (two terms with gamma functions); both were confirmed with the generator, source not
//! read. The method with the smallest error bound is taken. No value at `x = 1` and no contiguous
//! relation is used.
//!
//! Guaranteed region of the full job: `-1 <= x <= 0.9`, `|a| <= 30`, `|b| <= 30`,
//! `1e-3 <= |c| <= 60`. Points where no method reaches the tolerance, including `c - a - b` a whole
//! number where the direct series is too slow (the limit form), give "not supported".
//!
//! Errors: `InvalidInput` when an argument is not finite, or when `c` is within `1e-9` of `0, -1,
//! -2, ...`; `NoValue` with the reason "not supported" where the series cannot give the tolerance.

use crate::error::{Error, check_finite, value};
use crate::float::Float;

type Dd = (f64, f64);

/// Largest number of series steps.
const MAX_STEPS: f64 = 20_000.0;
/// Largest relative error bound that is accepted.
const LOSS_LIMIT: f64 = 1e-15;
/// Largest `x` of the guaranteed region.
const X_MAX: f64 = 0.9;
/// Smallest `x` where the transformation with `1 - x` is tried.
const X_ONE_MINUS: f64 = 0.3;
/// Largest relative error bound that is accepted for a transformation.
const TRANSFORM_LIMIT: f64 = 2e-14;

fn not_supported() -> Error {
    Error::NoValue {
        reason: "not supported",
    }
}

fn two_sum(a: f64, b: f64) -> Dd {
    let s = a + b;
    let v = s - a;
    (s, (a - (s - v)) + (b - v))
}
fn quick(a: f64, b: f64) -> Dd {
    let s = a + b;
    (s, b - (s - a))
}
fn two_prod(a: f64, b: f64) -> Dd {
    let p = a * b;
    (p, libm::fma(a, b, -p))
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
fn neg(a: Dd) -> Dd {
    (-a.0, -a.1)
}
/// `a / b` for two double-doubles, by three quotient corrections.
fn div(a: Dd, b: Dd) -> Dd {
    let q1 = a.0 / b.0;
    let r = add(a, neg(mul((q1, 0.0), b)));
    let q2 = r.0 / b.0;
    let r = add(r, neg(mul((q2, 0.0), b)));
    let q3 = r.0 / b.0;
    let (s, e) = quick(q1, q2);
    add((s, e), (q3, 0.0))
}

/// If `v` is exactly a whole number `<= 0` with `-v` at most `MAX_STEPS`, returns `-v` as a count.
fn nonpositive_integer(v: Dd) -> Option<f64> {
    if v.1 == 0.0 && v.0 <= 0.0 && (v.0 - libm::floor(v.0)).abs() <= 0.0 && -v.0 <= MAX_STEPS {
        Some(-v.0)
    } else {
        None
    }
}

fn first_end(p: Option<f64>, q: Option<f64>) -> Option<f64> {
    match (p, q) {
        (Some(p), Some(q)) => Some(p.min(q)),
        (Some(p), None) | (None, Some(p)) => Some(p),
        (None, None) => None,
    }
}

/// Sums the series with double-double parameters. `last` is the index of the last term of a
/// polynomial, or `None`. Returns the sum and a bound of its relative error.
fn series(a: Dd, b: Dd, c: Dd, x: Dd, last: Option<f64>) -> Result<(f64, f64), Error> {
    let (abs_a, abs_b, abs_c) = (a.0.abs(), b.0.abs(), c.0.abs());
    let s0 = 2.0 * (abs_a + abs_b + abs_c) + 20.0;
    let mut term: Dd = (1.0, 0.0);
    let mut sum: Dd = (1.0, 0.0);
    let mut abs_sum = 1.0_f64;
    let mut n = 0.0_f64;
    loop {
        if let Some(l) = last {
            if n >= l {
                break;
            }
        } else if n >= MAX_STEPS {
            return Err(not_supported());
        }
        let s = n;
        let num = mul(mul(add(a, (s, 0.0)), add(b, (s, 0.0))), x);
        let den = mul(add(c, (s, 0.0)), (s + 1.0, 0.0));
        term = div(mul(term, num), den);
        n += 1.0;
        if !term.0.is_finite() {
            return Err(not_supported());
        }
        sum = add(sum, term);
        abs_sum += term.0.abs();
        if last.is_none() && n >= s0 {
            let m = n;
            let q = x.0.abs() * (m + abs_a) * (m + abs_b) / ((m - abs_c) * (m + 1.0));
            if q < 0.98 {
                let tail = 2.0 * term.0.abs() * q / (1.0 - q);
                if tail <= 1e-19 * sum.0.abs() {
                    break;
                }
            }
        }
    }
    let total = sum.0;
    if !total.is_finite() || total == 0.0 || !abs_sum.is_finite() {
        return Err(not_supported());
    }
    // Each step adds about 1e-31 of relative error to its term (double-double).
    Ok((total, abs_sum * (n + 10.0) * 1e-31 / total.abs()))
}

/// `F(a, b; c; x) = (1-x)^(-a) F(a, c-b; c; x/(x-1))` for `-1 <= x < 0`. Returns the value and a
/// bound of its relative error. (Confirmed with the generator, source not read.)
fn pfaff(a: Dd, b: Dd, c: Dd, x: f64) -> Result<(f64, f64), Error> {
    let w = two_sum(1.0, -x); // 1 - x, exact
    let z = div((x, 0.0), neg(w)); // x / (x - 1)
    let cb = add(c, neg(b));
    let last = first_end(nonpositive_integer(a), nonpositive_integer(cb));
    let (s, loss) = series(a, cb, c, z, last)?;
    let e = -a.0 * libm::log1p(-x);
    Ok((libm::exp(e) * s, loss + 2.3e-16 * (1.0 + e.abs())))
}

/// Error bound of `ln|Gamma(v)|` as part of an exponent, and the error of the argument `v + lo`.
fn gamma_error(v: f64, lo: f64) -> f64 {
    let mut psi = libm::log(v.abs() + 2.0);
    if v < 0.0 {
        psi += 1.0 / (v - libm::round(v)).abs().max(1e-300);
    }
    lo.abs() * psi
}

/// `ln|Gamma(v)|`, its sign, and a bound of the absolute error.
fn lg(v: Dd) -> Result<(f64, f64, f64), Error> {
    let l = crate::gamma::ln_gamma(v.0).map_err(|_| not_supported())?;
    let sign = crate::gamma::gamma_sign(v.0).map_err(|_| not_supported())?;
    Ok((l, sign, 2.2e-16 * (1.0 + l.abs()) + gamma_error(v.0, v.1)))
}

/// `F(a, b; c; x)` by the transformation with `1 - x` for `0 < x < 1`. With `d = c - a - b` and `G`
/// the gamma function, the first term is `G(c) G(d) / (G(c-a) G(c-b)) F(a, b; 1-d; 1-x)` and the
/// second is `(1-x)^d G(c) G(-d) / (G(a) G(b)) F(c-a, c-b; 1+d; 1-x)`.
/// (Confirmed with the generator, source not read.) A whole number `d` is the limit form: it is
/// refused. Returns the value and a bound of its relative error.
fn one_minus(a: f64, b: f64, c: f64, x: f64) -> Result<(f64, f64), Error> {
    let y = two_sum(1.0, -x);
    let ca = add((c, 0.0), (-a, 0.0));
    let cb = add((c, 0.0), (-b, 0.0));
    let d = add(ca, (-b, 0.0));
    if (d.0 - libm::round(d.0)).abs() < 1e-9 {
        return Err(not_supported());
    }
    if nonpositive_integer(ca).is_some() || nonpositive_integer(cb).is_some() {
        return Err(not_supported());
    }
    let (f1, l1) = series((a, 0.0), (b, 0.0), add((1.0, 0.0), neg(d)), y, None)?;
    let (f2, l2) = series(ca, cb, add((1.0, 0.0), d), y, None)?;
    // Order: c, d, -d, c-a, c-b, a, b. Each entry is (ln|Gamma|, sign, error bound).
    let g = [
        lg((c, 0.0))?,
        lg(d)?,
        lg(neg(d))?,
        lg(ca)?,
        lg(cb)?,
        lg((a, 0.0))?,
        lg((b, 0.0))?,
    ];
    let ly = d.0 * libm::log1p(-x);
    let l_1 = g[0].0 + g[1].0 - g[3].0 - g[4].0;
    let l_2 = ly + g[0].0 + g[2].0 - g[5].0 - g[6].0;
    let e_1 = g[0].2 + g[1].2 + g[3].2 + g[4].2 + 1.2e-16 * (1.0 + l_1.abs());
    let e_2 = g[0].2
        + g[2].2
        + g[5].2
        + g[6].2
        + 2.3e-16 * (1.0 + ly.abs())
        + 1.2e-16 * (1.0 + l_2.abs());
    if l_1.abs() > 700.0 || l_2.abs() > 700.0 {
        return Err(not_supported());
    }
    let t_1 = g[0].1 * g[1].1 * g[3].1 * g[4].1 * libm::exp(l_1) * f1;
    let t_2 = g[0].1 * g[2].1 * g[5].1 * g[6].1 * libm::exp(l_2) * f2;
    let total = t_1 + t_2;
    if !total.is_finite() || total == 0.0 {
        return Err(not_supported());
    }
    let err = (t_1.abs() * (e_1 + l1) + t_2.abs() * (e_2 + l2)) / total.abs();
    Ok((total, err + 2.3e-16))
}

/// Takes the candidate `r` when its error bound is within `limit` and below the best so far.
fn consider(best: &mut Option<(f64, f64)>, r: Result<(f64, f64), Error>, limit: f64) {
    if let Ok((v, e)) = r {
        if e <= limit && v.is_finite() && best.is_none_or(|(_, b)| e < b) {
            *best = Some((v, e));
        }
    }
}

fn core(a: f64, b: f64, c: f64, x: f64) -> Result<f64, Error> {
    let nearest = libm::round(c);
    if nearest <= 0.0 && (c - nearest).abs() <= 1e-9 {
        return Err(Error::InvalidInput {
            name: "c",
            reason: "must not be within 1e-9 of 0, -1, -2, ...",
        });
    }
    if x == 0.0 {
        return Ok(1.0);
    }
    let (ad, bd, cd) = ((a, 0.0), (b, 0.0), (c, 0.0));
    let last = first_end(nonpositive_integer(ad), nonpositive_integer(bd));
    if last.is_some() {
        let (v, loss) = series(ad, bd, cd, (x, 0.0), last)?;
        return if loss > LOSS_LIMIT {
            Err(not_supported())
        } else {
            Ok(v)
        };
    }
    let mut best: Option<(f64, f64)> = None;
    if x > -1.0 && x <= X_MAX {
        consider(&mut best, series(ad, bd, cd, (x, 0.0), None), LOSS_LIMIT);
    }
    if (-1.0..0.0).contains(&x) {
        consider(&mut best, pfaff(ad, bd, cd, x), TRANSFORM_LIMIT);
        consider(&mut best, pfaff(bd, ad, cd, x), TRANSFORM_LIMIT);
    }
    if (X_ONE_MINUS..=X_MAX).contains(&x) {
        consider(&mut best, one_minus(a, b, c, x), TRANSFORM_LIMIT);
    }
    best.map(|(v, _)| v).ok_or_else(not_supported)
}

fn checked<T: Float>(a: T, b: T, c: T, x: T) -> Result<(f64, f64, f64, f64), Error> {
    check_finite("a", a)?;
    check_finite("b", b)?;
    check_finite("c", c)?;
    check_finite("x", x)?;
    Ok((a.to_f64(), b.to_f64(), c.to_f64(), x.to_f64()))
}

/// The Gauss hypergeometric function `F(a, b; c; x)` for real `a`, `b`, `c`, `x` (no unit).
///
/// # Usage
///
/// The plain call is `hyp2f1(a, b, c, x)`; all four are dimensionless reals. Valid range:
/// `-1 <= x <= 0.9`, `|a| <= 30`, `|b| <= 30`, `1e-3 <= |c| <= 60`, `c` not within `1e-9` of
/// `0, -1, -2, ...`. The direct series is used near 0, the transformation `x/(x-1)` for `x < 0` and the
/// transformation with `1 - x` for `x >= 0.3`; when `a` or `b` is a whole number `<= 0` the finite
/// sum is used for every `x`.
///
/// # Errors
///
/// `InvalidInput` for an argument that is not finite, or for `c` within `1e-9` of `0, -1, -2, ...`.
/// `NoValue` ("not supported") where no method gives a relative error of `1e-13`, for example
/// `c - a - b` a whole number with a slow direct series, or large `a`, `b` of opposite sign near `x = 0.9`.
///
/// # Examples
///
/// ```
/// let v = ricemath_special::hyp2f1::hyp2f1(1.0_f64, 1.0, 2.0, 0.5).unwrap();
/// assert!((v - 2.0 * core::f64::consts::LN_2).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`hyp2f1_regularized`]: the same value divided by `Gamma(c)`.
///
/// # References
///
/// Method: `docs/methods/hyp2f1.md#hyp2f1`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 15.2.1, 15.2.2; read through another work; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 15.2.1; read directly; role: formula)
pub fn hyp2f1<T: Float>(a: T, b: T, c: T, x: T) -> Result<T, Error> {
    let (a, b, c, x) = checked(a, b, c, x)?;
    value(T::from_f64(core(a, b, c, x)?))
}

/// The regularized function `F(a, b; c; x) / Gamma(c)` for real `a`, `b`, `c`, `x` (no unit).
///
/// # Usage
///
/// The plain call is `hyp2f1_regularized(a, b, c, x)`. Valid range and errors as for [`hyp2f1`]; `c` at `0, -1, -2, ...` is an invalid input in this
/// stage. `NoValue` ("not supported") also where `Gamma(c)` has no finite value.
///
/// # Errors
///
/// As for [`hyp2f1`]; `Gamma(c)` with no finite value gives `NoValue` ("not supported").
///
/// # Examples
///
/// ```
/// let v = ricemath_special::hyp2f1::hyp2f1_regularized(1.0_f64, 1.0, 2.0, 0.5).unwrap();
/// assert!((v - 2.0 * core::f64::consts::LN_2).abs() < 1e-13); // Gamma(2) = 1
/// ```
///
/// # See also
///
/// - [`hyp2f1`]: the function without the division by `Gamma(c)`.
///
/// # References
///
/// Method: `docs/methods/hyp2f1.md#hyp2f1_regularized`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 15.2.1, 15.2.2; read through another work; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 15.2.2; read directly; role: formula)
pub fn hyp2f1_regularized<T: Float>(a: T, b: T, c: T, x: T) -> Result<T, Error> {
    let (a, b, c, x) = checked(a, b, c, x)?;
    let f = core(a, b, c, x)?;
    let g = crate::gamma::gamma(c).map_err(|_| not_supported())?;
    value(T::from_f64(f / g))
}

#[rustfmt::skip]
#[path = "generated/hyp2f1.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spot_value() {
        let v = hyp2f1(1.0_f64, 1.0, 2.0, 0.5).unwrap();
        assert!((v - 1.386_294_361_119_890_6).abs() < 1e-14);
    }

    /// Confirmation of each transformation against the mpmath table (30 points or more each).
    #[test]
    fn transformations_are_confirmed() {
        const CONFIRM: &str = include_str!("../tests/data/hyp2f1/hyp2f1_confirm.tsv");
        let (mut pfaff_n, mut minus_n) = (0, 0);
        for line in CONFIRM.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let mut f = line.split('\t');
            let name = f.next().unwrap();
            let mut n = || f.next().unwrap().parse::<f64>().unwrap();
            let (a, b, c, x, want) = (n(), n(), n(), n(), n());
            let got = if name == "pfaff" {
                pfaff((a, 0.0), (b, 0.0), (c, 0.0), x)
            } else {
                one_minus(a, b, c, x)
            };
            let (v, bound) = got.unwrap();
            // Count the point when the bound promises 1e-13; a looser bound is not a confirmation.
            if bound <= 1e-13 {
                assert!(
                    ((v - want) / want).abs() <= 1e-13,
                    "{line}: {v} bound {bound}"
                );
                if name == "pfaff" {
                    pfaff_n += 1;
                } else {
                    minus_n += 1;
                }
            }
        }
        assert!(pfaff_n >= 30 && minus_n >= 30, "{pfaff_n} {minus_n}");
    }

    #[test]
    fn double_double_division() {
        let q = div((1.0, 0.0), (3.0, 0.0));
        let back = mul(q, (3.0, 0.0));
        assert!((back.0 - 1.0).abs() < 1e-30 && back.1.abs() < 1e-30);
    }
}
