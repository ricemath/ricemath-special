//! The confluent hypergeometric function `M(a, b, x)` (Kummer's function, `1F1`) of real arguments.
//!
//! ```text
//! pub fn hyp1f1(a: f64, b: f64, x: f64) -> Result<f64, Error>
//! pub fn hyp1f1_regularized(a: f64, b: f64, x: f64) -> Result<f64, Error>
//! pub fn ln_hyp1f1(a: f64, b: f64, x: f64) -> Result<(f64, f64), Error>
//! ```
//!
//! All arguments and results are dimensionless. `hyp1f1` is `M(a, b, x)`; `hyp1f1_regularized` is
//! `M(a, b, x) / Gamma(b)`, finite also at `b = 0, -1, -2, ...`; `ln_hyp1f1` is `(ln|M|, sign)` with
//! `sign` equal to `1.0`, `-1.0` or `0.0` (when `M = 0`, then `ln|M| = -inf`).
//!
//! Method (DLMF 13.2.2 and 13.2.39, <https://dlmf.nist.gov/13.2>, read on 2026-12-24):
//! `M(a, b, x) = Sum_s (a)_s x^s / ((b)_s s!)`, summed in double-double arithmetic (two `f64` per
//! number, about 32 digits). For `x < 0` the sum is also made with Kummer's transformation
//! `M(a, b, x) = e^x M(b - a, b, -x)`, and the sum with the smaller loss is used. The series is
//! scaled by a power of two so that its terms stay near 1. The loss is the largest term divided by
//! the magnitude of the sum. When the loss is above `1e14` the call gives the error
//! `NoValue` with a reason that starts with `not supported`. A nonpositive whole `a` (or `b - a`
//! for the transformed sum) stops the series exactly: the sum is the polynomial. The regularized
//! function uses `1 / Gamma(b + n + 1)` as a common factor, with `n = floor(-b)` for `b <= 0`, and
//! the factor `1 / (b)_s` of a term replaced by the product `(b + s) ... (b + n)` for `s <= n`, so
//! the poles of `Gamma` cause no division by zero.
//!
//! Region: `|a| <= 50`, `|x| <= 700`; `1e-3 <= |b| <= 100` and `b` not within `1e-9` of a whole number
//! `<= 0` for `hyp1f1` and `ln_hyp1f1`; `|b| <= 100` for `hyp1f1_regularized`. Other input gives
//! `InvalidInput` for `a`, `b` or `x`.
//!
//! Accuracy: relative `1e-13` where the result is not within `1e-3` relative of a zero (worst error
//! measured: see `docs/expansion/kummer-hypergeometric-rs.md`); `ln_hyp1f1` has an absolute error of
//! at most `1e-13 * max(1, |ln|M||)`. The sub-regions where the call gives `not supported` are
//! in the table of that note.
//!
//! ```
//! use ricemath_special::hyp1f1::hyp1f1;
//! let m = hyp1f1(1.0, 2.0, 1.0).unwrap(); // (e - 1) = 1.7182818284590452
//! assert!((m - 1.718_281_828_459_045_2).abs() < 1e-13);
//! ```

use crate::error::Error;
use crate::uncertain::{Measured, Unavailable, Uncertain, UncertainError};

/// Largest `|a|`.
const A_MAX: f64 = 50.0;
/// Largest `|b|`.
const B_MAX: f64 = 100.0;
/// Largest `|x|`.
const X_MAX: f64 = 700.0;
/// The loss (largest term over sum) above which the sum is not supported.
pub(crate) const LOSS_LIMIT: f64 = 1e14;
/// Most terms of a series.
const MAX_TERMS: usize = 20_000;

/// A number as the unevaluated sum of two `f64` (`hi + lo`, `|lo| <= ulp(hi) / 2`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Dd {
    pub(crate) hi: f64,
    pub(crate) lo: f64,
}

fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

fn quick_two_sum(a: f64, b: f64) -> Dd {
    let s = a + b;
    Dd {
        hi: s,
        lo: b - (s - a),
    }
}

fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    (p, libm::fma(a, b, -p))
}

impl Dd {
    pub(crate) const fn new(v: f64) -> Self {
        Self { hi: v, lo: 0.0 }
    }

    pub(crate) fn add(self, o: Self) -> Self {
        let (s, e) = two_sum(self.hi, o.hi);
        let (t, f) = two_sum(self.lo, o.lo);
        let r = quick_two_sum(s, e + t);
        quick_two_sum(r.hi, r.lo + f)
    }

    pub(crate) fn neg(self) -> Self {
        Self {
            hi: -self.hi,
            lo: -self.lo,
        }
    }

