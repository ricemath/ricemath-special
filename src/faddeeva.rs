//! The Faddeeva function `w(z)` of complex argument, the Voigt line profile with its derivatives,
//! and the error functions of complex argument.
//!
//! The crate has no complex type. A complex number is a pair `(re, im)` of the float type.
//!
//! ```text
//! pub fn faddeeva_w<T: Float>(re: T, im: T) -> Result<(T, T), Error>
//! pub fn erf_complex<T: Float>(re: T, im: T) -> Result<(T, T), Error>
//! pub fn erfc_complex<T: Float>(re: T, im: T) -> Result<(T, T), Error>
//! pub fn erfi_complex<T: Float>(re: T, im: T) -> Result<(T, T), Error>
//! pub fn voigt_profile<T: Float>(x: T, sigma: T, gamma: T) -> Result<T, Error>
//! pub fn voigt_profile_dx<T: Float>(x: T, sigma: T, gamma: T) -> Result<T, Error>
//! pub fn voigt_profile_dsigma<T: Float>(x: T, sigma: T, gamma: T) -> Result<T, Error>
//! pub fn voigt_profile_dgamma<T: Float>(x: T, sigma: T, gamma: T) -> Result<T, Error>
//! pub fn voigt_profile_u<T: Float>(x: Measured<T>, sigma: Measured<T>, gamma: Measured<T>)
//!     -> Result<Uncertain<T>, UncertainError>
//! ```
//!
//! Method (derived from the definition `w(z) = exp(-z^2) erfc(-i z)`; no paper and no library code
//! was read). For `Im z > 0` the Cauchy integral `w(z) = (i/pi) Int exp(-t^2) / (z - t) dt` holds.
//!
//! ```text
//! trapezoid  Poisson summation of the integral with step h = 0.3 gives
//!              w(z) = (i h / pi) Sum_n exp(-t_n^2) / (z - t_n) - 2 exp(-z^2) q / (1 - q),
//!              t_n = n h, q = exp(2 pi i z / h).
//!            The second term is the pole correction (the residue of the integrand at t = z); the
//!            neglected Fourier terms are of size exp(-pi^2 / h^2). Close to a node the node term and
//!            the correction nearly cancel; there they are added as
//!              (i h / pi) exp(-t^2) (z + t) g(u) + exp(-z^2) B(s),  u = (z - t)(z + t),
//!              g(u) = (1 - exp(-u)) / u,  s = 2 pi i (z - t) / h,  B(s) = -2 (1 / expm1(-s) + 1 / s),
//!            both smooth (series for small u and s). The sum stops at |t| = 6.6.
//! Laplace    Im z >= 1 and |z| >= 5: w(z) = (i / sqrt(pi)) / (z - (1/2) / (z - 1 / (z - (3/2) / ...))),
//!            80 levels, evaluated from the inside.
//! far        |z| >= 1e9: w(z) = i / (sqrt(pi) z), the error is about 1 / (2 |z|^2).
//! real axis  Im z = 0: w(x) = exp(-x^2) + 2 i dawson(x) / sqrt(pi).
//! lower      Im z < 0: w(z) = 2 exp(-z^2) - w(-z); the result is NoValue when exp(-z^2) overflows.
//! erf        erf(z) = 1 - exp(-z^2) w(i z) for Re z >= 0 and |z| >= 1, the Maclaurin series below;
//!            erf(-z) = -erf(z); erfc(z) = exp(-z^2) w(i z); erfi(z) = -i erf(i z).
//! Voigt      with z = (x + i gamma) / (sigma sqrt(2)): V = Re w(z) / (sigma sqrt(2 pi)),
//!            w'(z) = -2 z w(z) + 2 i / sqrt(pi), dV/dx = Re w' / (2 sigma^2 sqrt(pi)),
//!            dV/dgamma = -Im w' / (2 sigma^2 sqrt(pi)), dV/dsigma = -(V + Re(z w') / (sigma sqrt(2 pi))) / sigma.
//!            sigma = 0 (and, to the precision of the type, |z| >= 1e9) is the Lorentz profile
//!            gamma / (pi (x^2 + gamma^2)); gamma = 0 is the Gaussian profile.
//! ```
//!
//! The work is done in `f64` (libm); the result is rounded to the type. All arguments and results are
//! dimensionless, except the Voigt profile: `x`, `sigma` and `gamma` have one common unit, `V` has the
//! inverse unit (unit area), the derivative in a variable has the unit of `V` divided by that of the
//! variable. Citation: the trapezoidal rule with pole correction and the Laplace continued fraction of
//! the Faddeeva function, named by method only (`read: none`, `locator: missing`).

