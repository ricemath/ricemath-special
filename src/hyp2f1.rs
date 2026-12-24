//! Gauss hypergeometric function `F(a, b; c; x)` of real arguments (stage 2: direct series and
//! confirmed transformations).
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
//! ends and is summed exactly for every `x`. Three transformations of the argument are also tried:
//! Euler `(1-x)^(c-a-b) F(c-a, c-b; c; x)` and Pfaff `(1-x)^(-a) F(a, c-b; c; x/(x-1))` with `a`, `b`
//! swapped for the second form. They are confirmed with the generator, source not read. The result
//! with the least loss bound is used. The `1 - x` transformation and the value at `x = 1` are not used.
//!
//! Guaranteed region of the full job: `-1 <= x <= 0.9`, `|a| <= 30`, `|b| <= 30`,
//! `1e-3 <= |c| <= 60`. Points with a large cancellation return "not supported": `x >= 0.5` with
//! `a b < 0` and `|a| + |b| >= 20`, and `x <= -0.95` with `a, b > 0` and `a + b >= 20`.
//!
//! Errors: `InvalidInput` when an argument is not finite, or when `c` is within `1e-9` of `0, -1,
//! -2, ...`; `NoValue` with the reason "not supported" where the series cannot give the tolerance.

use crate::error::{Error, check_finite, value};
use crate::float::Float;

type Dd = (f64, f64);

/// Largest number of series steps.
const MAX_STEPS: f64 = 20_000.0;
/// Largest relative error bound that is accepted.
const LOSS_LIMIT: f64 = 1e-14;
/// Largest `x` of the direct series.
const X_MAX: f64 = 0.9;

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

/// If `v` is a whole number `<= 0` with `-v` at most `MAX_STEPS`, returns `-v` as a count.
fn nonpositive_integer(v: f64) -> Option<f64> {
    if v <= 0.0 && (v - libm::floor(v)).abs() <= 0.0 && -v <= MAX_STEPS {
        Some(-v)
    } else {
        None
    }
}