    pub(crate) fn add_f64(self, v: f64) -> Self {
        self.add(Self::new(v))
    }

    pub(crate) fn mul(self, o: Self) -> Self {
        let (p, e) = two_prod(self.hi, o.hi);
        quick_two_sum(p, e + (self.hi * o.lo + self.lo * o.hi))
    }

    pub(crate) fn mul_f64(self, v: f64) -> Self {
        let (p, e) = two_prod(self.hi, v);
        quick_two_sum(p, e + self.lo * v)
    }

    pub(crate) fn div(self, o: Self) -> Self {
        let q1 = self.hi / o.hi;
        let r = self.add(o.mul_f64(q1).neg());
        let q2 = r.hi / o.hi;
        let r = r.add(o.mul_f64(q2).neg());
        let q3 = r.hi / o.hi;
        quick_two_sum(q1, q2).add_f64(q3)
    }
}

/// The result of a scaled sum.
pub(crate) struct Sum {
    /// The sum of the scaled series.
    pub(crate) value: Dd,
    /// The sum is multiplied by `2^k`.
    pub(crate) k: i32,
    /// The sum is also multiplied by `e^x` (Kummer's transformation was used).
    pub(crate) kummer: bool,
    /// Largest term over `|sum|`.
    pub(crate) loss: f64,
    /// The `x` of the call.
    pub(crate) x: f64,
}

/// The scaled series `Sum_s (a)_s x^s / s! * w_s` where `w_s = 1 / (b)_s` for `n = -1` and
/// `w_s = (b + s) ... (b + n)` (empty product 1 for `s > n`) for `n >= 0` (DLMF 13.2.2). `a` is a
/// double-double number. Gives the sum, its loss and the scale, or `None` when it did not stop.
pub(crate) fn scaled_series(a: Dd, b: f64, x: f64, n: i32, k: i32) -> Option<(Dd, f64)> {
    let scale = libm::ldexp(1.0, -k);
    let mut sum = Dd::new(0.0);
    let mut big = 0.0_f64;
    let (mut s, mut t) = (0_i32, Dd::new(scale));
    if n >= 0 {
        // Terms 0 ..= n + 1 from their definition: the factor (b + n) may be zero.
        for s0 in 0..=n + 1 {
            let mut u = Dd::new(scale);
            for j in 0..s0 {
                u = u
                    .mul(a.add_f64(f64::from(j)))
                    .mul_f64(x)
                    .div(Dd::new(f64::from(j + 1)));
            }
            for j in s0..=n {
                u = u.mul(Dd::new(b).add_f64(f64::from(j)));
            }
            big = big.max(u.hi.abs());
            if s0 == n + 1 {
                t = u;
                s = s0;
            } else {
                sum = sum.add(u);
            }
        }
    }
    if n >= 0 && big == 0.0 && t.hi == 0.0 {
        // Every term is exactly zero: the value is exactly 0.
        return Some((Dd::new(0.0), 1.0));
    }
    for _ in 0..MAX_TERMS {
        sum = sum.add(t);
        big = big.max(t.hi.abs());
        let num = a.add_f64(f64::from(s)).mul_f64(x);
        let den = Dd::new(b).add_f64(f64::from(s)).mul_f64(f64::from(s) + 1.0);
        let ratio = num.div(den);
        t = t.mul(ratio);
        s += 1;
        if t.hi == 0.0 {
            return Some((sum, big / sum.hi.abs()));
        }
        let past = f64::from(s) > -a.hi + 1.0 && ratio.hi.abs() < 0.5;
        if past && t.hi.abs() <= 1e-36 * sum.hi.abs() {
            return Some((sum, big / sum.hi.abs()));
        }
    }
    None
}

/// The scaled sum for `M(a, b, x)` (`n = -1`) or its regularized form (`n >= 0`).
pub(crate) fn kummer_sum(a: f64, b: f64, x: f64, n: i32) -> Result<Sum, Error> {
    let mut k = 0_i32;
    while f64::from(k + 1) <= x.abs() * core::f64::consts::LOG2_E {
        k += 1;
    }
    // For x < 0 the direct sum is not scaled: its value may be far below e^|x|.
    let k0 = if x < 0.0 { 0 } else { k };
    let direct = scaled_series(Dd::new(a), b, x, n, k0)
        .filter(|(sum, loss)| sum.hi.is_finite() && loss.is_finite());
    let mut best = direct.map(|(sum, loss)| Sum {
        value: sum,
        k: k0,
        kummer: false,
        loss,
        x,
    });
    if x < 0.0 {
        let a2 = Dd::new(b).add(Dd::new(a).neg());
        if let Some((sum, loss)) =
            scaled_series(a2, b, -x, n, k).filter(|(m, l)| m.hi.is_finite() && l.is_finite())
        {
            if best.as_ref().is_none_or(|d| d.loss > loss) {
                best = Some(Sum {
                    value: sum,
                    k,
                    kummer: true,
                    loss,
                    x,
                });
            }
        }
    }
    match best {
        Some(s) if s.loss <= LOSS_LIMIT => Ok(s),
        _ => Err(Error::NoValue {
            reason: "not supported: the series loses too many digits or does not stop",
        }),
    }
}