use crate::erfcx::dawson;
use crate::error::{Error, check_finite, check_non_negative, value};
use crate::float::Float;
use crate::uncertain::{Measured, NRule, Unavailable, Uncertain, UncertainError, nary_u};
use core::f64::consts::{PI, SQRT_2};

type C = (f64, f64);

/// `sqrt(pi)`.
fn sqrt_pi() -> f64 {
    libm::sqrt(PI)
}

const H: f64 = 0.3;
const NMAX: i32 = 22;
const FAR: f64 = 1e9;
const CF_LEVELS: u32 = 80;
const CF_RADIUS: f64 = 5.0;
const ASYMPTOTIC_X: f64 = 7.0;

fn cmul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

/// `a / b` (Smith's algorithm).
fn cdiv(a: C, b: C) -> C {
    if b.0.abs() >= b.1.abs() {
        let r = b.1 / b.0;
        let d = b.0 + b.1 * r;
        ((a.0 + a.1 * r) / d, (a.1 - a.0 * r) / d)
    } else {
        let r = b.0 / b.1;
        let d = b.0 * r + b.1;
        ((a.0 * r + a.1) / d, (a.1 * r - a.0) / d)
    }
}

fn cexp(a: C) -> C {
    let e = libm::exp(a.0);
    (e * libm::cos(a.1), e * libm::sin(a.1))
}

/// `exp(a) - 1` without cancellation.
fn cexpm1(a: C) -> C {
    let (c, s) = (libm::cos(a.1), libm::sin(a.1));
    let h = libm::sin(0.5 * a.1);
    (libm::expm1(a.0) * c - 2.0 * h * h, libm::exp(a.0) * s)
}

/// `exp(-z^2)`.
fn exp_neg_sq(z: C) -> C {
    cexp((z.1 * z.1 - z.0 * z.0, -2.0 * z.0 * z.1))
}

/// `(1 - exp(-u)) / u`.
fn g_fn(u: C) -> C {
    if libm::hypot(u.0, u.1) < 0.5 {
        let (mut term, mut sum) = ((1.0, 0.0), (1.0, 0.0));
        for k in 1..16_u32 {
            term = cmul(term, (-u.0 / f64::from(k + 1), -u.1 / f64::from(k + 1)));
            sum = (sum.0 + term.0, sum.1 + term.1);
        }
        sum
    } else {
        let m = cexpm1((-u.0, -u.1));
        cdiv((-m.0, -m.1), u)
    }
}

/// `B(s) = -2 (1 / expm1(-s) + 1 / s)`.
fn b_fn(s: C) -> C {
    if libm::hypot(s.0, s.1) < 0.05 {
        let s2 = cmul(s, s);
        let s3 = cmul(s2, s);
        let s5 = cmul(s3, s2);
        let s7 = cmul(s5, s2);
        (
            1.0 + s.0 / 6.0 - s3.0 / 360.0 + s5.0 / 15120.0 - s7.0 / 604_800.0,
            s.1 / 6.0 - s3.1 / 360.0 + s5.1 / 15120.0 - s7.1 / 604_800.0,
        )
    } else {
        let m = cexpm1((-s.0, -s.1));
        let r = cdiv((1.0, 0.0), m);
        let t = cdiv((1.0, 0.0), s);
        (-2.0 * (r.0 + t.0), -2.0 * (r.1 + t.1))
    }
}

