//! Airy functions `Ai` and `Bi` of real argument, their derivatives, the exponentially scaled forms
//! for `x >= 0`, one call that gives all four values, and the zeros of `Ai`, `Ai'`, `Bi` and `Bi'`.
//!
//! Method (written from the definition `y'' = x y`; no library code was read):
//!
//! ```text
//! |x| <= 9     the Maclaurin series of the two solutions f (f(0)=1, f'(0)=0) and g (g(0)=0, g'(0)=1),
//!              from the recurrence a(n+3) = a(n) / ((n+3)(n+2)); Ai = c1 f - c2 g and
//!              Bi = sqrt(3) (c1 f + c2 g), c1 = Ai(0), c2 = -Ai'(0); summed in double-double
//! x > 9        the asymptotic series in 1/zeta, zeta = 2/3 x^(3/2): Ai ~ exp(-zeta) S_alt, Bi ~ exp(zeta) S_pos
//! x < -9       the oscillating asymptotic series: P and Q (the even and odd terms) with the angle
//!              zeta - pi/4, applied from a double-double zeta
//! zeros        a first guess from the leading term of the oscillating series, then Newton's method
//!              (Ai'' = x Ai gives the derivative of each function that is solved)
//! ```
//!
//! The constants `Ai(0)`, `-Ai'(0)` and the low part of pi are in `src/airy_consts.rs`,
//! written by `tools/oracle/gen_airy.py`. The work is done in `f64`; the result is rounded to the type.
//! For `x < 0` the functions oscillate: near a zero only the absolute error is small (about
//! `(64 + zeta) eps` times the amplitude `|x|^(-1/4) / sqrt(pi)`); elsewhere the relative error is small.
//! For `x > 0` the relative error is about `(64 + zeta) eps`. `Ai` and its derivative underflow to 0 for large `x`
//! (use the scaled form); `Bi` and its derivative overflow for `x` above about 104 (`NoValue`).
//! Citation: the definition, the series and the asymptotic series as the handbooks give them
//! (`read: none`, `locator: missing`).

use crate::airy_consts::{AI0, AIP0_NEG, PI_LOW};
use crate::error::{Error, check_finite, check_non_negative, value};
use crate::float::Float;

/// Largest number of zeros of one call.
pub const MAX_ZEROS: usize = 100_000;
/// Largest `|x|` of the power series.
const SWITCH: f64 = 9.0;

type Dd = (f64, f64);