fn check_a_x(a: f64, x: f64) -> Result<(), Error> {
    if a.is_nan() || a.abs() > A_MAX {
        return Err(Error::InvalidInput {
            name: "a",
            reason: "must be finite with |a| <= 50",
        });
    }
    if x.is_nan() || x.abs() > X_MAX {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite with |x| <= 700",
        });
    }
    Ok(())
}

fn check_b(b: f64) -> Result<(), Error> {
    if b.is_nan() || b.abs() < 1e-3 || b.abs() > B_MAX {
        return Err(Error::InvalidInput {
            name: "b",
            reason: "must be finite with 1e-3 <= |b| <= 100",
        });
    }
    if b < 0.0 && (b - libm::round(b)).abs() < 1e-9 {
        return Err(Error::InvalidInput {
            name: "b",
            reason: "within 1e-9 of 0, -1, -2, ...: M has a pole",
        });
    }
    Ok(())
}

fn finish(s: &Sum, factor: f64) -> Result<f64, Error> {
    // e^x * 2^k is near 1 (x < 0 and k near |x| / ln 2), so the product does not underflow.
    let scale = if s.kummer {
        libm::ldexp(libm::exp(s.x), s.k)
    } else {
        libm::ldexp(1.0, s.k)
    };
    let r = (s.value.hi + s.value.lo) * factor * scale;
    if r.is_finite() {
        Ok(r)
    } else {
        Err(Error::NoValue {
            reason: "overflow: the result is above the largest f64",
        })
    }
}

/// `M(a, b, x)`, Kummer's confluent hypergeometric function.
///
/// # Usage
///
/// All arguments and the result are dimensionless. Region: `|a| <= 50`, `1e-3 <= |b| <= 100`
/// (`b` not within `1e-9` of `0, -1, -2, ...`), `|x| <= 700`. Relative error `1e-13` where the
/// result is not within `1e-3` relative of a zero.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"a"`, `"b"` or `"x"`: not finite or outside the region (also a pole of `b`).
/// - [`Error::NoValue`]: reason `not supported` where the series loses more than `1e14` in size, or
///   `overflow` when the result is above the largest `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_special::hyp1f1::hyp1f1;
/// let m = hyp1f1(0.5, 1.5, -1.0).unwrap(); // 0.74682413281242703
/// assert!((m - 0.746_824_132_812_427).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`hyp1f1_regularized`]: `M / Gamma(b)`, finite at the poles of `b`.
/// - [`ln_hyp1f1`]: the logarithm and sign, without overflow.
///
/// # References
///
/// Method: `docs/methods/hyp1f1.md#hyp1f1`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 13.2.2, 13.2.39; read through another work; role: formula)
pub fn hyp1f1(a: f64, b: f64, x: f64) -> Result<f64, Error> {
    check_a_x(a, x)?;
    check_b(b)?;
    finish(&kummer_sum(a, b, x, -1)?, 1.0)
}

/// `M(a, b, x) / Gamma(b)`, finite also at `b = 0, -1, -2, ...`.
///
/// # Usage
///
/// Dimensionless. Region: `|a| <= 50`, `|b| <= 100`, `|x| <= 700`. Relative error `1e-13`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"a"`, `"b"` or `"x"`: not finite or outside the region (no pole error).
/// - [`Error::NoValue`]: reason `not supported` or `overflow`, as for [`hyp1f1`].
///
/// # Examples
///
/// ```
/// use ricemath_special::hyp1f1::hyp1f1_regularized;
/// // M(a, 0, x) / Gamma(0) = a x M(a + 1, 2, x); for a = 1, x = 1: M(2, 2, 1) = e.
/// let v = hyp1f1_regularized(1.0, 0.0, 1.0).unwrap();
/// assert!((v - core::f64::consts::E).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`hyp1f1`]: `M` itself.
///
/// # References
///
/// Method: `docs/methods/hyp1f1.md#hyp1f1_regularized`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 13.2.2, 13.2.39; read through another work; role: formula)
pub fn hyp1f1_regularized(a: f64, b: f64, x: f64) -> Result<f64, Error> {
    check_a_x(a, x)?;
    if b.is_nan() || b.abs() > B_MAX {
        return Err(Error::InvalidInput {
            name: "b",
            reason: "must be finite with |b| <= 100",
        });
    }
    let (n, c) = if b > 0.0 {
        (-1, b)
    } else {
        let mut n = 0_i32;
        while f64::from(n + 1) <= -b {
            n += 1;
        }
        (n, b + f64::from(n) + 1.0)
    };
    let sum = kummer_sum(a, b, x, n)?;
    let g = crate::gamma::gamma(c)?;
    finish(&sum, 1.0 / g)
}