/// `w(x + i y)` for `y >= 0` finite arguments.
fn w_upper(x: f64, y: f64) -> C {
    if y == 0.0 {
        let d = dawson(x).unwrap_or(0.0);
        return (libm::exp(-x * x), 2.0 * d / sqrt_pi());
    }
    let r = libm::hypot(x, y);
    if r >= FAR {
        let s = x.abs().max(y);
        let (xs, ys) = (x / s, y / s);
        let d = (xs * xs + ys * ys) * s * sqrt_pi();
        return (ys / d, xs / d);
    }
    if y >= 1.0 && r >= CF_RADIUS {
        let mut t = (x, y);
        for k in (1..=CF_LEVELS).rev() {
            let q = cdiv((0.5 * f64::from(k), 0.0), t);
            t = (x - q.0, y - q.1);
        }
        let q = cdiv((1.0, 0.0), t);
        return (-q.1 / sqrt_pi(), q.0 / sqrt_pi());
    }
    trapezoid(x, y)
}

fn trapezoid(x: f64, y: f64) -> C {
    let n0 = libm::round(x / H);
    let t0 = n0 * H;
    let delta = (x - t0, y);
    let s = (-2.0 * PI * delta.1 / H, 2.0 * PI * delta.0 / H);
    let near = libm::hypot(s.0, s.1) < 0.5;
    let mut sum = (0.0, 0.0);
    for n in -NMAX..=NMAX {
        if near && (f64::from(n) - n0).abs() < 0.5 {
            continue;
        }
        let t = f64::from(n) * H;
        let e = libm::exp(-t * t);
        let (a, d) = (x - t, (x - t) * (x - t) + y * y);
        sum = (sum.0 + e * a / d, sum.1 - e * y / d);
    }
    let ez = exp_neg_sq((x, y));
    let ih = |c: C| (-c.1 * H / PI, c.0 * H / PI); // (i h / pi) c
    let mut w = ih(sum);
    if near {
        let e0 = libm::exp(-t0 * t0);
        let g = g_fn(cmul(delta, (x + t0, y)));
        let node = cmul((e0 * (x + t0), e0 * y), g);
        let node = ih(node);
        let b = cmul(ez, b_fn(s));
        w = (w.0 + node.0 + b.0, w.1 + node.1 + b.1);
    } else {
        let q = cexp(s);
        let f = cdiv(q, (1.0 - q.0, -q.1));
        let c = cmul(ez, f);
        w = (w.0 - 2.0 * c.0, w.1 - 2.0 * c.1);
    }
    w
}

/// `w(z)` and `w'(z)` for `y >= 0`, without the cancellation of `-2 z w + 2 i / sqrt(pi)` at large `|z|`.
fn w_and_prime(x: f64, y: f64) -> (C, C) {
    let w = w_upper(x, y);
    let i_sqrt_pi = (0.0, 1.0 / sqrt_pi());
    if y >= 1.0 && libm::hypot(x, y) >= CF_RADIUS {
        // derivative of the Laplace fraction: d_(k-1) = 1 + (k/2) d_k / t_k^2
        let (mut t, mut d) = ((x, y), (1.0, 0.0));
        for k in (1..=CF_LEVELS).rev() {
            let t2 = cmul(t, t);
            let r = cdiv(d, t2);
            d = (1.0 + 0.5 * f64::from(k) * r.0, 0.5 * f64::from(k) * r.1);
            let q = cdiv((0.5 * f64::from(k), 0.0), t);
            t = (x - q.0, y - q.1);
        }
        let t2 = cmul(t, t);
        let r = cdiv(d, t2);
        let p = cmul(i_sqrt_pi, r);
        return (w, (-p.0, -p.1));
    }
    if x.abs() >= ASYMPTOTIC_X {
        // w = exp(-z^2) + (i / sqrt(pi)) Sum c_k / z^(2k+1), c_k = (2k - 1)!! / 2^k, near the real axis
        let u = cdiv((1.0, 0.0), (x, y));
        let u2 = cmul(u, u);
        let (mut pow, mut c, mut sum) = (cmul(u, u), 1.0, (0.0, 0.0));
        let mut last = f64::INFINITY;
        for k in 0..60_u32 {
            let term = (
                pow.0 * c * f64::from(2 * k + 1),
                pow.1 * c * f64::from(2 * k + 1),
            );
            let size = libm::hypot(term.0, term.1);
            if size > last {
                break;
            }
            last = size;
            sum = (sum.0 - term.0, sum.1 - term.1);
            c *= f64::from(2 * k + 1) / 2.0;
            pow = cmul(pow, u2);
            if size < 1e-18 * libm::hypot(sum.0, sum.1) {
                break;
            }
        }
        let e = exp_neg_sq((x, y));
        let p = cmul(i_sqrt_pi, sum);
        return (
            w,
            (
                p.0 - 2.0 * (x * e.0 - y * e.1),
                p.1 - 2.0 * (x * e.1 + y * e.0),
            ),
        );
    }
    let wp = (
        -2.0 * (x * w.0 - y * w.1),
        -2.0 * (x * w.1 + y * w.0) + 2.0 / sqrt_pi(),
    );
    (w, wp)
}