fn quick(a: f64, b: f64) -> Dd {
    let s = a + b;
    (s, b - (s - a))
}
fn two_sum(a: f64, b: f64) -> Dd {
    let s = a + b;
    let v = s - a;
    (s, (a - (s - v)) + (b - v))
}
fn two_prod(a: f64, b: f64) -> Dd {
    let split = |x: f64| {
        let c = 134_217_729.0 * x;
        let hi = c - (c - x);
        (hi, x - hi)
    };
    let p = a * b;
    let (ah, al) = split(a);
    let (bh, bl) = split(b);
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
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
fn div(a: Dd, d: f64) -> Dd {
    let q1 = a.0 / d;
    let (p, e) = two_prod(q1, d);
    quick(q1, (((a.0 - p) - e) + a.1) / d)
}
fn neg(a: Dd) -> Dd {
    (-a.0, -a.1)
}
fn val(a: Dd) -> f64 {
    a.0 + a.1
}

/// The four values `(Ai, Ai', Bi, Bi')` in `f64`.
#[derive(Clone, Copy)]
struct Quad {
    ai: f64,
    aip: f64,
    bi: f64,
    bip: f64,
}

/// Maclaurin series `(f, g, f', g')` of the two basic solutions.
fn series(x: f64) -> [Dd; 4] {
    let x2 = two_prod(x, x);
    let x3 = mul(x2, (x, 0.0));
    let first = div(x2, 2.0);
    let mut term: [Dd; 4] = [(1.0, 0.0), (x, 0.0), first, (1.0, 0.0)];
    let mut sum: [Dd; 4] = [(1.0, 0.0), (x, 0.0), first, (1.0, 0.0)];
    let mut big = [1.0, x.abs(), first.0.abs(), 1.0];
    for k in 1..400_u32 {
        let kf = f64::from(k);
        let divisors = [
            (3.0 * kf - 1.0) * (3.0 * kf),
            (3.0 * kf) * (3.0 * kf + 1.0),
            if k > 1 {
                3.0 * (kf - 1.0) * (3.0 * kf - 1.0)
            } else {
                0.0
            },
            (3.0 * kf - 2.0) * (3.0 * kf),
        ];
        let mut done = k > 2;
        for (((t, s), b), d) in term
            .iter_mut()
            .zip(sum.iter_mut())
            .zip(big.iter_mut())
            .zip(divisors)
        {
            if d == 0.0 {
                continue; // the first term of f' is already in the sum
            }
            *t = div(mul(*t, x3), d);
            *s = add(*s, *t);
            *b = b.max(t.0.abs());
            done &= t.0.abs() <= 1e-34 * *b;
        }
        if done && 3.0 * kf > x.abs() * 1.5 {
            break;
        }
    }
    sum
}

/// `(Ai, Ai', Bi, Bi')` from the series, `|x| <= 9`.
fn small(x: f64) -> Quad {
    let [f, g, fp, gp] = series(x);
    let (c1, c2) = (AI0, AIP0_NEG);
    let s3 = libm::sqrt(3.0);
    Quad {
        ai: val(add(mul(c1, f), neg(mul(c2, g)))),
        aip: val(add(mul(c1, fp), neg(mul(c2, gp)))),
        bi: s3 * val(add(mul(c1, f), mul(c2, g))),
        bip: s3 * val(add(mul(c1, fp), mul(c2, gp))),
    }
}

/// `zeta = 2/3 z^(3/2)` in double-double, `z >= 0`.
fn zeta_dd(z: f64) -> Dd {
    let s = libm::sqrt(z);
    if z > 1e30 || z == 0.0 {
        return (2.0 * z * s / 3.0, 0.0);
    }
    let (p, e) = two_prod(s, s);
    let lo = ((z - p) - e) / (2.0 * s);
    let zs = mul((z, 0.0), (s, lo));
    div((2.0 * zs.0, 2.0 * zs.1), 3.0)
}

/// Sums of the asymptotic series (the terms `u_k / zeta^k` and `v_k / zeta^k`).
struct Asym {
    alt_u: f64,
    alt_v: f64,
    pos_u: f64,
    pos_v: f64,
    pu: f64,
    qu: f64,
    pv: f64,
    qv: f64,
}

fn asym(zeta: f64) -> Asym {
    let mut a = Asym {
        alt_u: 1.0,
        alt_v: 1.0,
        pos_u: 1.0,
        pos_v: 1.0,
        pu: 1.0,
        qu: 0.0,
        pv: 1.0,
        qv: 0.0,
    };
    let mut t = 1.0_f64;
    for k in 1..200_u32 {
        let kf = f64::from(k);
        let next = t * (6.0 * kf - 5.0) * (6.0 * kf - 3.0) * (6.0 * kf - 1.0)
            / (216.0 * kf * (2.0 * kf - 1.0) * zeta);
        if next > t {
            break;
        }
        t = next;
        let tv = -(6.0 * kf + 1.0) / (6.0 * kf - 1.0) * t;
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        a.alt_u += s * t;
        a.alt_v += s * tv;
        a.pos_u += t;
        a.pos_v += tv;
        // Even terms go to P with the sign (-1)^(k/2); odd terms to Q with (-1)^((k-1)/2).
        let m = k / 2;
        let sg = if m % 2 == 0 { 1.0 } else { -1.0 };
        if k % 2 == 0 {
            a.pu += sg * t;
            a.pv += sg * tv;
        } else {
            a.qu += sg * t;
            a.qv += sg * tv;
        }
        if t <= 1e-20 * a.pos_u.abs() {
            break;
        }
    }
    a
}

/// `exp(sign * zeta / 2)` from a double-double zeta (the caller uses it twice).
fn half_exp(zeta: Dd, sign: f64) -> f64 {
    libm::exp(sign * 0.5 * zeta.0) * (1.0 + sign * 0.5 * zeta.1)
}

/// The four values; `scaled` (only for `x >= 0`) gives `exp(zeta) Ai`, `exp(zeta) Ai'`,
/// `exp(-zeta) Bi`, `exp(-zeta) Bi'`.
fn quad(x: f64, scaled: bool) -> Quad {
    if x.abs() <= SWITCH {
        let mut q = small(x);
        if scaled {
            let z = zeta_dd(x);
            let (hm, hp) = (half_exp(z, -1.0), half_exp(z, 1.0));
            q.ai *= hp * hp;
            q.aip *= hp * hp;
            q.bi *= hm * hm;
            q.bip *= hm * hm;
        }
        return q;
    }
    let z = x.abs();
    let zd = zeta_dd(z);
    let a = asym(zd.0);
    let q4 = libm::sqrt(libm::sqrt(z));
    let sqrt_pi = libm::sqrt(core::f64::consts::PI);
    let (pref, dpref) = (1.0 / (sqrt_pi * q4), q4 / sqrt_pi);
    if x > 0.0 {
        let (ai, aip) = (0.5 * pref * a.alt_u, -0.5 * dpref * a.alt_v);
        let (bi, bip) = (pref * a.pos_u, dpref * a.pos_v);
        if scaled {
            return Quad { ai, aip, bi, bip };
        }
        let (hm, hp) = (half_exp(zd, -1.0), half_exp(zd, 1.0));
        return Quad {
            ai: ai * hm * hm,
            aip: aip * hm * hm,
            bi: bi * hp * hp,
            bip: bip * hp * hp,
        };
    }
    // angle theta = zeta - pi/4 with the low parts
    let (th, te) = two_sum(zd.0, -core::f64::consts::FRAC_PI_4);
    let lo = te + zd.1 - 0.25 * PI_LOW;
    let (s0, c0) = (libm::sin(th), libm::cos(th));
    let h = 0.5 * lo * lo;
    let (s, c) = (s0 + lo * c0 - h * s0, c0 - lo * s0 - h * c0);
    Quad {
        ai: pref * (c * a.pu + s * a.qu),
        aip: dpref * (s * a.pv - c * a.qv),
        bi: pref * (-s * a.pu + c * a.qu),
        bip: dpref * (c * a.pv + s * a.qv),
    }
}

fn finish<T: Float>(v: f64) -> Result<T, Error> {
    value(T::from_f64(v))
}

fn run<T: Float>(x: T, scaled: bool) -> Result<Quad, Error> {
    if scaled {
        check_non_negative("x", x)?;
    } else {
        check_finite("x", x)?;
    }
    Ok(quad(x.to_f64(), scaled))
}

/// `Ai(x)`, the Airy function of the first kind.
///
/// # Usage
///
/// The plain call is `airy_ai(x)` with a dimensionless real `x`. Valid range: finite `x`. For `x > 0` the
/// value falls like `exp(-2/3 x^(3/2))` and underflows to 0 above about `x = 105` (the scaled form
/// [`airy_aie`] does not). For `x < 0` it oscillates; near a zero only the absolute error is small.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x`.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::airy::airy_ai(1.0_f64).unwrap();
/// assert!((y - 0.135_292_416_312_881_41).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`airy_aip`]: the derivative `Ai'(x)`.
/// - [`airy`]: all four values in one call.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_ai`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_ai<T: Float>(x: T) -> Result<T, Error> {
    finish(run(x, false)?.ai)
}