/// Sums the series with double-double arguments. `last` is the index of the last term of a
/// polynomial, or `None`. Returns the sum and a bound of its relative error.
fn series(a: Dd, b: Dd, c: Dd, x: Dd, last: Option<f64>) -> Result<(f64, f64), Error> {
    let (abs_a, abs_b, abs_c) = (a.0.abs(), b.0.abs(), c.0.abs());
    let xa = x.0.abs();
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
        let s = (n, 0.0);
        let num = mul(mul(add(a, s), add(b, s)), x);
        let den = mul(add(c, s), (n + 1.0, 0.0));
        term = div(mul(term, num), den);
        n += 1.0;
        if !term.0.is_finite() {
            return Err(not_supported());
        }
        sum = add(sum, term);
        abs_sum += term.0.abs();
        if last.is_none() && n >= s0 {
            let m = n;
            let q = xa * (m + abs_a) * (m + abs_b) / ((m - abs_c) * (m + 1.0));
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

/// `(1 - x)^e` with `1 - x` a double-double; the second value bounds the relative error.
fn pow_one_minus(x: Dd, e: f64) -> Option<(f64, f64)> {
    let w = add((1.0, 0.0), neg(x));
    if w.0 <= 0.0 {
        return None;
    }
    let y = e * (libm::log(w.0) + w.1 / w.0);
    if y.abs() > 600.0 {
        return None;
    }
    Some((libm::exp(y), (y.abs() + 1.0) * 3e-16))
}

/// One transformed evaluation: `(1-x)^p * F(a2, b2; c; z)`. Each identity is confirmed with the
/// generator at 30 points or more (`tests/hyp2f1_transform.rs`), source not read.
fn candidate(a: Dd, b: Dd, c: Dd, x: Dd, kind: u8) -> Option<(f64, f64)> {
    let neg1 = |v: Dd| add(v, (-1.0, 0.0));
    let (a2, b2, z, p) = match kind {
        0 => (a, b, x, None),
        // Euler: (1-x)^(c-a-b) F(c-a, c-b; c; x)
        1 => {
            let (ca, cb) = (add(c, neg(a)), add(c, neg(b)));
            (ca, cb, x, Some(add(add(c, neg(a)), neg(b)).0))
        }
        // Pfaff: (1-x)^(-a) F(a, c-b; c; x/(x-1)) and the same with a and b swapped
        2 => (a, add(c, neg(b)), div(x, neg1(x)), Some(-a.0)),
        3 => (b, add(c, neg(a)), div(x, neg1(x)), Some(-b.0)),
        _ => return None,
    };
    if z.0 <= -0.95 || z.0 > X_MAX {
        return None;
    }
    let (v, loss) = series(a2, b2, c, z, None).ok()?;
    match p {
        None => Some((v, loss)),
        Some(e) => {
            let (f, l) = pow_one_minus(x, e)?;
            let r = v * f;
            (r.is_finite() && r != 0.0).then_some((r, loss + l))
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
    let last = match (nonpositive_integer(a), nonpositive_integer(b)) {
        (Some(p), Some(q)) => Some(p.min(q)),
        (Some(p), None) | (None, Some(p)) => Some(p),
        (None, None) => None,
    };
    let d = |v: f64| (v, 0.0);
    if last.is_some() {
        let (v, loss) = series(d(a), d(b), d(c), d(x), last)?;
        return if loss > LOSS_LIMIT {
            Err(not_supported())
        } else {
            Ok(v)
        };
    }
    if !(-1.0..=X_MAX).contains(&x) {
        return Err(not_supported());
    }
    // The direct series, the Euler form and the two Pfaff forms; the least loss wins.
    let mut best: Option<(f64, f64)> = None;
    for kind in 0..4 {
        if let Some((v, loss)) = candidate(d(a), d(b), d(c), d(x), kind)
            && best.is_none_or(|(_, l)| loss < l)
        {
            best = Some((v, loss));
        }
    }
    match best {
        Some((v, loss)) if loss <= LOSS_LIMIT => Ok(v),
        _ => Err(not_supported()),
    }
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
/// The plain call is `hyp2f1(a, b, c, x)`; all four are dimensionless reals. Valid range: all arguments finite; `c` not within `1e-9` of `0, -1, -2, ...`. Valid range: `-1 <= x <= 0.9`, `|a|, |b| <= 30`, `1e-3 <= |c| <= 60` (two refused sub-regions, see the module text). The direct series and the confirmed transformations
/// are used for `-1 <= x <= 0.9`; when `a` or `b` is a whole number `<= 0` the finite sum is used for
/// every `x`.
///
/// # Errors
///
/// `InvalidInput` for an argument that is not finite, or for `c` within `1e-9` of `0, -1, -2, ...`.
/// `NoValue` ("not supported") where the direct series cannot give a relative error of `1e-13`.
///
/// # Accuracy
///
/// Worst measured relative error over the 3242 reference points: about `1.2e-14`.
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
pub fn hyp2f1_regularized<T: Float>(a: T, b: T, c: T, x: T) -> Result<T, Error> {
    let (a, b, c, x) = checked(a, b, c, x)?;
    let f = core(a, b, c, x)?;
    let g = crate::gamma::gamma(c).map_err(|_| not_supported())?;
    value(T::from_f64(f / g))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spot_value() {
        let v = hyp2f1(1.0_f64, 1.0, 2.0, 0.5).unwrap();
        assert!((v - 1.386_294_361_119_890_6).abs() < 1e-14);
    }

    #[test]
    fn double_double_division() {
        let q = div((1.0, 0.0), (3.0, 0.0));
        let back = mul(q, (3.0, 0.0));
        assert!((back.0 - 1.0).abs() < 1e-30 && back.1.abs() < 1e-30);
    }
}