/// `w(x + i y)` for any finite `x`, `y`.
fn w_all(x: f64, y: f64) -> Result<C, Error> {
    if y >= 0.0 {
        return Ok(w_upper(x, y));
    }
    if y * y - x * x > 709.0 {
        return Err(Error::NoValue {
            reason: "exp(-z^2) is above the largest finite value",
        });
    }
    let e = exp_neg_sq((x, y));
    let w = w_upper(-x, -y);
    Ok((2.0 * e.0 - w.0, 2.0 * e.1 - w.1))
}

fn pair<T: Float>(c: C) -> Result<(T, T), Error> {
    Ok((value(T::from_f64(c.0))?, value(T::from_f64(c.1))?))
}

fn check_z<T: Float>(re: T, im: T) -> Result<(f64, f64), Error> {
    check_finite("re", re)?;
    check_finite("im", im)?;
    Ok((re.to_f64(), im.to_f64()))
}

fn erf_f64(x: f64, y: f64) -> Result<C, Error> {
    if x < 0.0 {
        let r = erf_f64(-x, -y)?;
        return Ok((-r.0, -r.1));
    }
    if libm::hypot(x, y) < 1.0 {
        let z = (x, y);
        let z2 = cmul(z, z);
        let (mut term, mut sum) = (z, z);
        for n in 1..80_u32 {
            let k = f64::from(n);
            term = cmul(term, (-z2.0 / k, -z2.1 / k));
            let add = (term.0 / (2.0 * k + 1.0), term.1 / (2.0 * k + 1.0));
            sum = (sum.0 + add.0, sum.1 + add.1);
            if libm::hypot(add.0, add.1) <= 1e-18 * libm::hypot(sum.0, sum.1) {
                break;
            }
        }
        return Ok((2.0 * sum.0 / sqrt_pi(), 2.0 * sum.1 / sqrt_pi()));
    }
    let c = erfc_pos(x, y)?;
    Ok((1.0 - c.0, -c.1))
}

/// `erfc(z)` for `Re z >= 0` by `exp(-z^2) w(i z)`.
fn erfc_pos(x: f64, y: f64) -> Result<C, Error> {
    if y * y - x * x > 709.0 {
        return Err(Error::NoValue {
            reason: "exp(-z^2) is above the largest finite value",
        });
    }
    let w = w_upper(-y, x);
    Ok(cmul(exp_neg_sq((x, y)), w))
}

fn erfc_f64(x: f64, y: f64) -> Result<C, Error> {
    if x < 0.0 {
        let r = erfc_f64(-x, -y)?;
        return Ok((2.0 - r.0, -r.1));
    }
    if libm::hypot(x, y) < 1.0 {
        let e = erf_f64(x, y)?;
        return Ok((1.0 - e.0, -e.1));
    }
    erfc_pos(x, y)
}