/// `Ai'(x)`, the derivative of the Airy function `Ai`.
///
/// # Usage
///
/// The plain call is `airy_aip(x)` with a dimensionless real `x`. Valid range: finite `x`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x`.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::airy::airy_aip(1.0_f64).unwrap();
/// assert!((y + 0.159_147_441_296_793_2).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`airy_ai`]: the function itself.
/// - [`airy`]: all four values in one call.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_aip`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_aip<T: Float>(x: T) -> Result<T, Error> {
    finish(run(x, false)?.aip)
}

/// `Bi(x)`, the Airy function of the second kind.
///
/// # Usage
///
/// The plain call is `airy_bi(x)` with a dimensionless real `x`. Valid range: finite `x`. For `x > 0` the value
/// grows like `exp(2/3 x^(3/2))`; above about `x = 104` it does not fit in `f64` (use [`airy_bie`]).
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x`; [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::airy::airy_bi(1.0_f64).unwrap();
/// assert!((y - 1.207_423_594_952_871_3).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`airy_bip`]: the derivative `Bi'(x)`.
/// - [`airy`]: all four values in one call.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_bi`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_bi<T: Float>(x: T) -> Result<T, Error> {
    finish(run(x, false)?.bi)
}

/// `Bi'(x)`, the derivative of the Airy function `Bi`.
///
/// # Usage
///
/// The plain call is `airy_bip(x)` with a dimensionless real `x`. Valid range: finite `x`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x`; [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::airy::airy_bip(1.0_f64).unwrap();
/// assert!((y - 0.932_435_933_392_775_6).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`airy_bi`]: the function itself.
/// - [`airy`]: all four values in one call.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_bip`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_bip<T: Float>(x: T) -> Result<T, Error> {
    finish(run(x, false)?.bip)
}

