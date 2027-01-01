//! The Riemann zeta function and Hurwitz zeta function of complex argument, the Hardy function,
//! the zeros of zeta on the critical line, and the Dirichlet L-functions.
//!
//! A complex number is a pair `(re, im)` of the float type, as in [`crate::faddeeva`].
//!
//! ```text
//! pub fn zeta_complex<T: Float>(re: T, im: T) -> Result<(T, T), Error>
//! pub fn hurwitz_zeta_complex<T: Float>(re: T, im: T, a: T) -> Result<(T, T), Error>
//! pub fn riemann_siegel_theta<T: Float>(t: T) -> Result<T, Error>
//! pub fn hardy_z<T: Float>(t: T) -> Result<T, Error>
//! pub fn gram_point<T: Float>(n: i32) -> Result<T, Error>
//! pub fn zeta_zero<T: Float>(n: u32) -> Result<T, Error>
//! pub fn stieltjes_gamma<T: Float>(k: u32) -> Result<T, Error>
//! pub fn dirichlet_l<T: Float>(re: T, im: T, chi: &DirichletCharacter) -> Result<(T, T), Error>
//! pub fn riemann_siegel_theta_u<T: Float>(t: Measured<T>) -> Result<Uncertain<T>, UncertainError>
//! pub fn hardy_z_u<T: Float>(t: Measured<T>) -> Result<Uncertain<T>, UncertainError>
//! ```
//!
//! Method (written from the equations of the task text; derived formulas are marked `derived`).
//!
//! ```text
//! Euler-Maclaurin  with x = N + a, N = max(10, ceil(0.8 |s|)):
//!   zeta(s, a) = Sum_{n<N} (n+a)^-s + x^(1-s)/(s-1) + x^-s/2
//!                + Sum_{k=1..14} B_2k/(2k)! s(s+1)..(s+2k-2) x^(-s-2k+1).
//! reflection       Re s < 0: zeta(s) = 2^s pi^(s-1) sin(pi s/2) Gamma(1-s) zeta(1-s), evaluated as
//!                  the exponential of a sum of logarithms (derived: ln sin w = y - ln 2 - i x + i pi/2
//!                  + ln(1 - exp(2 i w)) for w = x + i y, y >= 0). ln Gamma: recurrence to Re z >= 20
//!                  and the Stirling series.
//! theta            Im ln Gamma(1/4 + i t/2) - (t/2) ln pi; for |t| >= 50 the asymptotic series
//!                  (t/2) ln(t/2pi) - t/2 - pi/8 + 1/(48 t) + 7/(5760 t^3) + 31/(80640 t^5).
//! Hardy Z          Z(t) = Re(exp(i theta) zeta(1/2 + i t)) for t < 10^4; for t >= 10^4 the
//!                  Riemann-Siegel sum with the correction terms C0, C1, C2 (Psi from its Taylor series
//!                  about p = 1/2: the quotient has removable points at p = 1/4 and 3/4).
//! Gram, zeros      g_n solves theta(g_n) = n pi (n >= -1). The n-th zero lies between the good Gram
//!                  points g_a, g_b (a <= n-2, b >= n-1; good: (-1)^m Z(g_m) > 0), where N(g_m) = m + 1
//!                  is assumed for a good Gram point. The block is scanned for exactly b - a sign
//!                  changes (three step sizes); the k-th change is refined by the Illinois method.
//!                  Another count is an error, never a wrong index.
//! L-function       L(s, chi) = q^-s Sum_a chi(a) zeta(s, a/q); for s = 1 and chi not principal
//!                  L(1, chi) = -(1/q) Sum_a chi(a) digamma(a/q).
//! ```
//!
//! Measured accuracy and the domain are in `docs/expansion/complex-zeta-and-l-functions.md`. Outside
//! the measured range a function returns [`Error::InvalidInput`]. All results are dimensionless; `t`
//! is in radians of the argument `1/2 + i t`.
//!
//! Citations (`read: via`, the task text of this row is the way; no source text was read): H. M.
//! Edwards, Riemann's Zeta Function, 1974; P. Borwein, An Efficient Algorithm for the Riemann Zeta
//! Function, 2000; DLMF chapter 25; the LMFDB page on Conrey labels.

mod consts;

use crate::error::{Error, check_finite};
use crate::float::Float;
use crate::uncertain::{Measured, Rule, Uncertain, UncertainError, unary};
use consts::{EM_C, PSI, STIELTJES, STIRLING};
use core::f64::consts::{LN_2, PI};

type C = (f64, f64);

/// Largest `|Im s|` of `zeta_complex` and `hurwitz_zeta_complex` (the measured range).
pub const MAX_IM_S: f64 = 1.0e4;
/// Largest `|t|` of `hardy_z` and `riemann_siegel_theta`.
pub const MAX_T: f64 = 1.0e6;
const MAX_RE_S: f64 = 200.0;
const MAX_IM_L: f64 = 1.0e3;
const MAX_RE_L: f64 = 100.0;
/// From this `t` on `hardy_z` uses the Riemann-Siegel sum.
const RS_FROM: f64 = 1.0e4;
const THETA_ASYMPTOTIC_FROM: f64 = 50.0;
const MAX_ZERO: u32 = 10_000;

/// Equality of two floats that are exact by construction.
fn is_value(a: f64, b: f64) -> bool {
    (a - b).abs() < f64::MIN_POSITIVE
}

fn cmul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn cdiv(a: C, b: C) -> C {
    let d = b.0 * b.0 + b.1 * b.1;
    ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d)
}

fn cexp(a: C) -> C {
    let m = libm::exp(a.0);
    (m * libm::cos(a.1), m * libm::sin(a.1))
}

fn clog(a: C) -> C {
    (
        0.5 * libm::log(a.0 * a.0 + a.1 * a.1),
        libm::atan2(a.1, a.0),
    )
}