/// `(ln|M(a, b, x)|, sign)` with `sign` `1.0`, `-1.0` or `0.0` (then `ln|M| = -inf`).
///
/// # Usage
///
/// Dimensionless. Region as for [`hyp1f1`]. The absolute error of `ln|M|` is at most
/// `1e-13 * max(1, |ln|M||)`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] and [`Error::NoValue`] `not supported`, as for [`hyp1f1`]; there is no
///   overflow error.
///
/// # Examples
///
/// ```
/// use ricemath_special::hyp1f1::ln_hyp1f1;
/// let (l, s) = ln_hyp1f1(1.0, 2.0, 1.0).unwrap();
/// assert!((l - 1.718_281_828_459_045_2_f64.ln()).abs() < 1e-13 && s == 1.0);
/// ```
///
/// # See also
///
/// - [`hyp1f1`]: `M` itself.
///
/// # References
///
/// Method: `docs/methods/hyp1f1.md#ln_hyp1f1`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 13.2.2, 13.2.39; read through another work; role: formula)
pub fn ln_hyp1f1(a: f64, b: f64, x: f64) -> Result<(f64, f64), Error> {
    check_a_x(a, x)?;
    check_b(b)?;
    let s = kummer_sum(a, b, x, -1)?;
    let h = s.value.hi + s.value.lo;
    if h == 0.0 {
        return Ok((f64::NEG_INFINITY, 0.0));
    }
    let ln = libm::log(h.abs())
        + f64::from(s.k) * core::f64::consts::LN_2
        + if s.kummer { s.x } else { 0.0 };
    Ok((ln, if h > 0.0 { 1.0 } else { -1.0 }))
}

/// Largest `|a|` and `|b|` of [`hyperu`].
const U_PARAM_MAX: f64 = 30.0;
/// Largest `x` of [`hyperu`].
const U_X_MAX: f64 = 700.0;
/// The loss (`(|T1| + |T2|) / |U|`) above which the two-term form of `U` is not supported.
const U_LOSS_LIMIT: f64 = 50.0;

fn u_unsupported() -> Error {
    Error::NoValue {
        reason: "not supported: no confirmed method reaches the tolerance here",
    }
}

/// `(-1)^m (b)_m M(-m, b, x)` (DLMF 13.2.7) as the polynomial `Sum_s (-1)^s C(m, s) x^s (b + s) ... (b + m - 1)`
/// in double-double arithmetic. Gives `None` when the loss is above [`LOSS_LIMIT`].
fn u_polynomial(m: u32, b: f64, x: f64) -> Option<f64> {
    if m == 0 {
        return Some(1.0);
    }
    let len = usize::try_from(m).ok()?.checked_add(1)?;
    let mut p = [Dd::new(1.0); 64];
    // The slot of index s holds (b + s) ... (b + m - 1); the top slot is the empty product.
    let (mut acc, mut s) = (Dd::new(1.0), f64::from(m));
    for slot in p.iter_mut().take(len).rev() {
        *slot = acc;
        s -= 1.0;
        acc = acc.mul(Dd::new(b).add_f64(s));
    }
    let (mut sum, mut big) = (Dd::new(0.0), 0.0_f64);
    let (mut xs, mut binom) = (Dd::new(1.0), Dd::new(1.0));
    let (mut s, mut sign) = (0.0_f64, 1.0_f64);
    for ps in p.iter().take(len) {
        let t = ps.mul(xs).mul(binom).mul_f64(sign);
        sum = sum.add(t);
        big = big.max(t.hi.abs());
        xs = xs.mul_f64(x);
        binom = binom.mul_f64(f64::from(m) - s).div(Dd::new(s + 1.0));
        s += 1.0;
        sign = -sign;
    }
    let v = sum.hi + sum.lo;
    if !v.is_finite() || v == 0.0 || big / v.abs() > LOSS_LIMIT {
        return None;
    }
    Some(if m % 2 == 0 { v } else { -v })
}