/// `exp(2/3 x^(3/2)) Ai(x)`, the scaled `Ai` for `x >= 0`.
///
/// # Usage
///
/// The plain call is `airy_aie(x)` with a dimensionless real `x >= 0`. Valid range: finite `x >= 0`. The scaled
/// value stays near `1 / (2 sqrt(pi) x^(1/4))` for large `x`, so it does not underflow.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `x` is negative or not finite.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::airy::airy_aie(2.0_f64).unwrap();
/// assert!((y - 0.230_164_918_652_511_6).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`airy_ai`]: the unscaled function.
/// - [`airy_aipe`]: the scaled derivative.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_aie`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_aie<T: Float>(x: T) -> Result<T, Error> {
    finish(run(x, true)?.ai)
}

/// `exp(2/3 x^(3/2)) Ai'(x)`, the scaled derivative of `Ai` for `x >= 0`.
///
/// # Usage
///
/// The plain call is `airy_aipe(x)` with a dimensionless real `x >= 0`. Valid range: finite `x >= 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `x` is negative or not finite.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::airy::airy_aipe(0.0_f64).unwrap();
/// assert!((y + 0.258_819_403_792_806_8).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`airy_aie`]: the scaled function.
/// - [`airy_aip`]: the unscaled derivative.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_aipe`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_aipe<T: Float>(x: T) -> Result<T, Error> {
    finish(run(x, true)?.aip)
}

/// `exp(-2/3 x^(3/2)) Bi(x)`, the scaled `Bi` for `x >= 0`.
///
/// # Usage
///
/// The plain call is `airy_bie(x)` with a dimensionless real `x >= 0`. Valid range: finite `x >= 0`. The scaled
/// value stays near `1 / (sqrt(pi) x^(1/4))` for large `x`, so it does not overflow.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `x` is negative or not finite.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::airy::airy_bie(2.0_f64).unwrap();
/// assert!((y - 0.500_437_254_304_095).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`airy_bi`]: the unscaled function.
/// - [`airy_bipe`]: the scaled derivative.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_bie`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_bie<T: Float>(x: T) -> Result<T, Error> {
    finish(run(x, true)?.bi)
}

/// `exp(-2/3 x^(3/2)) Bi'(x)`, the scaled derivative of `Bi` for `x >= 0`.
///
/// # Usage
///
/// The plain call is `airy_bipe(x)` with a dimensionless real `x >= 0`. Valid range: finite `x >= 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `x` is negative or not finite.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::airy::airy_bipe(0.0_f64).unwrap();
/// assert!((y - 0.448_288_357_353_826_4).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`airy_bie`]: the scaled function.
/// - [`airy_bip`]: the unscaled derivative.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_bipe`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_bipe<T: Float>(x: T) -> Result<T, Error> {
    finish(run(x, true)?.bip)
}

/// All four values `(Ai(x), Ai'(x), Bi(x), Bi'(x))` in one call.
///
/// # Usage
///
/// The plain call is `airy(x)` with a dimensionless real `x`. Valid range: finite `x`. It costs one evaluation
/// instead of four.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x`; [`Error::NoValue`] when `Bi` or `Bi'` does not fit in the type.
///
/// # Examples
///
/// ```
/// let (ai, aip, bi, bip) = ricemath_special::airy::airy(1.0_f64).unwrap();
/// // The Wronskian: Ai Bi' - Ai' Bi = 1/pi.
/// assert!((ai * bip - aip * bi - 1.0 / core::f64::consts::PI).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`airy_scaled`]: the same four values, scaled, for `x >= 0`.
/// - [`airy_ai`]: one value.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy<T: Float>(x: T) -> Result<(T, T, T, T), Error> {
    let q = run(x, false)?;
    Ok((finish(q.ai)?, finish(q.aip)?, finish(q.bi)?, finish(q.bip)?))
}