/// The Faddeeva function `w(z) = exp(-z^2) erfc(-i z)`.
///
/// # Usage
///
/// The plain call is `faddeeva_w(re, im)` with `z = re + i im`; it returns `(Re w, Im w)`. All
/// quantities are dimensionless. `w(x) = exp(-x^2) + 2 i dawson(x) / sqrt(pi)` on the real axis, and
/// `w(-conj(z)) = conj(w(z))`. The relative error of `|w|` is about 1e-14 in `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-finite `re` or `im`. [`Error::NoValue`] when `Im z < 0` and
/// `exp(-z^2)` is above the largest finite value (about `Im z^2 - Re z^2 > 709`).
///
/// # Examples
///
/// ```
/// let (re, im) = ricemath_special::faddeeva::faddeeva_w(0.0_f64, 0.0).unwrap();
/// assert_eq!((re, im), (1.0, 0.0));
/// ```
///
/// # See also
///
/// - [`erf_complex`]: the error function of complex argument.
/// - [`voigt_profile`]: the real part of `w` as a line profile.
///
/// # References
///
/// Method: `docs/methods/faddeeva.md#faddeeva_w`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn faddeeva_w<T: Float>(re: T, im: T) -> Result<(T, T), Error> {
    let (x, y) = check_z(re, im)?;
    pair(w_all(x, y)?)
}

/// The error function `erf(z)` of complex argument.
///
/// # Usage
///
/// The plain call is `erf_complex(re, im)`; it returns `(Re, Im)` of `erf(re + i im)`. Dimensionless.
/// `erf(-z) = -erf(z)`. The absolute error is about 1e-14 times `max(1, |erf z|)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-finite argument. [`Error::NoValue`] when `exp(-z^2)` is above the
/// largest finite value (about `Im z^2 - Re z^2 > 709`).
///
/// # Examples
///
/// ```
/// let (re, im) = ricemath_special::faddeeva::erf_complex(1.0_f64, 0.0).unwrap();
/// assert!((re - 0.842_700_792_949_714_9).abs() < 1e-14 && im.abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`erfc_complex`]: the complement.
/// - [`erfi_complex`]: the imaginary error function.
///
/// # References
///
/// Method: `docs/methods/faddeeva.md#erf_complex`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn erf_complex<T: Float>(re: T, im: T) -> Result<(T, T), Error> {
    let (x, y) = check_z(re, im)?;
    pair(erf_f64(x, y)?)
}

/// The complementary error function `erfc(z) = 1 - erf(z)` of complex argument.
///
/// # Usage
///
/// The plain call is `erfc_complex(re, im)`; it returns `(Re, Im)`. Dimensionless. For `Re z >= 0` it is
/// `exp(-z^2) w(i z)` and keeps its relative accuracy where `erfc` is small.
///
/// # Errors
///
/// As [`erf_complex`].
///
/// # Examples
///
/// ```
/// let (re, _) = ricemath_special::faddeeva::erfc_complex(0.0_f64, 0.0).unwrap();
/// assert_eq!(re, 1.0);
/// ```
///
/// # See also
///
/// - [`erf_complex`]: the error function.
///
/// # References
///
/// Method: `docs/methods/faddeeva.md#erfc_complex`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn erfc_complex<T: Float>(re: T, im: T) -> Result<(T, T), Error> {
    let (x, y) = check_z(re, im)?;
    pair(erfc_f64(x, y)?)
}

/// The imaginary error function `erfi(z) = -i erf(i z)` of complex argument.
///
/// # Usage
///
/// The plain call is `erfi_complex(re, im)`; it returns `(Re, Im)`. Dimensionless. `erfi(-z) = -erfi(z)`.
/// The error is as in [`erf_complex`].
///
/// # Errors
///
/// As [`erf_complex`], with the roles of `re` and `im` exchanged for the overflow rule.
///
/// # Examples
///
/// ```
/// let (re, im) = ricemath_special::faddeeva::erfi_complex(0.0_f64, 0.0).unwrap();
/// assert_eq!((re, im), (0.0, 0.0));
/// ```
///
/// # See also
///
/// - [`erf_complex`]: the error function.
/// - [`erfi`](crate::erfcx::erfi): the real argument.
///
/// # References
///
/// Method: `docs/methods/faddeeva.md#erfi_complex`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn erfi_complex<T: Float>(re: T, im: T) -> Result<(T, T), Error> {
    let (x, y) = check_z(re, im)?;
    let e = erf_f64(-y, x)?; // erf(i z) = erf(-y + i x)
    pair((e.1, -e.0))
}