/// `Some(m)` when `v` is exactly `-m` for a whole number `m >= 0`.
fn neg_whole(v: f64) -> Option<u32> {
    if v > 0.0 || (v - libm::round(v)).abs() != 0.0 {
        return None;
    }
    let mut m = 0_u32;
    while f64::from(m) < -v {
        m += 1;
    }
    Some(m)
}

/// `1 / Gamma(z)` for a double-double `z`. Near a pole (`z` rounds to a whole number `n <= 0`) the
/// reflection of the recurrence `Gamma(1 + e) = e (e - 1) ... (e - k) Gamma(e - k)` with `e = z - n`
/// and `k = -n` gives `1 / Gamma(z) = e (e - 1) ... (e - k) / Gamma(1 + e)`, so that the distance
/// `e` to the pole keeps its digits (the sum `a - b + 1` is exact in double-double).
fn recip_gamma(z: Dd) -> Option<f64> {
    let n = libm::round(z.hi);
    if n > 0.0 {
        return crate::gamma::gamma(z.hi).ok().map(|g| 1.0 / g);
    }
    let e = (z.hi - n) + z.lo;
    let (mut p, mut j) = (1.0, 0.0_f64);
    while j <= -n {
        p *= e - j;
        j += 1.0;
    }
    crate::gamma::gamma(1.0 + e).ok().map(|g| p / g)
}

/// The value of `M(a, b, x)` for `x > 0` with a double-double `a` (the direct sum, scaled by `2^-k`), or
/// `None` where it is not supported. A double-double `a` keeps the distance of `a` to a whole number
/// `<= 0`, on which the tail of the series depends.
fn m_value(a: Dd, b: f64, x: f64) -> Option<f64> {
    let mut k = 0_i32;
    while f64::from(k + 1) <= x * core::f64::consts::LOG2_E {
        k += 1;
    }
    let (sum, loss) = scaled_series(a, b, x, -1, k)?;
    if !sum.hi.is_finite() || !loss.is_finite() || loss > LOSS_LIMIT {
        return None;
    }
    let r = libm::ldexp(sum.hi + sum.lo, k);
    r.is_finite().then_some(r)
}