/// All four scaled values `(exp(z) Ai, exp(z) Ai', exp(-z) Bi, exp(-z) Bi')`, `z = 2/3 x^(3/2)`, for `x >= 0`.
///
/// # Usage
///
/// The plain call is `airy_scaled(x)` with a dimensionless real `x >= 0`. Valid range: finite `x >= 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `x` is negative or not finite.
///
/// # Examples
///
/// ```
/// let (aie, _aipe, bie, _bipe) = ricemath_special::airy::airy_scaled(2.0_f64).unwrap();
/// assert!((aie - 0.230_164_918_652_511_6).abs() < 1e-14);
/// assert!((bie - 0.500_437_254_304_095).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`airy`]: the unscaled values.
/// - [`airy_aie`]: one scaled value.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_scaled`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_scaled<T: Float>(x: T) -> Result<(T, T, T, T), Error> {
    let q = run(x, true)?;
    Ok((finish(q.ai)?, finish(q.aip)?, finish(q.bi)?, finish(q.bip)?))
}

/// Which function the zeros belong to.
#[derive(Clone, Copy)]
enum Kind {
    Ai,
    Aip,
    Bi,
    Bip,
}

fn zero<T: Float>(kind: Kind, k: usize) -> Result<T, Error> {
    let kf = f64::from(u32::try_from(k).unwrap_or(u32::MAX)) + 1.0;
    let quarter = match kind {
        Kind::Ai | Kind::Bip => 4.0 * kf - 1.0,
        Kind::Aip | Kind::Bi => 4.0 * kf - 3.0,
    };
    let zeta = quarter * core::f64::consts::FRAC_PI_4;
    let mut x = -libm::pow(1.5 * zeta, 2.0 / 3.0);
    for _ in 0..60 {
        let q = quad(x, false);
        let dx = match kind {
            Kind::Ai => q.ai / q.aip,
            Kind::Aip => q.aip / (x * q.ai),
            Kind::Bi => q.bi / q.bip,
            Kind::Bip => q.bip / (x * q.bi),
        };
        x -= dx;
        if dx.abs() <= 2.0 * f64::EPSILON * x.abs() {
            return finish(x);
        }
    }
    Err(Error::NoConvergence {
        reason: "Newton's method for a zero did not converge",
    })
}

fn zeros<T: Float>(kind: Kind, out: &mut [T]) -> Result<(), Error> {
    if out.len() > MAX_ZEROS {
        return Err(Error::InvalidInput {
            name: "out",
            reason: "the slice is longer than 100000",
        });
    }
    for (k, slot) in out.iter_mut().enumerate() {
        *slot = zero(kind, k)?;
    }
    Ok(())
}

/// The first `out.len()` zeros of `Ai`, all negative, from the nearest to 0 (`-2.338...`) down.
///
/// # Usage
///
/// The plain call is `airy_ai_zeros(&mut out)`; the caller gives the slice and the function fills it. Valid
/// range: `out.len() <= 100000`. Each zero is refined by Newton's method in `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`out`) for a longer slice; [`Error::NoConvergence`] if a refinement fails.
///
/// # Examples
///
/// ```
/// let mut z = [0.0_f64; 3];
/// ricemath_special::airy::airy_ai_zeros(&mut z).unwrap();
/// assert!((z[0] + 2.338_107_410_459_767).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`airy_aip_zeros`]: the zeros of `Ai'`.
/// - [`airy_ai`]: the function.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_ai_zeros`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_ai_zeros<T: Float>(out: &mut [T]) -> Result<(), Error> {
    zeros(Kind::Ai, out)
}

/// The first `out.len()` zeros of `Ai'`, all negative, from the nearest to 0 (`-1.018...`) down.
///
/// # Usage
///
/// The plain call is `airy_aip_zeros(&mut out)`; the caller gives the slice. Valid range: `out.len() <= 100000`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`out`) for a longer slice; [`Error::NoConvergence`] if a refinement fails.
///
/// # Examples
///
/// ```
/// let mut z = [0.0_f64; 2];
/// ricemath_special::airy::airy_aip_zeros(&mut z).unwrap();
/// assert!((z[0] + 1.018_792_971_647_471).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`airy_ai_zeros`]: the zeros of `Ai`.
/// - [`airy_aip`]: the function.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_aip_zeros`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_aip_zeros<T: Float>(out: &mut [T]) -> Result<(), Error> {
    zeros(Kind::Aip, out)
}