/// The inputs of a Voigt call, checked.
fn check_voigt<T: Float>(x: T, sigma: T, gamma: T) -> Result<(f64, f64, f64), Error> {
    check_finite("x", x)?;
    check_non_negative("sigma", sigma)?;
    check_non_negative("gamma", gamma)?;
    if sigma == T::ZERO && gamma == T::ZERO {
        return Err(Error::NoValue {
            reason: "sigma = 0 and gamma = 0 is a delta function",
        });
    }
    Ok((x.to_f64(), sigma.to_f64(), gamma.to_f64()))
}

/// `[V, dV/dx, dV/dsigma, dV/dgamma]` in `f64`.
fn voigt_all(x: f64, s: f64, g: f64) -> [f64; 4] {
    if s == 0.0 || x.abs() + g >= 2.0 * FAR * s {
        let m = x.abs().max(g);
        let (xs, gs) = (x / m, g / m);
        let d = xs * xs + gs * gs;
        let l = gs / (PI * m * d);
        let dx = -2.0 * xs * gs / (PI * m * m * d * d);
        let dg = (xs * xs - gs * gs) / (PI * m * m * d * d);
        let l2 = gs * (6.0 * xs * xs - 2.0 * gs * gs) / (PI * m * m * m * d * d * d);
        return [l, dx, s * l2, dg];
    }
    let (zx, zy) = (x / (s * SQRT_2), g / (s * SQRT_2));
    let (w, wp) = w_and_prime(zx, zy);
    let v = w.0 / (s * (SQRT_2 * sqrt_pi()));
    let k = 2.0 * s * s * sqrt_pi();
    let dsigma = -(v + (zx * wp.0 - zy * wp.1) / (s * (SQRT_2 * sqrt_pi()))) / s;
    [v, wp.0 / k, dsigma, -wp.1 / k]
}

fn voigt_part<T: Float>(x: T, sigma: T, gamma: T, i: usize) -> Result<T, Error> {
    let (a, b, c) = check_voigt(x, sigma, gamma)?;
    let r = voigt_all(a, b, c);
    value(T::from_f64(r.get(i).copied().unwrap_or(f64::NAN)))
}

/// The Voigt line profile `V(x; sigma, gamma)`: a Gaussian of standard deviation `sigma` convolved
/// with a Lorentz profile of half width `gamma`, area 1.
///
/// # Usage
///
/// The plain call is `voigt_profile(x, sigma, gamma)`. `x` is the distance from the line centre,
/// `sigma >= 0` the Gaussian standard deviation and `gamma >= 0` the Lorentz half width at half
/// maximum, all in one unit; the result has the inverse unit. `sigma = 0` gives the Lorentz profile
/// `gamma / (pi (x^2 + gamma^2))`, and `gamma = 0` the Gaussian profile. Valid range: `x` finite,
/// `sigma` and `gamma` finite and at least 0, not both 0. The relative error is about 1e-13.
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `x` (not finite), `sigma` or `gamma` (not finite or negative).
/// [`Error::NoValue`] for `sigma = gamma = 0`, and when the result is not finite.
///
/// # Examples
///
/// ```
/// let v = ricemath_special::faddeeva::voigt_profile(0.0_f64, 0.0, 1.0).unwrap();
/// assert!((v - 1.0 / core::f64::consts::PI).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`voigt_profile_dx`], [`voigt_profile_dsigma`], [`voigt_profile_dgamma`]: the derivatives.
/// - [`faddeeva_w`]: the function behind it.
///
/// # References
///
/// Method: `docs/methods/faddeeva.md#voigt_profile`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn voigt_profile<T: Float>(x: T, sigma: T, gamma: T) -> Result<T, Error> {
    voigt_part(x, sigma, gamma, 0)
}