fn pair<T: Float>(c: C) -> Result<(T, T), Error> {
    let r = (T::from_f64(c.0), T::from_f64(c.1));
    if r.0.is_finite() && r.1.is_finite() {
        Ok(r)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

fn scalar<T: Float>(v: f64) -> Result<T, Error> {
    let r = T::from_f64(v);
    if r.is_finite() {
        Ok(r)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

/// Euler-Maclaurin sum of the Hurwitz zeta function, `Re s >= 0`, `a > 0`, `s != 1`.
fn hurwitz_em(s: C, a: f64) -> C {
    let mag = libm::hypot(s.0, s.1);
    let n = libm::fmax(10.0, libm::ceil(0.8 * mag));
    let mut sum = (0.0, 0.0);
    let mut k = 0.0;
    while k < n {
        let l = libm::log(k + a);
        let m = libm::exp(-s.0 * l);
        let ph = -s.1 * l;
        sum.0 += m * libm::cos(ph);
        sum.1 += m * libm::sin(ph);
        k += 1.0;
    }
    let x = n + a;
    let lx = libm::log(x);
    let m = libm::exp(-s.0 * lx);
    let xs = (m * libm::cos(s.1 * lx), -m * libm::sin(s.1 * lx));
    let t1 = cdiv((xs.0 * x, xs.1 * x), (s.0 - 1.0, s.1));
    sum.0 += t1.0 + 0.5 * xs.0;
    sum.1 += t1.1 + 0.5 * xs.1;
    let mut w = (xs.0 / x, xs.1 / x);
    let inv2 = 1.0 / (x * x);
    let mut p = s;
    let mut k = 0.0;
    for c in &EM_C {
        k += 1.0;
        let t = cmul(p, w);
        sum.0 += c * t.0;
        sum.1 += c * t.1;
        let f1 = (s.0 + 2.0 * k - 1.0, s.1);
        let f2 = (s.0 + 2.0 * k, s.1);
        p = cmul(p, cmul(f1, f2));
        w = (w.0 * inv2, w.1 * inv2);
    }
    sum
}

/// `ln Gamma(z)` for `Re z > 0`, the imaginary part continuous in `Im z`.
fn ln_gamma_c(zr: f64, zi: f64) -> C {
    let (mut sr, mut si) = (0.0, 0.0);
    let mut x = zr;
    while x < 20.0 {
        sr += 0.5 * libm::log(x * x + zi * zi);
        si += libm::atan2(zi, x);
        x += 1.0;
    }
    let z = (x, zi);
    let lz = clog(z);
    let half = (z.0 - 0.5, z.1);
    let mut r = cmul(half, lz);
    r.0 += -z.0 + 0.5 * libm::log(2.0 * PI);
    r.1 += -z.1;
    let inv = cdiv((1.0, 0.0), z);
    let inv2 = cmul(inv, inv);
    let mut pw = inv;
    for c in &STIRLING {
        r.0 += c * pw.0;
        r.1 += c * pw.1;
        pw = cmul(pw, inv2);
    }
    (r.0 - sr, r.1 - si)
}

/// `ln sin(w)` modulo `2 pi i`.
fn ln_sin(w: C) -> C {
    if w.1 < 0.0 {
        let r = ln_sin((-w.0, -w.1));
        return (r.0, r.1 + PI);
    }
    let e = cexp((-2.0 * w.1, 2.0 * w.0));
    let l = clog((1.0 - e.0, -e.1));
    (w.1 - LN_2 + l.0, -w.0 + 0.5 * PI + l.1)
}

fn zeta_f64(s: C) -> C {
    if s.0 >= 0.0 {
        return hurwitz_em(s, 1.0);
    }
    let one_s = (1.0 - s.0, -s.1);
    let g = ln_gamma_c(one_s.0, one_s.1);
    let sn = ln_sin((0.5 * PI * s.0, 0.5 * PI * s.1));
    let ln_pi = libm::log(PI);
    let l = (
        s.0 * LN_2 + (s.0 - 1.0) * ln_pi + sn.0 + g.0,
        s.1 * LN_2 + s.1 * ln_pi + sn.1 + g.1,
    );
    cmul(cexp(l), hurwitz_em(one_s, 1.0))
}

fn check_s(re: f64, im: f64) -> Result<(), Error> {
    if re.abs() > MAX_RE_S {
        return Err(Error::InvalidInput {
            name: "re",
            reason: "must satisfy |re| <= 200 (the measured range)",
        });
    }
    if im.abs() > MAX_IM_S {
        return Err(Error::InvalidInput {
            name: "im",
            reason: "must satisfy |im| <= 10000 (the measured range)",
        });
    }
    if is_value(re, 1.0) && is_value(im, 0.0) {
        return Err(Error::NoValue {
            reason: "zeta has a pole at s = 1",
        });
    }
    Ok(())
}

/// The Riemann zeta function `zeta(s)` of complex `s = re + i im`.
///
/// # Usage
///
/// Returns `(Re, Im)` of `zeta(s)`. Dimensionless. Valid for `|re| <= 200` and `|im| <= 10^4`: the
/// range in which the error was measured (see `docs/expansion/complex-zeta-and-l-functions.md`).
/// For `re >= 0` the Euler-Maclaurin sum is used, for `re < 0` the functional equation. The
/// trivial zeros (negative even integers) give exactly `(0, 0)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-finite argument or an argument outside the range.
/// [`Error::NoValue`] at the pole `s = 1` and when the result is above the largest finite value.
///
/// # Examples
///
/// ```
/// let (re, im) = ricemath_special::zeta_complex::zeta_complex(2.0_f64, 0.0).unwrap();
/// assert!((re - 1.644_934_066_848_226_4).abs() < 1e-14 && im.abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`hurwitz_zeta_complex`]: the Hurwitz generalisation.
/// - [`hardy_z`]: zeta on the critical line as a real function.
pub fn zeta_complex<T: Float>(re: T, im: T) -> Result<(T, T), Error> {
    check_finite("re", re)?;
    check_finite("im", im)?;
    let (r, i) = (re.to_f64(), im.to_f64());
    check_s(r, i)?;
    if i == 0.0 && r < 0.0 && is_value(r, libm::floor(r)) && libm::fmod(r, 2.0) == 0.0 {
        return pair((0.0, 0.0));
    }
    pair(zeta_f64((r, i)))
}

/// The Hurwitz zeta function `zeta(s, a)` of complex `s` and real `a > 0`.
///
/// # Usage
///
/// Returns `(Re, Im)` of `Sum_{n>=0} (n + a)^-s`, continued analytically. Valid for `0 <= re <= 200`,
/// `|im| <= 10^4` and `0 < a <= 1000`. `zeta_complex(s)` is the case `a = 1`. A negative `re` is not
/// in the range: the sum cancels there (use [`zeta_complex`] for `a = 1`).
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-finite argument, `a <= 0` or an argument outside the range.
/// [`Error::NoValue`] at the pole `s = 1`.
///
/// # Examples
///
/// ```
/// let (re, _) = ricemath_special::zeta_complex::hurwitz_zeta_complex(2.0_f64, 0.0, 0.5).unwrap();
/// assert!((re - 4.934_802_200_544_679).abs() < 1e-13); // pi^2 / 2
/// ```
///
/// # See also
///
/// - [`zeta_complex`]: the case `a = 1`.
/// - [`dirichlet_l`]: a sum of Hurwitz values.
pub fn hurwitz_zeta_complex<T: Float>(re: T, im: T, a: T) -> Result<(T, T), Error> {
    check_finite("re", re)?;
    check_finite("im", im)?;
    check_finite("a", a)?;
    let (r, i, q) = (re.to_f64(), im.to_f64(), a.to_f64());
    if q <= 0.0 || q > 1000.0 {
        return Err(Error::InvalidInput {
            name: "a",
            reason: "must satisfy 0 < a <= 1000",
        });
    }
    if r < 0.0 {
        return Err(Error::InvalidInput {
            name: "re",
            reason: "must be at least 0",
        });
    }
    check_s(r, i)?;
    pair(hurwitz_em((r, i), q))
}

fn theta_f64(t: f64) -> f64 {
    if t < 0.0 {
        return -theta_f64(-t);
    }
    if t >= THETA_ASYMPTOTIC_FROM {
        let t2 = t * t;
        return 0.5 * t * libm::log(t / (2.0 * PI)) - 0.5 * t - PI / 8.0
            + 1.0 / (48.0 * t)
            + 7.0 / (5760.0 * t2 * t)
            + 31.0 / (80640.0 * t2 * t2 * t);
    }
    ln_gamma_c(0.25, 0.5 * t).1 - 0.5 * t * libm::log(PI)
}

fn check_t(t: f64) -> Result<(), Error> {
    if t.abs() > MAX_T {
        return Err(Error::InvalidInput {
            name: "t",
            reason: "must satisfy |t| <= 1e6 (the measured range)",
        });
    }
    Ok(())
}

/// The Riemann-Siegel theta function `theta(t) = Im ln Gamma(1/4 + i t/2) - (t/2) ln pi`.
///
/// # Usage
///
/// `t` is real, in radians of the argument `1/2 + i t`; the result is in radians. Odd in `t`. Valid
/// for `|t| <= 10^6`. For `|t| >= 50` the asymptotic series is used. The terms `(t/2) ln(t/2pi)` and
/// `t/2` are large and cancel: the absolute error grows like `1e-16 t ln t`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-finite `t` or `|t| > 10^6`.
///
/// # Examples
///
/// ```
/// let th = ricemath_special::zeta_complex::riemann_siegel_theta(0.0_f64).unwrap();
/// assert_eq!(th, 0.0);
/// ```
///
/// # See also
///
/// - [`hardy_z`]: uses theta as a phase.
/// - [`gram_point`]: solves `theta(t) = n pi`.
pub fn riemann_siegel_theta<T: Float>(t: T) -> Result<T, Error> {
    check_finite("t", t)?;
    let v = t.to_f64();
    check_t(v)?;
    scalar(theta_f64(v))
}

/// `Psi^(d)(p)` from the Taylor series about `p = 1/2`.
fn psi_deriv(p: f64, d: usize) -> f64 {
    let u = p - 0.5;
    let mut acc = 0.0;
    for (n, c) in PSI.iter().enumerate().skip(d).rev() {
        let mut ff = 1.0;
        let mut m = f64::from(u32::try_from(n).unwrap_or(0));
        for _ in 0..d {
            ff *= m;
            m -= 1.0;
        }
        acc = acc * u + c * ff;
    }
    acc
}

fn riemann_siegel_z(t: f64) -> f64 {
    let big_t = t / (2.0 * PI);
    let a = libm::sqrt(big_t);
    let n_max = libm::floor(a);
    let p = a - n_max;
    let th = theta_f64(t);
    let mut sum = 0.0;
    let mut n = 1.0;
    while n <= n_max {
        sum += libm::exp(-0.5 * libm::log(n)) * libm::cos(th - t * libm::log(n));
        n += 1.0;
    }
    let pi2 = PI * PI;
    let c0 = psi_deriv(p, 0);
    let c1 = -psi_deriv(p, 3) / (96.0 * pi2);
    let c2 = psi_deriv(p, 2) / (64.0 * pi2) + psi_deriv(p, 6) / (18432.0 * pi2 * pi2);
    let sign = if libm::fmod(n_max, 2.0) > 0.5 {
        1.0
    } else {
        -1.0
    };
    let r = sign * libm::pow(big_t, -0.25) * (c0 + c1 / a + c2 / big_t);
    2.0 * sum + r
}

fn hardy_f64(t: f64) -> f64 {
    let t = t.abs();
    if t >= RS_FROM {
        return riemann_siegel_z(t);
    }
    let z = zeta_f64((0.5, t));
    let th = theta_f64(t);
    libm::cos(th) * z.0 - libm::sin(th) * z.1
}

/// The Hardy function `Z(t) = Re(exp(i theta(t)) zeta(1/2 + i t))`.
///
/// # Usage
///
/// `t` is real, in radians of the argument `1/2 + i t`. `Z` is real and even; its zeros are the
/// zeros of zeta on the critical line. Valid for `|t| <= 10^6`. Below `t = 10^4` the value comes from
/// the Euler-Maclaurin sum, from there on from the Riemann-Siegel sum with three correction terms.
/// In `f64` the phase `t ln n` has an absolute error of about `1e-16 t ln n`: at `t = 10^6` about 8
/// of 16 digits of the phase are left.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-finite `t` or `|t| > 10^6`.
///
/// # Examples
///
/// ```
/// let z = ricemath_special::zeta_complex::hardy_z(14.134_725_141_734_694_f64).unwrap();
/// assert!(z.abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`zeta_zero`]: the zeros of `Z`.
/// - [`riemann_siegel_theta`]: the phase.
pub fn hardy_z<T: Float>(t: T) -> Result<T, Error> {
    check_finite("t", t)?;
    let v = t.to_f64();
    check_t(v)?;
    scalar(hardy_f64(v))
}

fn gram_f64(n: i32) -> f64 {
    let target = f64::from(n) * PI;
    let mut lo = 7.0;
    let mut hi = 20.0;
    while theta_f64(hi) < target {
        hi *= 1.5;
    }
    let mut t = hi;
    for _ in 0..200 {
        let f = theta_f64(t) - target;
        if f > 0.0 {
            hi = t;
        } else {
            lo = t;
        }
        let h = 1e-4 * t;
        let d = (theta_f64(t + h) - theta_f64(t - h)) / (2.0 * h);
        let mut tn = t - f / d;
        if !(tn > lo && tn < hi) {
            tn = lo.midpoint(hi);
        }
        let done = (tn - t).abs() <= 4e-16 * t || hi - lo <= 4e-16 * t;
        t = tn;
        if done {
            break;
        }
    }
    t
}

/// The Gram point `g_n`, the solution of `theta(t) = n pi` with `t > 6.3`.
///
/// # Usage
///
/// `n >= -1`; `g_-1 = 9.667`, `g_0 = 17.8456`. The measured range is `n <= 10001`. Result in radians of `1/2 + i t`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n < -1` or `n > 10001`.
///
/// # Examples
///
/// ```
/// let g = ricemath_special::zeta_complex::gram_point::<f64>(0).unwrap();
/// assert!((g - 17.845_599_540_410_86).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`zeta_zero`]: zeros between Gram points.
pub fn gram_point<T: Float>(n: i32) -> Result<T, Error> {
    if !(-1..=10_001).contains(&n) {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "must satisfy -1 <= n <= 10001",
        });
    }
    scalar(gram_f64(n))
}

fn good_gram(m: i32) -> (bool, f64) {
    let g = gram_f64(m);
    let z = hardy_f64(g);
    let ok = if m % 2 == 0 { z > 0.0 } else { z < 0.0 };
    (ok, g)
}

/// Illinois refinement of a sign change of `Z` in `[l, r]`.
fn refine(mut l: f64, mut r: f64) -> f64 {
    let (mut fl, mut fr) = (hardy_f64(l), hardy_f64(r));
    let mut side = 0;
    for _ in 0..100 {
        let m = (l * fr - r * fl) / (fr - fl);
        let fm = hardy_f64(m);
        if fm == 0.0 || (r - l) <= 2e-15 * r {
            return m;
        }
        if fm * fr > 0.0 {
            r = m;
            fr = fm;
            if side == -1 {
                fl *= 0.5;
            }
            side = -1;
        } else {
            l = m;
            fl = fm;
            if side == 1 {
                fr *= 0.5;
            }
            side = 1;
        }
        if (r - l) <= 2e-15 * r {
            return l.midpoint(r);
        }
    }
    l.midpoint(r)
}

/// The `k`-th (from 1) sign change of `Z` in `[lo, hi]` when there are exactly `want` of them.
fn scan_block(lo: f64, hi: f64, want: u32, k: u32) -> Option<(f64, f64)> {
    for per_unit in [16_u32, 128, 1024] {
        let m = per_unit * want;
        let h = (hi - lo) / f64::from(m);
        let (mut count, mut found) = (0_u32, None);
        let mut x0 = lo;
        let mut z0 = hardy_f64(x0);
        for i in 1..=m {
            let x1 = if i == m { hi } else { lo + h * f64::from(i) };
            let z1 = hardy_f64(x1);
            if z0 * z1 < 0.0 {
                count += 1;
                if count == k {
                    found = Some((x0, x1));
                }
            }
            x0 = x1;
            z0 = z1;
        }
        if count == want {
            return found;
        }
        if count > want {
            return None;
        }
    }
    None
}

/// The imaginary part of the `n`-th non-trivial zero of zeta on the line `Re s = 1/2`.
///
/// # Usage
///
/// `1 <= n <= 10000`; `zeta_zero(1)` is `14.134725...`. The result `t` is in radians of `1/2 + i t`.
/// The zero is bracketed by Gram points and refined on [`hardy_z`]; the number of sign changes in
/// the Gram block must equal the expected number (the block is scanned with smaller steps when it
/// has fewer), else the function returns an error and never a wrong index.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n = 0` or `n > 10000`. [`Error::NoConvergence`] when the count of sign
/// changes does not agree with `n`.
///
/// # Examples
///
/// ```
/// let t = ricemath_special::zeta_complex::zeta_zero::<f64>(1).unwrap();
/// assert!((t - 14.134_725_141_734_694).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`gram_point`]: the brackets.
/// - [`hardy_z`]: the function that is zero here.
pub fn zeta_zero<T: Float>(n: u32) -> Result<T, Error> {
    if n == 0 || n > MAX_ZERO {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "must satisfy 1 <= n <= 10000",
        });
    }
    let n = i32::try_from(n).unwrap_or(i32::MAX);
    let mut a = n - 2;
    let mut ga = gram_f64(a);
    while a > -1 && !good_gram(a).0 {
        a -= 1;
        ga = gram_f64(a);
    }
    let mut b = n - 1;
    let mut gb;
    loop {
        let (ok, g) = good_gram(b);
        gb = g;
        if ok || b >= 10_001 {
            break;
        }
        b += 1;
    }
    let want = u32::try_from(b - a).unwrap_or(0);
    let k = u32::try_from(n - a - 1).unwrap_or(0);
    let bad = Error::NoConvergence {
        reason: "the sign changes of Z in the Gram block do not agree with n",
    };
    if b > 10_001 || k > want {
        return Err(bad);
    }
    let (l, r) = scan_block(ga, gb, want, k).ok_or(bad)?;
    scalar(refine(l, r))
}