/// The first `out.len()` zeros of `Bi`, all negative, from the nearest to 0 (`-1.173...`) down.
///
/// # Usage
///
/// The plain call is `airy_bi_zeros(&mut out)`; the caller gives the slice. Valid range: `out.len() <= 100000`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`out`) for a longer slice; [`Error::NoConvergence`] if a refinement fails.
///
/// # Examples
///
/// ```
/// let mut z = [0.0_f64; 2];
/// ricemath_special::airy::airy_bi_zeros(&mut z).unwrap();
/// assert!((z[0] + 1.173_713_222_709_128).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`airy_bip_zeros`]: the zeros of `Bi'`.
/// - [`airy_bi`]: the function.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_bi_zeros`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_bi_zeros<T: Float>(out: &mut [T]) -> Result<(), Error> {
    zeros(Kind::Bi, out)
}

/// The first `out.len()` zeros of `Bi'`, all negative, from the nearest to 0 (`-2.294...`) down.
///
/// # Usage
///
/// The plain call is `airy_bip_zeros(&mut out)`; the caller gives the slice. Valid range: `out.len() <= 100000`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`out`) for a longer slice; [`Error::NoConvergence`] if a refinement fails.
///
/// # Examples
///
/// ```
/// let mut z = [0.0_f64; 2];
/// ricemath_special::airy::airy_bip_zeros(&mut z).unwrap();
/// assert!((z[0] + 2.294_439_682_614_123).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`airy_bi_zeros`]: the zeros of `Bi`.
/// - [`airy_bip`]: the function.
///
/// # References
///
/// Method: `docs/methods/airy.md#airy_bip_zeros`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn airy_bip_zeros<T: Float>(out: &mut [T]) -> Result<(), Error> {
    zeros(Kind::Bip, out)
}

#[rustfmt::skip]
#[path = "generated/airy.rs"]
mod forms;
pub use forms::*;

/// The four Airy outputs with their marginal standard deviations.
/// Each output depends on the same input, so these outputs are correlated.
pub type UncertainAiry<T> = (
    crate::uncertain::Uncertain<T>,
    crate::uncertain::Uncertain<T>,
    crate::uncertain::Uncertain<T>,
    crate::uncertain::Uncertain<T>,
);

/// [`airy`] for measured `x`, with an independent uncertainty for each output.
///
/// # Usage
/// Uses the analytic scalar forms. Units and range are those of [`airy`].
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
/// let r = ricemath_special::airy::airy_u(m).unwrap();
/// assert!(r.0.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`airy`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#airy_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn airy_u<T: Float>(
    x: crate::uncertain::Measured<T>,
) -> Result<UncertainAiry<T>, crate::uncertain::UncertainError> {
    let plain = airy(x.value())?;
    let mut r0 = crate::uncertain_rest::airy_ai_u(x)?;
    r0.value = plain.0;
    let mut r1 = crate::uncertain_rest::airy_aip_u(x)?;
    r1.value = plain.1;
    let mut r2 = crate::uncertain_rest::airy_bi_u(x)?;
    r2.value = plain.2;
    let mut r3 = crate::uncertain_rest::airy_bip_u(x)?;
    r3.value = plain.3;
    Ok((r0, r1, r2, r3))
}

/// [`airy_scaled`] for measured `x`, with an independent uncertainty for each output.
///
/// # Usage
/// Uses the analytic scalar forms. Units and range are those of [`airy_scaled`].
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
/// let r = ricemath_special::airy::airy_scaled_u(m).unwrap();
/// assert!(r.0.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`airy_scaled`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#airy_scaled_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn airy_scaled_u<T: Float>(
    x: crate::uncertain::Measured<T>,
) -> Result<UncertainAiry<T>, crate::uncertain::UncertainError> {
    let plain = airy_scaled(x.value())?;
    let mut r0 = crate::uncertain_rest::airy_aie_u(x)?;
    r0.value = plain.0;
    let mut r1 = crate::uncertain_rest::airy_aipe_u(x)?;
    r1.value = plain.1;
    let mut r2 = crate::uncertain_rest::airy_bie_u(x)?;
    r2.value = plain.2;
    let mut r3 = crate::uncertain_rest::airy_bipe_u(x)?;
    r3.value = plain.3;
    Ok((r0, r1, r2, r3))
}