/// The derivative of [`voigt_profile`] in `x`.
///
/// # Usage
///
/// The plain call is `voigt_profile_dx(x, sigma, gamma)`; units as [`voigt_profile`], divided by the
/// unit of `x`. It is 0 at `x = 0`.
///
/// # Errors
///
/// As [`voigt_profile`].
///
/// # Examples
///
/// ```
/// let d = ricemath_special::faddeeva::voigt_profile_dx(0.0_f64, 1.0, 1.0).unwrap();
/// assert!(d.abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`voigt_profile`]: the profile.
///
/// # References
///
/// Method: `docs/methods/faddeeva.md#voigt_profile_dx`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn voigt_profile_dx<T: Float>(x: T, sigma: T, gamma: T) -> Result<T, Error> {
    voigt_part(x, sigma, gamma, 1)
}

/// The derivative of [`voigt_profile`] in `sigma`.
///
/// # Usage
///
/// The plain call is `voigt_profile_dsigma(x, sigma, gamma)`. At `sigma = 0` the profile is even in
/// `sigma` and the derivative is 0.
///
/// # Errors
///
/// As [`voigt_profile`].
///
/// # Examples
///
/// ```
/// let d = ricemath_special::faddeeva::voigt_profile_dsigma(0.0_f64, 0.0, 1.0).unwrap();
/// assert_eq!(d, 0.0);
/// ```
///
/// # See also
///
/// - [`voigt_profile`]: the profile.
///
/// # References
///
/// Method: `docs/methods/faddeeva.md#voigt_profile_dsigma`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn voigt_profile_dsigma<T: Float>(x: T, sigma: T, gamma: T) -> Result<T, Error> {
    voigt_part(x, sigma, gamma, 2)
}

/// The derivative of [`voigt_profile`] in `gamma`.
///
/// # Usage
///
/// The plain call is `voigt_profile_dgamma(x, sigma, gamma)`. At `gamma = 0` it is the one-sided
/// derivative.
///
/// # Errors
///
/// As [`voigt_profile`].
///
/// # Examples
///
/// ```
/// let d = ricemath_special::faddeeva::voigt_profile_dgamma(0.0_f64, 0.0, 1.0).unwrap();
/// assert!((d + 1.0 / core::f64::consts::PI).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`voigt_profile`]: the profile.
///
/// # References
///
/// Method: `docs/methods/faddeeva.md#voigt_profile_dgamma`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); the method is derived from the definition and was not checked against a text.
pub fn voigt_profile_dgamma<T: Float>(x: T, sigma: T, gamma: T) -> Result<T, Error> {
    voigt_part(x, sigma, gamma, 3)
}

const VOIGT_RULE: NRule<3> = NRule {
    names: ["x", "sigma", "gamma"],
    lo: [f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY],
    hi: [f64::INFINITY; 3],
    plain64: |v| voigt_profile::<f64>(v[0], v[1], v[2]),
    grad: |v, _| {
        let [_, dx, ds, dg] = voigt_all(v[0], v[1], v[2]);
        [dx, ds, dg]
    },
};

/// [`voigt_profile`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number each for `x`, `sigma` and `gamma`; the inputs are not correlated. The
/// value has the bits of the plain result and the slopes are the three derivatives above. The other
/// new functions have no `_u` form: the complex-valued ones have no real-valued standard deviation
/// in this crate, and the derivatives of the profile need second derivatives not given here.
///
/// # Errors
///
/// The plain errors of [`voigt_profile`] as `UncertainError::Plain`, and the errors of [`Measured`].
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// let x = Measured::new(0.5_f64, 0.01).unwrap();
/// let s = Measured::exact(1.0_f64);
/// let g = Measured::exact(0.5_f64);
/// let r = ricemath_special::faddeeva::voigt_profile_u(x, s, g).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`voigt_profile`]: the plain function.
///
/// # References
///
/// Same method and sources as [`voigt_profile`]; method: `docs/methods/faddeeva.md#voigt_profile`.
pub fn voigt_profile_u<T: Float>(
    x: Measured<T>,
    sigma: Measured<T>,
    gamma: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u(
        [x, sigma, gamma],
        |v| voigt_profile(v[0], v[1], v[2]),
        &VOIGT_RULE,
    )
}

#[rustfmt::skip]
#[path = "generated/faddeeva.rs"]
mod forms;
pub use forms::*;