/// The Stieltjes constant `gamma_k` of the Laurent series of zeta at `s = 1`.
///
/// # Usage
///
/// `0 <= k <= 20`. The values come from a table that `tools/oracle/gen_zeta_complex.py` makes.
/// Dimensionless. `gamma_0` is the Euler-Mascheroni constant.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `k > 20`.
///
/// # Examples
///
/// ```
/// let g = ricemath_special::zeta_complex::stieltjes_gamma::<f64>(0).unwrap();
/// assert!((g - 0.577_215_664_901_532_9).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`zeta_complex`]: the function with this series.
pub fn stieltjes_gamma<T: Float>(k: u32) -> Result<T, Error> {
    match STIELTJES.get(k as usize) {
        Some(v) => Ok(T::from_f64(*v)),
        None => Err(Error::InvalidInput {
            name: "k",
            reason: "must satisfy 0 <= k <= 20",
        }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Part {
    p: u32,
    e: u32,
    pe: u32,
    /// Primitive root (odd `p`), else 0.
    g: u32,
    /// Part of the label `n` modulo `pe`.
    n: u32,
}

/// A Dirichlet character `chi_q(., n)` with the label of Conrey.
///
/// The modulus is `q <= 1000`, the label is `n` with `gcd(n, q) = 1`. The character holds no
/// allocation: at most four prime-power parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirichletCharacter {
    q: u32,
    n: u32,
    parts: [Part; 4],
    count: usize,
    den: u64,
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn lcm(a: u64, b: u64) -> u64 {
    a / gcd(a, b) * b
}

/// The smallest `g` that is a primitive root modulo `p^2` (so of every power of the odd prime `p`).
fn primitive_root(p: u32) -> u32 {
    let p64 = u64::from(p);
    let pow = |g: u64, e: u64, md: u64| {
        let (mut r, mut b, mut e) = (1_u64, g % md, e);
        while e > 0 {
            if e & 1 == 1 {
                r = r * b % md;
            }
            b = b * b % md;
            e >>= 1;
        }
        r
    };
    // g is a primitive root modulo p when g^((p-1)/d) != 1 for every divisor d > 1 of p - 1.
    let found = (2..p64 * p64).find(|&g| {
        g % p64 != 0
            && (2..p64)
                .filter(|d| (p64 - 1) % d == 0)
                .all(|d| pow(g, (p64 - 1) / d, p64) != 1)
            && pow(g, p64 - 1, p64 * p64) != 1
    });
    u32::try_from(found.unwrap_or(2)).unwrap_or(2)
}

impl DirichletCharacter {
    /// The character `chi_q(., n)` of Conrey.
    ///
    /// # Usage
    ///
    /// `1 <= q <= 1000`, `n >= 1`, `gcd(n, q) = 1`; `n` is taken modulo `q`. `chi(m) = Prod chi_(p^e)(m)`
    /// over the prime powers of `q`: for odd `p` with `g` the smallest number that is a primitive
    /// root of all powers of `p`, `m = g^a`, `n = g^b`: `exp(2 pi i a b / phi(p^e))`; for `2^e`,
    /// `e > 2`: `m = eps_a 5^a`, `n = eps_b 5^b`: `exp(2 pi i ((1 - eps_a)(1 - eps_b)/8 + a b / 2^(e-2)))`;
    /// modulus 4: `chi(3) = -1` for `n = 3`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `q = 0`, `q > 1000`, `n = 0` or `gcd(n, q) > 1`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_special::zeta_complex::DirichletCharacter;
    /// let chi = DirichletCharacter::new(4, 3).unwrap();
    /// assert_eq!(chi.value::<f64>(3), (-1.0, 0.0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`dirichlet_l`]: the L-function of the character.
    pub fn new(q: u32, n: u32) -> Result<Self, Error> {
        if q == 0 || q > 1000 {
            return Err(Error::InvalidInput {
                name: "q",
                reason: "must satisfy 1 <= q <= 1000",
            });
        }
        if n == 0 || gcd(u64::from(n), u64::from(q)) != 1 {
            return Err(Error::InvalidInput {
                name: "n",
                reason: "must satisfy n >= 1 and gcd(n, q) = 1",
            });
        }
        let blank = Part {
            p: 1,
            e: 0,
            pe: 1,
            g: 0,
            n: 0,
        };
        let mut parts = [blank; 4];
        let (mut count, mut rest, mut p) = (0, q, 2);
        let mut den = 1_u64;
        while rest > 1 {
            if rest % p == 0 {
                let (mut e, mut pe) = (0, 1);
                while rest % p == 0 {
                    rest /= p;
                    e += 1;
                    pe *= p;
                }
                let g = if p == 2 { 0 } else { primitive_root(p) };
                if let Some(slot) = parts.get_mut(count) {
                    *slot = Part {
                        p,
                        e,
                        pe,
                        g,
                        n: n % pe,
                    };
                }
                let d = match (p, e) {
                    (2, 1) => 1,
                    (2, 2) => 2,
                    (2, _) => 1_u64 << (e - 2),
                    _ => u64::from(pe / p * (p - 1)),
                };
                den = lcm(den, d);
                count += 1;
            }
            p += 1;
        }
        Ok(Self {
            q,
            n: n % q,
            parts,
            count,
            den,
        })
    }

    /// `(delta, a)` with `x = (-1)^delta 5^a` modulo `2^e`.
    fn split2(x: u32, e: u32, pe: u32) -> (u32, u32) {
        for delta in 0..2 {
            let y = if delta == 0 { x } else { pe - x };
            let mut v = 1_u32;
            for a in 0..(1_u32 << (e - 2)) {
                if v == y {
                    return (delta, a);
                }
                v = v * 5 % pe;
            }
        }
        (0, 0)
    }

    /// Discrete logarithm of `x` to the base `g` modulo `pe`.
    fn dlog(x: u32, g: u32, pe: u32, phi: u32) -> u32 {
        let mut v = 1_u32;
        for k in 0..phi {
            if v == x % pe {
                return k;
            }
            v = v * g % pe;
        }
        0
    }

    /// The numerator of the phase of `chi(m)` over `self.den` (in turns), `None` for `gcd(m, q) > 1`.
    fn phase(&self, m: u32) -> Option<u64> {
        if gcd(u64::from(m), u64::from(self.q)) != 1 {
            return None;
        }
        let mut num = 0_u64;
        for part in self.parts.iter().take(self.count) {
            let (pe, mi) = (part.pe, m % part.pe);
            if part.p == 2 {
                if part.e == 2 && mi == 3 && part.n == 3 {
                    num += self.den / 2;
                } else if part.e >= 3 {
                    let (da, a) = Self::split2(mi, part.e, pe);
                    let (db, b) = Self::split2(part.n, part.e, pe);
                    let m2 = 1_u64 << (part.e - 2);
                    if da == 1 && db == 1 {
                        num += self.den / 2;
                    }
                    num += u64::from(a) * u64::from(b) % m2 * (self.den / m2);
                }
            } else {
                let phi = pe / part.p * (part.p - 1);
                let a = Self::dlog(mi, part.g, pe, phi);
                let b = Self::dlog(part.n, part.g, pe, phi);
                num += u64::from(a) * u64::from(b) % u64::from(phi) * (self.den / u64::from(phi));
            }
        }
        Some(num % self.den)
    }

    /// The value `chi(m)` as `(re, im)`.
    ///
    /// # Usage
    ///
    /// Zero when `gcd(m, q) > 1`. The values at multiples of a quarter turn are exact.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_special::zeta_complex::DirichletCharacter;
    /// let chi = DirichletCharacter::new(5, 2).unwrap();
    /// assert_eq!(chi.value::<f64>(5), (0.0, 0.0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`DirichletCharacter::order`]: the order of the character.
    #[must_use]
    pub fn value<T: Float>(&self, m: u32) -> (T, T) {
        let (r, i) = self.value64(m);
        (T::from_f64(r), T::from_f64(i))
    }

    fn value64(&self, m: u32) -> C {
        match self.phase(m) {
            None => (0.0, 0.0),
            Some(num) => {
                if (4 * num) % self.den == 0 {
                    return match 4 * num / self.den {
                        0 => (1.0, 0.0),
                        1 => (0.0, 1.0),
                        2 => (-1.0, 0.0),
                        _ => (0.0, -1.0),
                    };
                }
                let ang = 2.0 * PI * f64::from(u32::try_from(num).unwrap_or(0))
                    / f64::from(u32::try_from(self.den).unwrap_or(1));
                (libm::cos(ang), libm::sin(ang))
            }
        }
    }

    /// Whether the character is the principal character (`n = 1`).
    ///
    /// # Usage
    ///
    /// True for the principal character (`n = 1`), whose values are 1 at every `m` with `gcd(m, q) = 1`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_special::zeta_complex::DirichletCharacter;
    /// assert!(DirichletCharacter::new(7, 1).unwrap().is_principal());
    /// ```
    ///
    /// # See also
    ///
    /// - [`DirichletCharacter::conductor`]: 1 for the principal character.
    #[must_use]
    pub fn is_principal(&self) -> bool {
        self.n % self.q == 1 % self.q
    }

    /// Whether `chi(-1) = 1`.
    ///
    /// # Usage
    ///
    /// True when `chi(-1) = 1`. The test is exact (integer phases).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_special::zeta_complex::DirichletCharacter;
    /// assert!(!DirichletCharacter::new(4, 3).unwrap().is_even());
    /// ```
    ///
    /// # See also
    ///
    /// - [`DirichletCharacter::order`]: the order.
    #[must_use]
    pub fn is_even(&self) -> bool {
        self.phase(self.q - 1) == Some(0)
    }

    /// The order of the character in the group of characters modulo `q`.
    ///
    /// # Usage
    ///
    /// The smallest `k` with `chi^k` principal. Computed exactly from the prime-power parts.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_special::zeta_complex::DirichletCharacter;
    /// assert_eq!(DirichletCharacter::new(5, 2).unwrap().order(), 4);
    /// ```
    ///
    /// # See also
    ///
    /// - [`DirichletCharacter::conductor`]: the smallest inducing modulus.
    #[must_use]
    pub fn order(&self) -> u32 {
        let mut ord = 1_u64;
        for part in self.parts.iter().take(self.count) {
            let o = if part.p == 2 {
                match part.e {
                    1 => 1,
                    2 => {
                        if part.n == 3 {
                            2
                        } else {
                            1
                        }
                    }
                    _ => {
                        let (d, b) = Self::split2(part.n, part.e, part.pe);
                        let m2 = 1_u64 << (part.e - 2);
                        lcm(u64::from(d) + 1, m2 / gcd(m2, u64::from(b)))
                    }
                }
            } else {
                let phi = u64::from(part.pe / part.p * (part.p - 1));
                let b = u64::from(Self::dlog(
                    part.n,
                    part.g,
                    part.pe,
                    u32::try_from(phi).unwrap_or(1),
                ));
                phi / gcd(phi, b)
            };
            ord = lcm(ord, o);
        }
        u32::try_from(ord).unwrap_or(0)
    }

    /// The conductor: the smallest modulus that induces the character.
    ///
    /// # Usage
    ///
    /// The smallest divisor `d` of `q` such that `chi(m) = 1` for every `m` coprime to `q` with `m = 1 mod d`. The search takes at most about `q` times the number of divisors of `q` steps.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_special::zeta_complex::DirichletCharacter;
    /// assert_eq!(DirichletCharacter::new(15, 2).unwrap().conductor(), 15);
    /// ```
    ///
    /// # See also
    ///
    /// - [`DirichletCharacter::is_principal`]: conductor 1.
    #[must_use]
    pub fn conductor(&self) -> u32 {
        for d in 1..=self.q {
            if self.q % d != 0 {
                continue;
            }
            let trivial = (1..=self.q)
                .filter(|m| m % d == 1 % d)
                .all(|m| self.phase(m).is_none_or(|ph| ph == 0));
            if trivial {
                return d;
            }
        }
        self.q
    }

    /// The modulus `q`.
    ///
    /// # Usage
    ///
    /// The `q` that was given to [`DirichletCharacter::new`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_special::zeta_complex::DirichletCharacter;
    /// assert_eq!(DirichletCharacter::new(15, 2).unwrap().modulus(), 15);
    /// ```
    ///
    /// # See also
    ///
    /// - [`DirichletCharacter::conductor`]: the smallest inducing modulus.
    #[must_use]
    pub fn modulus(&self) -> u32 {
        self.q
    }
}

/// The Dirichlet L-function `L(s, chi)` of complex `s`.
///
/// # Usage
///
/// `L(s, chi) = q^-s Sum_{a=1..q} chi(a) zeta(s, a/q)`. Valid for `0 <= re <= 100` and
/// `|im| <= 1000`. A function equation for `re < 0` is not implemented. For a character that is
/// not principal `L(1, chi)` is finite and is computed as `-(1/q) Sum chi(a) digamma(a/q)`; close to
/// `s = 1` the absolute error grows like `1e-16 / |s - 1|`. The principal character has the pole.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-finite argument or an argument outside the range.
/// [`Error::NoValue`] at `s = 1` for a principal character.
///
/// # Examples
///
/// ```
/// use ricemath_special::zeta_complex::{dirichlet_l, DirichletCharacter};
/// let chi = DirichletCharacter::new(4, 3).unwrap();
/// let (re, _) = dirichlet_l(2.0_f64, 0.0, &chi).unwrap();
/// assert!((re - 0.915_965_594_177_219).abs() < 1e-13); // Catalan's constant
/// ```
///
/// # See also
///
/// - [`DirichletCharacter::new`]: the characters.
/// - [`hurwitz_zeta_complex`]: the terms of the sum.
pub fn dirichlet_l<T: Float>(re: T, im: T, chi: &DirichletCharacter) -> Result<(T, T), Error> {
    check_finite("re", re)?;
    check_finite("im", im)?;
    let (r, i) = (re.to_f64(), im.to_f64());
    if !(0.0..=MAX_RE_L).contains(&r) {
        return Err(Error::InvalidInput {
            name: "re",
            reason: "must satisfy 0 <= re <= 100",
        });
    }
    if i.abs() > MAX_IM_L {
        return Err(Error::InvalidInput {
            name: "im",
            reason: "must satisfy |im| <= 1000",
        });
    }
    let q = f64::from(chi.q);
    let mut acc = (0.0, 0.0);
    if is_value(r, 1.0) && is_value(i, 0.0) {
        if chi.is_principal() {
            return Err(Error::NoValue {
                reason: "L(s, chi) has a pole at s = 1 for the principal character",
            });
        }
        for a in 1..=chi.q {
            let c = chi.value64(a);
            if c != (0.0, 0.0) {
                let d = crate::polygamma::digamma(f64::from(a) / q).unwrap_or(f64::NAN);
                acc.0 -= c.0 * d / q;
                acc.1 -= c.1 * d / q;
            }
        }
        return pair(acc);
    }
    for a in 1..=chi.q {
        let c = chi.value64(a);
        if c != (0.0, 0.0) {
            let h = hurwitz_em((r, i), f64::from(a) / q);
            let t = cmul(c, h);
            acc.0 += t.0;
            acc.1 += t.1;
        }
    }
    let lq = libm::log(q);
    let f = (
        libm::exp(-r * lq) * libm::cos(i * lq),
        -libm::exp(-r * lq) * libm::sin(i * lq),
    );
    pair(cmul(f, acc))
}

fn step(t: f64) -> f64 {
    1e-4 * libm::fmax(1.0, t.abs())
}

const THETA_RULE: Rule = Rule {
    deriv: |t, _| {
        let h = step(t);
        (theta_f64(t + h) - theta_f64(t - h)) / (2.0 * h)
    },
    plain64: |t| {
        check_t(t)?;
        Ok(theta_f64(t))
    },
    range: None,
    poles: false,
};

const HARDY_RULE: Rule = Rule {
    deriv: |t, _| {
        let h = step(t);
        (hardy_f64(t + h) - hardy_f64(t - h)) / (2.0 * h)
    },
    plain64: |t| {
        check_t(t)?;
        Ok(hardy_f64(t))
    },
    range: None,
    poles: false,
};

/// [`riemann_siegel_theta`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// The standard deviation is `|theta'(t)| sd`; the slope is a central difference of step
/// `1e-4 max(1, |t|)` (first order rule). The value has the bits of the plain result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::zeta_complex::riemann_siegel_theta_u;
/// let r = riemann_siegel_theta_u(Measured::new(100.0_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`riemann_siegel_theta`]: the plain call.
pub fn riemann_siegel_theta_u<T: Float>(t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(t, riemann_siegel_theta::<T>, &THETA_RULE)
}

/// [`hardy_z`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// The standard deviation is `|Z'(t)| sd`; the slope is a central difference of step
/// `1e-4 max(1, |t|)` (first order rule). The value has the bits of the plain result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::zeta_complex::hardy_z_u;
/// let r = hardy_z_u(Measured::new(20.0_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`hardy_z`]: the plain call.
pub fn hardy_z_u<T: Float>(t: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(t, hardy_z::<T>, &HARDY_RULE)
}

/// Propagate independent inputs to the marginal uncertainties of a complex result.
fn measured_complex<T: Float, const N: usize>(
    value: (T, T),
    inputs: [Measured<T>; N],
    names: [&'static str; N],
    plain: impl Fn(&[f64; N]) -> Option<[f64; 2]>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    let (spread, warning) = crate::numeric_slope::std_devs(
        plain,
        &names,
        &inputs.map(|x| x.value().to_f64()),
        &inputs.map(|x| x.std_dev().to_f64()),
    )?;
    let make = |value, s| {
        let std_dev = T::from_f64(s);
        if !std_dev.is_finite() {
            return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
                reason: "standard deviation is not finite in the result type",
            }));
        }
        Ok(Uncertain {
            value,
            std_dev,
            warning,
        })
    };
    Ok((make(value.0, spread[0])?, make(value.1, spread[1])?))
}

/// [`zeta_complex`] for independent measured inputs, returning marginal uncertainties.
///
/// # Usage
/// Values match the plain call bit for bit. Checked central differences propagate
/// each independent input; the real and imaginary outputs can be correlated.
/// The character, when present, is an exact setting.
///
/// # Errors
/// The plain error, or unavailable when a finite single slope cannot be found
/// or the standard deviation is not representable in the result type.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::zeta_complex::zeta_complex_u(m(2.3, 0.0046), m(0.7, 0.0014)).unwrap();
/// assert!(r.0.std_dev > 0.0);
/// ```
///
/// # See also
/// [`zeta_complex`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#zeta_complex_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn zeta_complex_u<T: Float>(
    re: Measured<T>,
    im: Measured<T>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    let value = zeta_complex(re.value(), im.value())?;
    measured_complex(value, [re, im], ["re", "im"], |[re, im]| {
        zeta_complex(*re, *im).ok().map(|(r, i)| [r, i])
    })
}