/// `U(a, b, x)`, Tricomi's confluent hypergeometric function, for `x > 0`.
///
/// # Usage
///
/// All arguments and the result are dimensionless. Region: `0 < x <= 700`, `|a| <= 30`, `|b| <= 30`.
/// Relative error `1e-13` where the result is not within `1e-3` relative of a zero.
///
/// Methods (DLMF 13.2, <https://dlmf.nist.gov/13.2>, read on 2026-12-24): for `a = -m` the polynomial of
/// 13.2.7; for `a - b + 1 = -m` (up to `m = 59`) the same polynomial through 13.2.40; for other `a` and `b` not a whole
/// number, the two-term form 13.2.42 with the series of [`hyp1f1`]. The two terms cancel for large `x`
/// and near a whole number `b`: the call is refused when `(|T1| + |T2|) / |U|` is above 50.
///
/// | Sub-region | a | b | x | Result |
/// |---|---|---|---|---|
/// | P1 | `a = 0, -1, -2, ...` (`m <= 30`) | any | `0 < x < 20`, or `m < 25` | polynomial; supported |
/// | P2 | `a - b + 1 = 0, -1, ...` exactly (`m <= 59`) | any | as P1 | polynomial times `x^(1-b)`; supported |
/// | P3 | P1 or P2 with `m >= 25` | any | `x >= 20` | "not supported" where the loss is above `1e14` |
/// | P4 | `a - b + 1` within `1e-13` of such a number, not equal | any | `x >= 100` | "not supported" |
/// | N1 | other | a whole number | all | "not supported" |
/// | N2 | other | within `0.05` of a whole number | all | "not supported" where the loss is above 50 |
/// | N3 | other | any | `x >= 1` | "not supported" where the loss is above 50 (supported at times to `x = 84`) |
/// | N4 | `a > 1` | any | `x > 0.01` | "not supported" where the loss is above 50 |
/// | G1 | other | other | `x < 1` and (`a <= 1` or `x <= 0.01`) | supported (tolerance reached) |
///
/// In sub-regions N2 to N4 the call refuses only where `(|T1| + |T2|) / |U|` is above 50.
///
/// The measured table with ranges is in `docs/expansion/kummer-hypergeometric-rs.md`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"a"`, `"b"` or `"x"`: not finite or outside the region (`x <= 0` included).
/// - [`Error::NoValue`]: reason `not supported` in the sub-regions N1 to N3 and where `U` is near a zero.
///
/// # Examples
///
/// ```
/// use ricemath_special::hyp1f1::hyperu;
/// let u = hyperu(0.5, 0.5, 1.0).unwrap(); // 0.75787215614131211
/// assert!((u - 0.757_872_156_141_312_1).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`hyp1f1`]: `M`, the other solution of Kummer's equation.
///
/// # References
///
/// Method: `docs/methods/hyp1f1.md#hyperu`. Sources (a locator is written only if it was read):
///
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 13.2.6, 13.2.7, 13.2.40, 13.2.42; read through another work; role: formula)
pub fn hyperu(a: f64, b: f64, x: f64) -> Result<f64, Error> {
    if a.is_nan() || a.abs() > U_PARAM_MAX {
        return Err(Error::InvalidInput {
            name: "a",
            reason: "must be finite with |a| <= 30",
        });
    }
    if b.is_nan() || b.abs() > U_PARAM_MAX {
        return Err(Error::InvalidInput {
            name: "b",
            reason: "must be finite with |b| <= 30",
        });
    }
    if x.is_nan() || x <= 0.0 || x > U_X_MAX {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must satisfy 0 < x <= 700",
        });
    }
    // DLMF 13.2.7: a = -m.
    if let Some(m) = neg_whole(a) {
        return u_polynomial(m, b, x).ok_or_else(u_unsupported);
    }
    // DLMF 13.2.40, then 13.2.7: a - b + 1 = -m.
    let cd = Dd::new(a).add(Dd::new(b).neg()).add_f64(1.0);
    let c = cd.hi;
    if let Some(m) = neg_whole(c).filter(|_| cd.lo == 0.0) {
        let v = u_polynomial(m, 2.0 - b, x).ok_or_else(u_unsupported)?;
        let r = libm::pow(x, 1.0 - b) * v;
        return if r.is_finite() {
            Ok(r)
        } else {
            Err(u_unsupported())
        };
    }
    if (b - libm::round(b)).abs() == 0.0 {
        return Err(u_unsupported());
    }
    // DLMF 13.2.42.
    let g = crate::gamma::gamma;
    let c1 =
        g(1.0 - b).map_err(|_| u_unsupported())? * recip_gamma(cd).ok_or_else(u_unsupported)?;
    let c2 = g(b - 1.0).map_err(|_| u_unsupported())?
        * recip_gamma(Dd::new(a)).ok_or_else(u_unsupported)?;
    let m1 = m_value(Dd::new(a), b, x).ok_or_else(u_unsupported)?;
    let m2 = m_value(cd, 2.0 - b, x).ok_or_else(u_unsupported)?;
    let t1 = c1 * m1;
    let t2 = c2 * libm::pow(x, 1.0 - b) * m2;
    let u = t1 + t2;
    if !u.is_finite() || u == 0.0 || (t1.abs() + t2.abs()) / u.abs() > U_LOSS_LIMIT {
        return Err(u_unsupported());
    }
    Ok(u)
}

// Part 3: uncertainty forms (in `x` only) and `f32` forms.

const NOT_SUPPORTED_DERIV: Unavailable = Unavailable {
    reason: "not supported: the derivative needs a value outside the supported region",
};

fn check_sd(s: f64) -> Result<(), UncertainError> {
    if s >= 0.0 && s.is_finite() {
        Ok(())
    } else {
        Err(UncertainError::BadStdDev { input: "x" })
    }
}

/// [`hyp1f1`] for a measured `x`: the value and its first-order standard deviation.
///
/// # Usage
///
/// `a` and `b` are exact numbers (no unit); `x` is a [`Measured`] number. The value has the bits of
/// [`hyp1f1`]. The standard deviation is `|g| * std_dev` with `g = dM/dx = (a/b) M(a + 1, b + 1, x)`
/// (term-by-term derivative of DLMF 13.2.2, confirmed by `tools/oracle/gen_kummer_forms.py`). Tolerance: the value
/// as [`hyp1f1`]; the standard deviation is relative `1e-12` of the reference first-order value.
///
/// # Examples
///
/// ```
/// use ricemath_special::hyp1f1::hyp1f1_u;
/// use ricemath_special::uncertain::Measured;
/// let r = hyp1f1_u(1.0, 2.0, Measured::new(1.0, 0.01).unwrap()).unwrap();
/// // M(1, 2, x) = (e^x - 1) / x, dM/dx = 0.5 M(2, 3, 1) = 1
/// assert!((r.std_dev - 0.01).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`hyp1f1`]: the plain call.
/// - [`hyp1f1_f32`]: the `f32` form.
///
/// # Errors
///
/// - `BadStdDev` when `std_dev` is negative or not finite.
/// - `Plain(error)`: the error of [`hyp1f1`].
/// - `Unavailable` with the reason `not supported`: `M(a + 1, b + 1, x)` is outside the region or not
///   supported (for example `a = 50`), or the slope is not finite.
///
/// # References
///
/// Same method and sources as [`hyp1f1`]; method: `docs/methods/hyp1f1.md#hyp1f1`.
pub fn hyp1f1_u(a: f64, b: f64, x: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    check_sd(x.std_dev())?;
    let v = hyp1f1(a, b, x.value()).map_err(UncertainError::Plain)?;
    if x.std_dev() == 0.0 {
        return Ok(Uncertain {
            value: v,
            std_dev: 0.0,
            warning: None,
        });
    }
    let m1 = hyp1f1(a + 1.0, b + 1.0, x.value())
        .map_err(|_| UncertainError::Unavailable(NOT_SUPPORTED_DERIV))?;
    let sd = (a / b * m1).abs() * x.std_dev();
    if !sd.is_finite() {
        return Err(UncertainError::Unavailable(NOT_SUPPORTED_DERIV));
    }
    Ok(Uncertain {
        value: v,
        std_dev: sd,
        warning: None,
    })
}