/// Shared first-order propagation of the two outputs of a complex function.
fn complex_u<T: Float>(
    re: Measured<T>,
    im: Measured<T>,
    plain: fn(T, T) -> Result<(T, T), Error>,
    plain64: fn(f64, f64) -> Result<(f64, f64), Error>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    let (p0, p1) = plain(re.value(), im.value())?;
    let (spread, warning) = crate::numeric_slope::std_devs(
        |[a, b]: &[f64; 2]| plain64(*a, *b).ok().map(|(u, v)| [u, v]),
        &["re", "im"],
        &[re.value().to_f64(), im.value().to_f64()],
        &[re.std_dev().to_f64(), im.std_dev().to_f64()],
    )?;
    let make = |value: T, s: f64| {
        let std_dev = T::from_f64(s);
        if std_dev.is_finite() {
            Ok(Uncertain {
                value,
                std_dev,
                warning,
            })
        } else {
            Err(UncertainError::Unavailable(Unavailable {
                reason: "standard deviation is not finite in the result type",
            }))
        }
    };
    Ok((make(p0, spread[0])?, make(p1, spread[1])?))
}

/// [`faddeeva_w`] for measured inputs, with an independent uncertainty for each output.
///
/// # Usage
/// First-order propagation for independent inputs; the values are those of [`faddeeva_w`], bit for bit.
/// Outputs share the same uncertain inputs; their standard deviations do not imply that the
/// outputs are independent.
///
/// # Errors
/// Those of the plain function, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::faddeeva::faddeeva_w_u(m(0.8, 0.0016), m(0.6, 0.0012)).unwrap();
/// assert!(r.0.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`faddeeva_w`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#faddeeva_w_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn faddeeva_w_u<T: Float>(
    re: Measured<T>,
    im: Measured<T>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    complex_u(re, im, faddeeva_w, faddeeva_w::<f64>)
}

/// [`erf_complex`] for measured inputs, with an independent uncertainty for each output.
///
/// # Usage
/// First-order propagation for independent inputs; the values are those of [`erf_complex`], bit for bit.
/// Outputs share the same uncertain inputs; their standard deviations do not imply that the
/// outputs are independent.
///
/// # Errors
/// Those of the plain function, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::faddeeva::erf_complex_u(m(0.8, 0.0016), m(0.6, 0.0012)).unwrap();
/// assert!(r.0.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`erf_complex`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#erf_complex_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn erf_complex_u<T: Float>(
    re: Measured<T>,
    im: Measured<T>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    complex_u(re, im, erf_complex, erf_complex::<f64>)
}

/// [`erfc_complex`] for measured inputs, with an independent uncertainty for each output.
///
/// # Usage
/// First-order propagation for independent inputs; the values are those of [`erfc_complex`], bit for bit.
/// Outputs share the same uncertain inputs; their standard deviations do not imply that the
/// outputs are independent.
///
/// # Errors
/// Those of the plain function, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::faddeeva::erfc_complex_u(m(0.8, 0.0016), m(0.6, 0.0012)).unwrap();
/// assert!(r.0.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`erfc_complex`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#erfc_complex_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn erfc_complex_u<T: Float>(
    re: Measured<T>,
    im: Measured<T>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    complex_u(re, im, erfc_complex, erfc_complex::<f64>)
}

/// [`erfi_complex`] for measured inputs, with an independent uncertainty for each output.
///
/// # Usage
/// First-order propagation for independent inputs; the values are those of [`erfi_complex`], bit for bit.
/// Outputs share the same uncertain inputs; their standard deviations do not imply that the
/// outputs are independent.
///
/// # Errors
/// Those of the plain function, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::faddeeva::erfi_complex_u(m(0.8, 0.0016), m(0.6, 0.0012)).unwrap();
/// assert!(r.0.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`erfi_complex`].
///
/// # References
///
/// Method: `docs/methods/uncertain_rest.md#erfi_complex_u`. Sources (a locator is written only if it was read):
///
/// - none: the method is written in the page named above.
pub fn erfi_complex_u<T: Float>(
    re: Measured<T>,
    im: Measured<T>,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    complex_u(re, im, erfi_complex, erfi_complex::<f64>)
}