/// [`hurwitz_zeta_complex`] for independent measured inputs, returning marginal uncertainties.
///
/// # Usage
/// Values match the plain call bit for bit. Checked central differences propagate
/// each independent input; the real and imaginary outputs can be correlated.
/// The character, when present, is an exact setting.
///
/// # Errors
/// The plain error, or unavailable when a finite single slope cannot be found
/// or the standard deviation is not representable in the result type.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::zeta_complex::hurwitz_zeta_complex_u(m(2.3, 0.0046), m(0.7, 0.0014), m(1.2, 0.0024)).unwrap();
/// assert!(r.0.std_dev > 0.0);
/// ```
///
/// # See also
/// [`hurwitz_zeta_complex`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#hurwitz_zeta_complex_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn hurwitz_zeta_complex_u<T: Float>(
    re: Measured<T>,
    im: Measured<T>,
    a: Measured<T>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    let value = hurwitz_zeta_complex(re.value(), im.value(), a.value())?;
    measured_complex(value, [re, im, a], ["re", "im", "a"], |[re, im, a]| {
        hurwitz_zeta_complex(*re, *im, *a).ok().map(|(r, i)| [r, i])
    })
}

/// [`dirichlet_l`] for independent measured inputs, returning marginal uncertainties.
///
/// # Usage
/// Values match the plain call bit for bit. Checked central differences propagate
/// each independent input; the real and imaginary outputs can be correlated.
/// The character, when present, is an exact setting.
///
/// # Errors
/// The plain error, or unavailable when a finite single slope cannot be found
/// or the standard deviation is not representable in the result type.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let chi = ricemath_special::zeta_complex::DirichletCharacter::new(4, 3).unwrap();
/// let r = ricemath_special::zeta_complex::dirichlet_l_u(m(2.3, 0.0046), m(0.7, 0.0014), &chi).unwrap();
/// assert!(r.0.std_dev > 0.0);
/// ```
///
/// # See also
/// [`dirichlet_l`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#dirichlet_l_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn dirichlet_l_u<T: Float>(
    re: Measured<T>,
    im: Measured<T>,
    chi: &DirichletCharacter,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    let value = dirichlet_l(re.value(), im.value(), chi)?;
    measured_complex(value, [re, im], ["re", "im"], |[re, im]| {
        dirichlet_l(*re, *im, chi).ok().map(|(r, i)| [r, i])
    })
}

#[rustfmt::skip]
#[path = "generated/mod.rs"]
mod forms;
pub use forms::*;