/// [`hyperu`] for a measured `x`: the value and its first-order standard deviation.
///
/// # Usage
///
/// `a` and `b` are exact numbers (no unit); `x > 0` is a [`Measured`] number. The standard deviation is
/// `|a| * |U(a + 1, b + 1, x)| * std_dev` (`dU/dx = -a U(a + 1, b + 1, x)`, confirmed at 20 points or more
/// by `tools/oracle/gen_kummer_forms.py`). Tolerance as [`hyp1f1_u`].
///
/// # Examples
///
/// ```
/// use ricemath_special::hyp1f1::hyperu_u;
/// use ricemath_special::uncertain::Measured;
/// let r = hyperu_u(0.0, 0.5, Measured::new(1.0, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value, 1.0); // U(0, b, x) = 1
/// assert_eq!(r.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - [`hyperu`]: the plain call.
///
/// # Errors
///
/// As [`hyp1f1_u`]; `Unavailable` also when `a + 1` or `b + 1` is above 30 or `U(a + 1, b + 1, x)` is
/// "not supported".
///
/// # References
///
/// Same method and sources as [`hyperu`]; method: `docs/methods/hyp1f1.md#hyperu`.
pub fn hyperu_u(a: f64, b: f64, x: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    check_sd(x.std_dev())?;
    let v = hyperu(a, b, x.value()).map_err(UncertainError::Plain)?;
    if x.std_dev() == 0.0 || a == 0.0 {
        return Ok(Uncertain {
            value: v,
            std_dev: 0.0,
            warning: None,
        });
    }
    let u1 = hyperu(a + 1.0, b + 1.0, x.value())
        .map_err(|_| UncertainError::Unavailable(NOT_SUPPORTED_DERIV))?;
    let sd = (a * u1).abs() * x.std_dev();
    if !sd.is_finite() {
        return Err(UncertainError::Unavailable(NOT_SUPPORTED_DERIV));
    }
    Ok(Uncertain {
        value: v,
        std_dev: sd,
        warning: None,
    })
}

fn to32(v: f64) -> Result<f32, Error> {
    let r = <f32 as crate::Float>::from_f64(v);
    if r.is_finite() {
        Ok(r)
    } else {
        Err(Error::NoValue {
            reason: "overflow: the result is above the largest f32",
        })
    }
}

/// [`hyp1f1`] for `f32` arguments. The sum is made in `f64` and rounded once to `f32`.
///
/// # Usage
///
/// Same units and region as [`hyp1f1`]. Tolerance: relative `1e-6` (one `f32` rounding) where the result is
/// not within `1e-3` relative of a zero.
///
/// # Examples
///
/// ```
/// use ricemath_special::hyp1f1::hyp1f1_f32;
/// let m = hyp1f1_f32(1.0, 2.0, 1.0).unwrap();
/// assert!((m - 1.718_281_8).abs() < 1e-6);
/// ```
///
/// # See also
///
/// [`hyp1f1`].
///
/// # Errors
///
/// The errors of [`hyp1f1`]; `NoValue` `overflow` when the result is above the largest `f32`.
///
/// # References
///
/// Same method and sources as [`hyp1f1`]; method: `docs/methods/hyp1f1.md#hyp1f1`.
pub fn hyp1f1_f32(a: f32, b: f32, x: f32) -> Result<f32, Error> {
    to32(hyp1f1(f64::from(a), f64::from(b), f64::from(x))?)
}

/// [`hyp1f1_regularized`] for `f32` arguments (calculated in `f64`, rounded once).
///
/// # Usage
///
/// Same units and region as [`hyp1f1_regularized`]. Tolerance: relative `1e-6` away from zeros.
///
/// # Examples
///
/// ```
/// use ricemath_special::hyp1f1::hyp1f1_regularized_f32;
/// let m = hyp1f1_regularized_f32(1.0, 0.0, 1.0).unwrap();
/// assert!((m - core::f32::consts::E).abs() < 1e-5);
/// ```
///
/// # See also
///
/// [`hyp1f1_regularized`].
///
/// # Errors
///
/// As [`hyp1f1_f32`].
///
/// # References
///
/// Same method and sources as [`hyp1f1_regularized`]; method: `docs/methods/hyp1f1.md#hyp1f1_regularized`.
pub fn hyp1f1_regularized_f32(a: f32, b: f32, x: f32) -> Result<f32, Error> {
    to32(hyp1f1_regularized(
        f64::from(a),
        f64::from(b),
        f64::from(x),
    )?)
}

/// [`ln_hyp1f1`] for `f32` arguments: `(ln|M|, sign)` (calculated in `f64`, rounded once).
///
/// # Usage
///
/// Same units and region as [`ln_hyp1f1`]. Tolerance: absolute `1e-6 * max(1, |ln|M||)`.
///
/// # Examples
///
/// ```
/// use ricemath_special::hyp1f1::ln_hyp1f1_f32;
/// let (l, s) = ln_hyp1f1_f32(1.0, 2.0, 1.0).unwrap();
/// assert!((l - 0.541_324_85).abs() < 1e-6 && s == 1.0);
/// ```
///
/// # See also
///
/// [`ln_hyp1f1`].
///
/// # Errors
///
/// The errors of [`ln_hyp1f1`].
///
/// # References
///
/// Same method and sources as [`ln_hyp1f1`]; method: `docs/methods/hyp1f1.md#ln_hyp1f1`.
pub fn ln_hyp1f1_f32(a: f32, b: f32, x: f32) -> Result<(f32, f32), Error> {
    let (l, s) = ln_hyp1f1(f64::from(a), f64::from(b), f64::from(x))?;
    Ok((
        <f32 as crate::Float>::from_f64(l),
        <f32 as crate::Float>::from_f64(s),
    ))
}

/// [`hyperu`] for `f32` arguments (calculated in `f64`, rounded once).
///
/// # Usage
///
/// Same units and region as [`hyperu`]. Tolerance: relative `1e-6` away from zeros.
///
/// # Examples
///
/// ```
/// use ricemath_special::hyp1f1::hyperu_f32;
/// let u = hyperu_f32(0.5, 0.5, 1.0).unwrap();
/// assert!((u - 0.757_872_16).abs() < 1e-6);
/// ```
///
/// # See also
///
/// [`hyperu`].
///
/// # Errors
///
/// The errors of [`hyperu`]; `overflow` as [`hyp1f1_f32`].
///
/// # References
///
/// Same method and sources as [`hyperu`]; method: `docs/methods/hyp1f1.md#hyperu`.
pub fn hyperu_f32(a: f32, b: f32, x: f32) -> Result<f32, Error> {
    to32(hyperu(f64::from(a), f64::from(b), f64::from(x))?)
}

#[rustfmt::skip]
#[path = "generated/hyp1f1.rs"]
mod forms;
pub use forms::*;

/// [`hyp1f1_regularized`] for a measured `x`, with exact `a` and `b`.
///
/// # Usage
/// First-order propagation with the slope of the function in `x` by central difference
/// (`numeric_slope`); the value is that of [`hyp1f1_regularized`], bit for bit.
///
/// # Errors
/// - `Plain(error)`: the error of [`hyp1f1_regularized`].
/// - `Unavailable`: there is no finite single slope.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let x = Measured::new(0.8_f64, 0.0016).unwrap();
/// let r = ricemath_special::hyp1f1::hyp1f1_regularized_u(1.5, 2.5, x).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`hyp1f1_regularized`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#hyp1f1_regularized_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn hyp1f1_regularized_u(
    a: f64,
    b: f64,
    x: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let value = hyp1f1_regularized(a, b, x.value()).map_err(UncertainError::Plain)?;
    let (spread, warning) = crate::numeric_slope::std_devs(
        |[v]: &[f64; 1]| hyp1f1_regularized(a, b, *v).ok().map(|r| [r]),
        &["x"],
        &[x.value()],
        &[x.std_dev()],
    )?;
    Ok(Uncertain {
        value,
        std_dev: spread[0],
        warning,
    })
}
