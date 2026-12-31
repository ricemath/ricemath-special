//! Bessel functions `J`, `Y`, `I`, `K` of integer order and real argument, their exponentially
//! scaled forms, the spherical Bessel functions `j`, `y` of integer order, and functions that
//! fill all orders `0..=n` in one call.
//!
//! Method (written from the definitions; no library code was read):
//!
//! ```text
//! J_n, I_n, x <= 25   power series, summed in double-double arithmetic
//! Y_0, Y_1, x <= 25   the series with ln(x/2) and harmonic numbers (the definition as a limit)
//! x > 25, n^2 <= 3x   Hankel asymptotic series (terms a_k(n) / x^k); the angle x - (n/2 + 1/4) pi
//!                     is applied by the exact turn of sin x and cos x
//! K_0, K_1            trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms)
//! Y_n, K_n            forward recurrence from orders 0 and 1 (the stable direction)
//! J_n, x > 25         forward recurrence while n < x - 3 x^(1/3), else backward recurrence (Miller)
//!                     normalised with two reference orders
//! I_n, x > 25         backward recurrence normalised with I_0 and I_1
//! j_n, y_n            closed forms for 0 and 1, power series for small x, then the recurrences
//! ```
//!
//! Work is done in `f64`; the result is rounded to the type. Orders are limited to `|n| <= 100000`.
//! Real (fractional) order is not in this module. `J` and `I` are even or odd in `x` by the order
//! (`J_n(-x) = (-1)^n J_n(x)`); `Y` and `K` need `x > 0`. Near a zero of `J`, `Y` or the
//! spherical functions only the absolute error is small; elsewhere the relative error is small.
//! Citation: the definitions, series, recurrences and asymptotic series as the handbooks give them
//! (`read: none`, `locator: missing`).

use crate::error::{Error, POLE, check_finite, check_non_negative, value};
use crate::float::Float;
use crate::generated::consts::EULER_GAMMA;

/// Largest `|n|`.
pub const MAX_ORDER: u32 = 100_000;
/// Largest `x` of the power series.
const SERIES_LIMIT: f64 = 25.0;
/// Above this `x`, the orders of `I` fill with the Hankel series (no backward run) when `n^2 <= 3x`.
const HANKEL_FILL_LIMIT: f64 = 1.0e4;
/// Rescale step of the backward recurrence is 2^-500.
const RESCALE_BITS: i32 = 500;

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

/// `(h)^n / n!` in double-double, `h = x/2`.
fn first_term(n: u32, h: f64) -> Dd {
    let mut t: Dd = (1.0, 0.0);
    for j in 1..=n {
        t = div(mul(t, (h, 0.0)), f64::from(j));
        if t.0.abs() < 1e-300 {
            return (0.0, 0.0);
        }
    }
    t
}

/// Sum of `t (±q)^k / (k (n+k) ...)`: the series of `J_n` (`alt`) or `I_n`, `q = (x/2)^2`.
fn series(n: u32, x: f64, alt: bool, t: Dd) -> f64 {
    let h = x * 0.5;
    let q = two_prod(h, h);
    let nf = f64::from(n);
    let (mut term, mut sum, mut big) = (t, t, t.0.abs());
    for k in 1..400_u32 {
        let kf = f64::from(k);
        term = div(mul(term, q), kf * (nf + kf));
        if alt {
            term = neg(term);
        }
        sum = add(sum, term);
        big = big.max(term.0.abs());
        if kf > h && term.0.abs() <= 1e-34 * big {
            break;
        }
    }
    val(sum)
}

/// `(Y_0, Y_1)` for `0 < x <= 25` from the logarithmic series.
fn y01_series(x: f64) -> (f64, f64) {
    let h = x * 0.5;
    let q = two_prod(h, h);
    let lg = libm::log(h) + EULER_GAMMA;
    // Y_0: J_0 terms and sum of H_k * term_k.
    let (mut t0, mut j0, mut s0, mut hk) = ((1.0, 0.0), (1.0, 0.0), (0.0, 0.0), (0.0, 0.0));
    // Y_1: J_1 terms u_k and sum of (H_k + H_{k+1}) u_k.
    let (mut u, mut j1, mut s1) = ((h, 0.0), (h, 0.0), (0.0, 0.0));
    let (mut ha, mut hb): (Dd, Dd) = ((0.0, 0.0), (1.0, 0.0));
    s1 = add(s1, mul(add(ha, hb), u));
    let mut big = 1.0_f64;
    for k in 1..400_u32 {
        let kf = f64::from(k);
        t0 = neg(div(mul(t0, q), kf * kf));
        hk = add(hk, div((1.0, 0.0), kf));
        s0 = add(s0, mul(hk, t0));
        j0 = add(j0, t0);
        u = neg(div(mul(u, q), kf * (kf + 1.0)));
        ha = hb;
        hb = add(hb, div((1.0, 0.0), kf + 1.0));
        s1 = add(s1, mul(add(ha, hb), u));
        j1 = add(j1, u);
        big = big.max(t0.0.abs()).max(u.0.abs());
        if kf > h && t0.0.abs().max(u.0.abs()) <= 1e-34 * big {
            break;
        }
    }
    let two_pi = 2.0 / core::f64::consts::PI;
    let y0 = two_pi * (lg * val(j0) - val(s0));
    let y1 = two_pi * (lg * val(j1) - 1.0 / x) - core::f64::consts::FRAC_1_PI * val(s1);
    (y0, y1)
}

/// The Hankel sums `(P, Q, A)`: `P = t0 - t2 + t4 ...`, `Q = t1 - t3 ...`, `A = t0 - t1 + t2 ...`,
/// with `t_k = a_k(n) / x^k`. `None` when the series does not reach 1e-17.
fn hankel_sums(n: u32, x: f64) -> Option<(f64, f64, f64)> {
    let mu = 4.0 * f64::from(n) * f64::from(n);
    let (mut t, mut p, mut q, mut a) = (1.0_f64, 1.0, 0.0, 1.0);
    for k in 1..400_u32 {
        let kf = f64::from(k);
        let next = t * (mu - (2.0 * kf - 1.0) * (2.0 * kf - 1.0)) / (8.0 * kf * x);
        if k > n + 1 && next.abs() > t.abs() {
            if t.abs() > 1e-16 {
                return None;
            }
            break;
        }
        t = next;
        match k % 4 {
            1 => q += t,
            2 => p -= t,
            3 => q -= t,
            _ => p += t,
        }
        a += if k % 2 == 0 { t } else { -t };
        if t.abs() < 1e-18 {
            break;
        }
    }
    Some((p, q, a))
}

/// `(J_n, Y_n)` for `x > 25` and `n^2 <= 3x`.
fn jy_hankel(n: u32, x: f64) -> Option<(f64, f64)> {
    let (p, q, _) = hankel_sums(n, x)?;
    let (c, s) = (libm::cos(x), libm::sin(x));
    let r = core::f64::consts::FRAC_1_SQRT_2;
    // cos(phi), sin(phi) of phi = (2n+1) pi/4, in units of 1/sqrt 2.
    let (cp, sp) = match n % 4 {
        0 => (1.0, 1.0),
        1 => (-1.0, 1.0),
        2 => (-1.0, -1.0),
        _ => (1.0, -1.0),
    };
    let cos_chi = r * (c * cp + s * sp);
    let sin_chi = r * (s * cp - c * sp);
    let f = libm::sqrt(2.0 / (core::f64::consts::PI * x));
    Some((
        f * (p * cos_chi - q * sin_chi),
        f * (p * sin_chi + q * cos_chi),
    ))
}

/// `e^-x I_n(x)` for `x > 25` and `n^2 <= 3x`.
fn i_hankel(n: u32, x: f64) -> Option<f64> {
    let (_, _, a) = hankel_sums(n, x)?;
    let two_pi_x = 2.0 * core::f64::consts::PI * x;
    if two_pi_x.is_finite() {
        Some(a / libm::sqrt(two_pi_x))
    } else {
        // `2 pi x` overflows for `x` near the largest finite value: the product of the roots.
        Some(a / (libm::sqrt(2.0 * core::f64::consts::PI) * libm::sqrt(x)))
    }
}

fn small_order(n: u32, x: f64) -> bool {
    f64::from(n) * f64::from(n) <= 3.0 * x
}

/// `e^-x K_v(x)` for `v = 0` or `1` by the trapezoid rule of `int exp(-x(cosh t - 1)) cosh(v t) dt`.
fn k_scaled01(order1: bool, x: f64) -> f64 {
    let h = (0.5 / libm::sqrt(x)).min(0.25);
    let mut sum = 0.5;
    let mut prev = f64::MAX;
    for k in 1..100_000_u32 {
        let t = f64::from(k) * h;
        if t > 709.0 {
            break;
        }
        let s = libm::sinh(0.5 * t);
        let mut term = libm::exp(-2.0 * x * s * s);
        if order1 {
            term *= libm::cosh(t);
        }
        sum += term;
        if term < prev && term <= 1e-20 * sum {
            break;
        }
        prev = term;
    }
    sum * h
}

/// Recurrence `y_{k+1} = ((2k + shift)/x) y_k + sign y_{k-1}` from orders 0 and 1 up to `n`.
fn forward(n: u32, x: f64, y0: f64, y1: f64, shift: f64, sign: f64) -> f64 {
    if n == 0 {
        return y0;
    }
    let (mut prev, mut cur) = (y0, y1);
    for k in 1..n {
        let next = ((2.0 * f64::from(k) + shift) / x) * cur + sign * prev;
        prev = cur;
        cur = next;
        if !cur.is_finite() {
            break;
        }
    }
    cur
}

/// Backward recurrence from `top` to `kref`; calls `sink(k, value, rescales)` for every order and
/// returns the values (with rescale counts) at `kref` and `kref + 1`.
fn miller(
    x: f64,
    top: u32,
    kref: u32,
    shift: f64,
    sign: f64,
    mut sink: impl FnMut(u32, f64, i32),
) -> [(f64, i32); 2] {
    let (mut next, mut cur, mut r) = (0.0_f64, 1.0_f64, 0_i32);
    let mut out = [(0.0, 0); 2];
    let mut k = top;
    loop {
        sink(k, cur, r);
        if k == kref + 1 {
            out[1] = (cur, r);
        }
        if k == kref {
            out[0] = (cur, r);
            break;
        }
        let lower = ((2.0 * f64::from(k) + shift) / x) * cur + sign * next;
        next = cur;
        cur = lower;
        k -= 1;
        if cur.abs() > 1e250 {
            let f = libm::scalbn(1.0, -RESCALE_BITS);
            cur *= f;
            next *= f;
            r += 1;
        }
    }
    out
}

/// Normalisation of a backward run: `value_k = true_ref * v_k / v_ref * 2^(500 (r_k - r_ref))`.
struct Norm {
    scale: f64,
    r_ref: i32,
}

fn norm(refs: [(f64, i32); 2], truth: [f64; 2]) -> Norm {
    let pick = usize::from(truth[1].abs() > truth[0].abs());
    let (v, r) = refs.get(pick).copied().unwrap_or((1.0, 0));
    let t = truth.get(pick).copied().unwrap_or(1.0);
    Norm {
        scale: t / v,
        r_ref: r,
    }
}

impl Norm {
    fn apply(&self, v: f64, r: i32) -> f64 {
        libm::scalbn(v * self.scale, RESCALE_BITS * (r - self.r_ref))
    }
}

/// Start index of a backward run that must cover orders up to `n` at argument `x`.
fn start(n: u32, x: f64, wide: bool) -> u32 {
    let reach = if wide { libm::sqrt(80.0 * x) } else { x };
    let m = f64::from(n).max(libm::ceil(reach)).min(4.0e9);
    // Truncation is exact: `m` is an integer value below 4e9.
    let mi = floor_u32(m);
    mi + 60 + floor_u32(libm::ceil(libm::sqrt(40.0 * m)))
}

/// `floor(v)` as `u32` for `0 <= v < 2^32` (values outside give 0 or `u32::MAX`).
fn floor_u32(v: f64) -> u32 {
    let mut r = 0_u32;
    for b in (0..32).rev() {
        let t = r | (1_u32 << b);
        if f64::from(t) <= v {
            r = t;
        }
    }
    r
}

fn j_forward_limit(x: f64) -> f64 {
    x - 3.0 * libm::cbrt(x)
}

fn j_pos(n: u32, x: f64) -> f64 {
    if x <= 0.0 {
        return if n == 0 { 1.0 } else { 0.0 };
    }
    if x <= SERIES_LIMIT {
        return series(n, x, true, first_term(n, 0.5 * x));
    }
    if small_order(n, x) {
        return jy_hankel(n, x).map_or(f64::NAN, |p| p.0);
    }
    let (Some((j0, _)), Some((j1, _))) = (jy_hankel(0, x), jy_hankel(1, x)) else {
        return f64::NAN;
    };
    if f64::from(n) <= j_forward_limit(x) {
        return forward(n, x, j0, j1, 0.0, -1.0);
    }
    let kf = floor_u32(libm::floor(j_forward_limit(x)));
    let a = forward(kf, x, j0, j1, 0.0, -1.0);
    let b = forward(kf + 1, x, j0, j1, 0.0, -1.0);
    let mut hit = (0.0, 0);
    let refs = miller(x, start(n, x, false), kf, 0.0, -1.0, |k, v, r| {
        if k == n {
            hit = (v, r);
        }
    });
    norm(refs, [a, b]).apply(hit.0, hit.1)
}

fn y_pos(n: u32, x: f64) -> f64 {
    let (y0, y1) = if x <= SERIES_LIMIT {
        y01_series(x)
    } else {
        match (jy_hankel(0, x), jy_hankel(1, x)) {
            (Some(a), Some(b)) => (a.1, b.1),
            _ => return f64::NAN,
        }
    };
    if x > SERIES_LIMIT && small_order(n, x) {
        return jy_hankel(n, x).map_or(f64::NAN, |p| p.1);
    }
    forward(n, x, y0, y1, 0.0, -1.0)
}

/// `e^-x I_n(x)` for `x > 0`.
fn i_scaled(n: u32, x: f64) -> f64 {
    if x <= SERIES_LIMIT {
        return series(n, x, false, first_term(n, 0.5 * x)) * libm::exp(-x);
    }
    if small_order(n, x) {
        return i_hankel(n, x).unwrap_or(f64::NAN);
    }
    let (Some(a), Some(b)) = (i_hankel(0, x), i_hankel(1, x)) else {
        return f64::NAN;
    };
    let mut hit = (0.0, 0);
    let refs = miller(x, start(n, x, true), 0, 0.0, 1.0, |k, v, r| {
        if k == n {
            hit = (v, r);
        }
    });
    norm(refs, [a, b]).apply(hit.0, hit.1)
}

/// `e^x K_n(x)` for `x > 0`.
fn k_scaled(n: u32, x: f64) -> f64 {
    forward(n, x, k_scaled01(false, x), k_scaled01(true, x), 0.0, 1.0)
}

/// `e^x * v` split in two halves, so that no half overflows early.
fn exp_up(v: f64, x: f64) -> f64 {
    let h = libm::exp(0.5 * x);
    v * h * h
}

/// Sign of `(-1)^m`.
fn parity(m: u32) -> f64 {
    if m % 2 == 0 { 1.0 } else { -1.0 }
}

/// Sign for `f(-x)` and `f(-n)` of a function with `f_{-n} = (-1)^n f_n`.
fn j_sign(n: i32, x: f64) -> f64 {
    let m = n.unsigned_abs();
    let by_x = if x < 0.0 { parity(m) } else { 1.0 };
    let by_n = if n < 0 { parity(m) } else { 1.0 };
    by_x * by_n
}

fn check_order(n: i32) -> Result<u32, Error> {
    let m = n.unsigned_abs();
    if m > MAX_ORDER {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "|n| must be at most 100000",
        });
    }
    Ok(m)
}

/// Checks `x > 0` for `Y` and `K`: negative is invalid input, zero is a pole.
fn check_open_positive<T: Float>(x: T) -> Result<f64, Error> {
    check_non_negative("x", x)?;
    if x.to_f64() <= 0.0 {
        return Err(POLE);
    }
    Ok(x.to_f64())
}

fn finish<T: Float>(v: f64) -> Result<T, Error> {
    if v.is_nan() {
        return Err(Error::NoConvergence {
            reason: "the asymptotic series did not converge",
        });
    }
    value(T::from_f64(v))
}

/// Bessel function of the first kind `J_n(x)`, integer order `n`, real `x` (no units; `x` in radians
/// for the oscillation).
///
/// Valid for finite `x` and `|n| <= 100000`; `J_n(-x) = (-1)^n J_n(x)`, `J_{-n} = (-1)^n J_n`.
/// Near a zero only the absolute error is small.
///
/// # Usage
///
/// The plain call is `bessel_jn(n, x)`: `n` is the integer order with `|n| <= 100000` and `x` is a dimensionless real. Valid range: finite `x` (`x > 0` for Y and K). Options: the scaled and fixed-order forms in the same module.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x` or `|n| > 100000`.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_jn(2, 1.0_f64).unwrap();
/// assert!((y - 0.114_903_484_931_900_46).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
/// - [`bessel_kn`]: `K` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_jn`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_jn<T: Float>(n: i32, x: T) -> Result<T, Error> {
    let m = check_order(n)?;
    check_finite("x", x)?;
    let xf = x.to_f64();
    finish(j_sign(n, xf) * j_pos(m, xf.abs()))
}

/// `J_0(x)`; see [`bessel_jn`].
///
/// # Usage
///
/// The plain call is `bessel_j0(x)` with a dimensionless real `x` (the order is fixed in the name). Valid range: finite `x` (`x > 0` for Y and K). The general order is in the function with the ending `n`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x`.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_j0(1.0_f64).unwrap();
/// assert!((y - 0.765_197_686_557_966_6).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_j0`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_j0<T: Float>(x: T) -> Result<T, Error> {
    bessel_jn(0, x)
}

/// `J_1(x)`; see [`bessel_jn`].
///
/// # Usage
///
/// The plain call is `bessel_j1(x)` with a dimensionless real `x` (the order is fixed in the name). Valid range: finite `x` (`x > 0` for Y and K). The general order is in the function with the ending `n`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x`.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_j1(1.0_f64).unwrap();
/// assert!((y - 0.440_050_585_744_933_5).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_j1`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_j1<T: Float>(x: T) -> Result<T, Error> {
    bessel_jn(1, x)
}

/// Bessel function of the second kind `Y_n(x)` for `x > 0`, integer order `n`.
///
/// `Y_{-n} = (-1)^n Y_n`. Near a zero only the absolute error is small.
///
/// # Usage
///
/// The plain call is `bessel_yn(n, x)`: `n` is the integer order with `|n| <= 100000` and `x` is a dimensionless real. Valid range: finite `x` (`x > 0` for Y and K). Options: the scaled and fixed-order forms in the same module.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or negative `x` or `|n| > 100000`;
/// [`Error::NoValue`] for `x = 0` or when the result overflows.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_yn(2, 1.0_f64).unwrap();
/// assert!((y + 1.650_682_606_816_254).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
/// - [`bessel_kn`]: `K` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_yn`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_yn<T: Float>(n: i32, x: T) -> Result<T, Error> {
    let m = check_order(n)?;
    let xf = check_open_positive(x)?;
    let by_n = if n < 0 { parity(m) } else { 1.0 };
    finish(by_n * y_pos(m, xf))
}

/// `Y_0(x)`; see [`bessel_yn`].
///
/// # Usage
///
/// The plain call is `bessel_y0(x)` with a dimensionless real `x` (the order is fixed in the name). Valid range: finite `x` (`x > 0` for Y and K). The general order is in the function with the ending `n`.
///
/// # Errors
///
/// As [`bessel_yn`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_y0(1.0_f64).unwrap();
/// assert!((y - 0.088_256_964_215_676_96).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_y0`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_y0<T: Float>(x: T) -> Result<T, Error> {
    bessel_yn(0, x)
}

/// `Y_1(x)`; see [`bessel_yn`].
///
/// # Usage
///
/// The plain call is `bessel_y1(x)` with a dimensionless real `x` (the order is fixed in the name). Valid range: finite `x` (`x > 0` for Y and K). The general order is in the function with the ending `n`.
///
/// # Errors
///
/// As [`bessel_yn`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_y1(1.0_f64).unwrap();
/// assert!((y + 0.781_212_821_300_288_7).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_y1`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_y1<T: Float>(x: T) -> Result<T, Error> {
    bessel_yn(1, x)
}

fn in_value(m: u32, x: f64, scaled: bool) -> f64 {
    if x <= 0.0 {
        return if m == 0 { 1.0 } else { 0.0 };
    }
    let s = i_scaled(m, x);
    if scaled { s } else { exp_up(s, x) }
}

fn i_sign(m: u32, x: f64) -> f64 {
    if x < 0.0 { parity(m) } else { 1.0 }
}

/// Modified Bessel function of the first kind `I_n(x)`, integer order. `I_n(-x) = (-1)^n I_n(x)`,
/// `I_{-n} = I_n`.
///
/// # Usage
///
/// The plain call is `bessel_in(n, x)`: `n` is the integer order with `|n| <= 100000` and `x` is a dimensionless real. Valid range: finite `x` (`x > 0` for Y and K). Options: the scaled and fixed-order forms in the same module.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x` or `|n| > 100000`; [`Error::NoValue`] when the result
/// overflows (`x` above about 713).
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_in(2, 1.0_f64).unwrap();
/// assert!((y - 0.135_747_669_767_038_3).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_kn`]: `K` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_in`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_in<T: Float>(n: i32, x: T) -> Result<T, Error> {
    let m = check_order(n)?;
    check_finite("x", x)?;
    let xf = x.to_f64();
    finish(i_sign(m, xf) * in_value(m, xf.abs(), false))
}

/// Scaled `e^{-|x|} I_n(x)`; see [`bessel_in`]. Never overflows.
///
/// # Usage
///
/// The plain call is `bessel_ine(n, x)`: `n` is the integer order with `|n| <= 100000` and `x` is a dimensionless real. Valid range: finite `x` (`x > 0` for Y and K). Options: the scaled and fixed-order forms in the same module.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x` or `|n| > 100000`.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_ine(0, 1000.0_f64).unwrap();
/// assert!((y - 0.012_617_240_455_891_26).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_ine`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_ine<T: Float>(n: i32, x: T) -> Result<T, Error> {
    let m = check_order(n)?;
    check_finite("x", x)?;
    let xf = x.to_f64();
    finish(i_sign(m, xf) * in_value(m, xf.abs(), true))
}

/// `I_0(x)`; see [`bessel_in`].
///
/// # Usage
///
/// The plain call is `bessel_i0(x)` with a dimensionless real `x` (the order is fixed in the name). Valid range: finite `x` (`x > 0` for Y and K). The general order is in the function with the ending `n`.
///
/// # Errors
///
/// As [`bessel_in`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_i0(1.0_f64).unwrap();
/// assert!((y - 1.266_065_877_752_008_4).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_i0`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_i0<T: Float>(x: T) -> Result<T, Error> {
    bessel_in(0, x)
}

/// `I_1(x)`; see [`bessel_in`].
///
/// # Usage
///
/// The plain call is `bessel_i1(x)` with a dimensionless real `x` (the order is fixed in the name). Valid range: finite `x` (`x > 0` for Y and K). The general order is in the function with the ending `n`.
///
/// # Errors
///
/// As [`bessel_in`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_i1(1.0_f64).unwrap();
/// assert!((y - 0.565_159_103_992_485).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_i1`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_i1<T: Float>(x: T) -> Result<T, Error> {
    bessel_in(1, x)
}

/// Scaled `e^{-|x|} I_0(x)`; see [`bessel_ine`].
///
/// # Usage
///
/// The plain call is `bessel_i0e(x)` with a dimensionless real `x` (the order is fixed in the name). Valid range: finite `x` (`x > 0` for Y and K). The general order is in the function with the ending `n`.
///
/// # Errors
///
/// As [`bessel_ine`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_i0e(1.0_f64).unwrap();
/// assert!((y - 0.465_759_607_593_640_4).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_i0e`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_i0e<T: Float>(x: T) -> Result<T, Error> {
    bessel_ine(0, x)
}

/// Scaled `e^{-|x|} I_1(x)`; see [`bessel_ine`].
///
/// # Usage
///
/// The plain call is `bessel_i1e(x)` with a dimensionless real `x` (the order is fixed in the name). Valid range: finite `x` (`x > 0` for Y and K). The general order is in the function with the ending `n`.
///
/// # Errors
///
/// As [`bessel_ine`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_i1e(1.0_f64).unwrap();
/// assert!((y - 0.207_910_415_349_708_45).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_i1e`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_i1e<T: Float>(x: T) -> Result<T, Error> {
    bessel_ine(1, x)
}

fn kn_value(m: u32, x: f64, scaled: bool) -> f64 {
    let s = k_scaled(m, x);
    if scaled { s } else { s * libm::exp(-x) }
}

/// Modified Bessel function of the second kind `K_n(x)` for `x > 0`. `K_{-n} = K_n`.
///
/// # Usage
///
/// The plain call is `bessel_kn(n, x)`: `n` is the integer order with `|n| <= 100000` and `x` is a dimensionless real. Valid range: finite `x` (`x > 0` for Y and K). Options: the scaled and fixed-order forms in the same module.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or negative `x` or `|n| > 100000`; [`Error::NoValue`] for
/// `x = 0` or an overflow (small `x`, large `n`).
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_kn(2, 1.0_f64).unwrap();
/// assert!((y - 1.624_838_898_635_177).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_kn`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_kn<T: Float>(n: i32, x: T) -> Result<T, Error> {
    let m = check_order(n)?;
    let xf = check_open_positive(x)?;
    finish(kn_value(m, xf, false))
}

/// Scaled `e^x K_n(x)` for `x > 0`; see [`bessel_kn`]. Does not underflow for large `x`.
///
/// # Usage
///
/// The plain call is `bessel_kne(n, x)`: `n` is the integer order with `|n| <= 100000` and `x` is a dimensionless real. Valid range: finite `x` (`x > 0` for Y and K). Options: the scaled and fixed-order forms in the same module.
///
/// # Errors
///
/// As [`bessel_kn`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_kne(0, 1000.0_f64).unwrap();
/// assert!((y - 0.039_628_321_600_754_22).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_kne`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_kne<T: Float>(n: i32, x: T) -> Result<T, Error> {
    let m = check_order(n)?;
    let xf = check_open_positive(x)?;
    finish(kn_value(m, xf, true))
}

/// `K_0(x)`; see [`bessel_kn`].
///
/// # Usage
///
/// The plain call is `bessel_k0(x)` with a dimensionless real `x` (the order is fixed in the name). Valid range: finite `x` (`x > 0` for Y and K). The general order is in the function with the ending `n`.
///
/// # Errors
///
/// As [`bessel_kn`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_k0(1.0_f64).unwrap();
/// assert!((y - 0.421_024_438_240_708_3).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_k0`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_k0<T: Float>(x: T) -> Result<T, Error> {
    bessel_kn(0, x)
}

/// `K_1(x)`; see [`bessel_kn`].
///
/// # Usage
///
/// The plain call is `bessel_k1(x)` with a dimensionless real `x` (the order is fixed in the name). Valid range: finite `x` (`x > 0` for Y and K). The general order is in the function with the ending `n`.
///
/// # Errors
///
/// As [`bessel_kn`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_k1(1.0_f64).unwrap();
/// assert!((y - 0.601_907_230_197_234_6).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_k1`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_k1<T: Float>(x: T) -> Result<T, Error> {
    bessel_kn(1, x)
}

/// Scaled `e^x K_0(x)`; see [`bessel_kne`].
///
/// # Usage
///
/// The plain call is `bessel_k0e(x)` with a dimensionless real `x` (the order is fixed in the name). Valid range: finite `x` (`x > 0` for Y and K). The general order is in the function with the ending `n`.
///
/// # Errors
///
/// As [`bessel_kne`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_k0e(1.0_f64).unwrap();
/// assert!((y - 1.144_463_079_806_894_8).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_k0e`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_k0e<T: Float>(x: T) -> Result<T, Error> {
    bessel_kne(0, x)
}

/// Scaled `e^x K_1(x)`; see [`bessel_kne`].
///
/// # Usage
///
/// The plain call is `bessel_k1e(x)` with a dimensionless real `x` (the order is fixed in the name). Valid range: finite `x` (`x > 0` for Y and K). The general order is in the function with the ending `n`.
///
/// # Errors
///
/// As [`bessel_kne`].
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::bessel_k1e(1.0_f64).unwrap();
/// assert!((y - 1.636_153_486_263_258).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_k1e`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
pub fn bessel_k1e<T: Float>(x: T) -> Result<T, Error> {
    bessel_kne(1, x)
}

// ---- spherical Bessel functions ----

const SPHERICAL_SMALL: f64 = 2.0;

/// `j_n(x)` for `0 < x <= 2` by the power series.
fn sph_series(n: u32, x: f64) -> f64 {
    let mut t = 1.0_f64;
    for j in 1..=n {
        t *= x / (2.0 * f64::from(j) + 1.0);
    }
    let (mut term, mut sum) = (t, t);
    let nf = f64::from(n);
    for k in 1..60_u32 {
        let kf = f64::from(k);
        term *= -0.5 * x * x / (kf * (2.0 * nf + 2.0 * kf + 1.0));
        sum += term;
        if term.abs() <= 1e-18 * sum.abs() {
            break;
        }
    }
    sum
}

fn sph_j_pos(n: u32, x: f64) -> f64 {
    if x <= 0.0 {
        return if n == 0 { 1.0 } else { 0.0 };
    }
    if x <= SPHERICAL_SMALL {
        return sph_series(n, x);
    }
    let (s, c) = (libm::sin(x), libm::cos(x));
    let (j0, j1) = (s / x, s / (x * x) - c / x);
    if f64::from(n) <= j_forward_limit(x) || n < 2 {
        return forward(n, x, j0, j1, 1.0, -1.0);
    }
    let mut hit = (0.0, 0);
    let refs = miller(x, start(n, x, false), 0, 1.0, -1.0, |k, v, r| {
        if k == n {
            hit = (v, r);
        }
    });
    norm(refs, [j0, j1]).apply(hit.0, hit.1)
}

fn sph_y_pos(n: u32, x: f64) -> f64 {
    let (s, c) = (libm::sin(x), libm::cos(x));
    forward(n, x, -c / x, -c / (x * x) - s / x, 1.0, -1.0)
}

/// Spherical Bessel function of the first kind `j_n(x) = sqrt(pi/(2x)) J_{n+1/2}(x)`, integer
/// `n >= 0`. `j_n(-x) = (-1)^n j_n(x)`. Near a zero only the absolute error is small.
///
/// # Usage
///
/// The plain call is `spherical_bessel_j(n, x)`: `n` is the order from 0 to 100000 and `x` is a dimensionless real. Valid range: finite `x` (`x > 0` for `y`). Options: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x` or `n > 100000`.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::spherical_bessel_j(2, 1.0_f64).unwrap();
/// assert!((y - 0.062_035_052_011_373_84).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#spherical_bessel_j`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn spherical_bessel_j<T: Float>(n: u32, x: T) -> Result<T, Error> {
    let m = check_order(i32::try_from(n).unwrap_or(i32::MAX))?;
    check_finite("x", x)?;
    let xf = x.to_f64();
    finish(i_sign(m, xf) * sph_j_pos(m, xf.abs()))
}

/// Spherical Bessel function of the second kind `y_n(x) = sqrt(pi/(2x)) Y_{n+1/2}(x)` for
/// `x > 0`, integer `n >= 0`.
///
/// # Usage
///
/// The plain call is `spherical_bessel_y(n, x)`: `n` is the order from 0 to 100000 and `x` is a dimensionless real. Valid range: finite `x` (`x > 0` for `y`). Options: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite or negative `x` or `n > 100000`; [`Error::NoValue`] for
/// `x = 0` or an overflow.
///
/// # Examples
///
/// ```
/// let y = ricemath_special::bessel::spherical_bessel_y(2, 1.0_f64).unwrap();
/// assert!((y + 3.605_017_566_159_969).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#spherical_bessel_y`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn spherical_bessel_y<T: Float>(n: u32, x: T) -> Result<T, Error> {
    let m = check_order(i32::try_from(n).unwrap_or(i32::MAX))?;
    let xf = check_open_positive(x)?;
    finish(sph_y_pos(m, xf))
}

// ---- all orders in one call ----

fn check_fill<T: Float>(x: T, len: usize) -> Result<(), Error> {
    if len > MAX_ORDER as usize + 1 {
        return Err(Error::InvalidInput {
            name: "out",
            reason: "at most 100001 orders",
        });
    }
    check_finite("x", x)
}

fn put<T: Float>(slot: &mut T, v: f64) -> Result<(), Error> {
    *slot = finish(v)?;
    Ok(())
}

fn order_of(k: usize) -> u32 {
    u32::try_from(k).unwrap_or(u32::MAX)
}

/// Series fill (`x <= 25`) of `J` (`alt`) or `I`, orders in increasing steps with one `h^n/n!`.
fn fill_series<T: Float>(x: f64, out: &mut [T], alt: bool, scale: f64) -> Result<(), Error> {
    let h = 0.5 * x;
    let mut t: Dd = (1.0, 0.0);
    for (k, slot) in out.iter_mut().enumerate() {
        if k > 0 {
            t = div(mul(t, (h, 0.0)), f64::from(order_of(k)));
        }
        put(slot, series(order_of(k), x, alt, t) * scale)?;
    }
    Ok(())
}

/// Backward fill of the orders at or above `from`, scaled by `post`.
fn fill_backward<T: Float>(
    x: f64,
    out: &mut [T],
    from: u32,
    kref: u32,
    sign: f64,
    truth: [f64; 2],
    post: f64,
) -> Result<(), Error> {
    let top = start(order_of(out.len().saturating_sub(1)), x, sign > 0.0);
    let refs = miller(x, top, kref, 0.0, sign, |_, _, _| {});
    let nm = norm(refs, truth);
    let mut status = Ok(());
    miller(x, top, kref, 0.0, sign, |k, v, r| {
        let idx = usize::try_from(k).unwrap_or(usize::MAX);
        if let Some(slot) = out.get_mut(idx).filter(|_| k >= from) {
            if let Err(e) = put(slot, nm.apply(v, r) * post) {
                status = Err(e);
            }
        }
    });
    status
}

/// Fills `out[k] = J_k(x)` for `k = 0..out.len()` (the work is done in the stable direction).
///
/// The plain call is `bessel_j_fill(x, &mut out)`; an empty `out` is allowed. The cost is
/// proportional to `max(out.len(), x)` when `x > 25`.
///
/// # Usage
///
/// The plain call is `bessel_j_fill(x, &mut out)`: `x` is dimensionless and `out` is the caller's slice, one value per order. Valid range: finite `x` (`x > 0` for the K forms) and at most 100001 orders. Options: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `x` or `out.len() > 100001`; [`Error::NoValue`] when
/// a value is not finite in `T`.
///
/// # Examples
///
/// ```
/// let mut out = [0.0_f64; 4];
/// ricemath_special::bessel::bessel_j_fill(1.0, &mut out).unwrap();
/// assert!((out[3] - 0.019_563_353_982_668_4).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_j_fill`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_j_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    check_fill(x, out.len())?;
    let xf = x.to_f64();
    let ax = xf.abs();
    if ax <= SERIES_LIMIT {
        fill_series(ax, out, true, 1.0)?;
    } else {
        let (Some((j0, _)), Some((j1, _))) = (jy_hankel(0, ax), jy_hankel(1, ax)) else {
            return finish::<T>(f64::NAN).map(|_| ());
        };
        let kf = floor_u32(libm::floor(j_forward_limit(ax)));
        let (mut prev, mut cur) = (j0, j1);
        let last = out.len().saturating_sub(1);
        for (k, slot) in out.iter_mut().enumerate().take(kf as usize + 2) {
            let v = match k {
                0 => j0,
                1 => j1,
                _ => {
                    let next = (2.0 * f64::from(order_of(k - 1)) / ax) * cur - prev;
                    prev = cur;
                    cur = next;
                    next
                }
            };
            put(slot, v)?;
        }
        if last > kf as usize + 1 {
            let (a, b) = (
                forward(kf, ax, j0, j1, 0.0, -1.0),
                forward(kf + 1, ax, j0, j1, 0.0, -1.0),
            );
            fill_backward(ax, out, kf + 2, kf, -1.0, [a, b], 1.0)?;
        }
    }
    if xf < 0.0 {
        for slot in out.iter_mut().skip(1).step_by(2) {
            *slot = T::ZERO - *slot;
        }
    }
    Ok(())
}

/// Fills `out[k] = Y_k(x)` for `k = 0..out.len()`, `x > 0`, by the forward recurrence.
///
/// # Usage
///
/// The plain call is `bessel_y_fill(x, &mut out)`: `x` is dimensionless and `out` is the caller's slice, one value per order. Valid range: finite `x` (`x > 0` for the K forms) and at most 100001 orders. Options: none.
///
/// # Errors
///
/// As [`bessel_yn`], plus [`Error::InvalidInput`] for `out.len() > 100001`.
///
/// # Examples
///
/// ```
/// let mut out = [0.0_f64; 3];
/// ricemath_special::bessel::bessel_y_fill(1.0, &mut out).unwrap();
/// assert!((out[2] + 1.650_682_606_816_254).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_y_fill`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_y_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    check_fill(x, out.len())?;
    let xf = check_open_positive(x)?;
    let (y0, y1) = if xf <= SERIES_LIMIT {
        y01_series(xf)
    } else {
        match (jy_hankel(0, xf), jy_hankel(1, xf)) {
            (Some(a), Some(b)) => (a.1, b.1),
            _ => return finish::<T>(f64::NAN).map(|_| ()),
        }
    };
    recur_fill(xf, out, (y0, y1), 0.0, -1.0, 1.0)
}

/// Forward fill from the orders 0 and 1.
fn recur_fill<T: Float>(
    x: f64,
    out: &mut [T],
    start01: (f64, f64),
    shift: f64,
    sign: f64,
    post: f64,
) -> Result<(), Error> {
    let (mut prev, mut cur) = start01;
    for (k, slot) in out.iter_mut().enumerate() {
        let v = match k {
            0 => prev,
            1 => cur,
            _ => {
                let next = ((2.0 * f64::from(order_of(k - 1)) + shift) / x) * cur + sign * prev;
                prev = cur;
                cur = next;
                next
            }
        };
        put(slot, v * post)?;
    }
    Ok(())
}

fn i_fill<T: Float>(x: T, out: &mut [T], scaled: bool) -> Result<(), Error> {
    check_fill(x, out.len())?;
    let xf = x.to_f64();
    let ax = xf.abs();
    let post = |s: f64| if scaled { s } else { exp_up(s, ax) };
    if ax <= SERIES_LIMIT {
        fill_series(ax, out, false, libm::exp(-ax))?;
        if !scaled {
            for slot in out.iter_mut() {
                put(slot, exp_up(slot.to_f64(), ax))?;
            }
        }
    } else if ax > HANKEL_FILL_LIMIT && small_order(order_of(out.len().saturating_sub(1)), ax) {
        // Large `x`: the Hankel series of each order (error below its last term, which is
        // under 1e-16 relative for `x > 1e4` and `n^2 <= 3x`). The backward run would start at
        // `sqrt(80 x)` terms, which is capped at 4e9 steps and takes seconds.
        for (k, slot) in out.iter_mut().enumerate() {
            let Some(v) = i_hankel(order_of(k), ax) else {
                return finish::<T>(f64::NAN).map(|_| ());
            };
            put(slot, v)?;
        }
        if !scaled {
            for slot in out.iter_mut() {
                put(slot, post(slot.to_f64()))?;
            }
        }
    } else {
        let (Some(a), Some(b)) = (i_hankel(0, ax), i_hankel(1, ax)) else {
            return finish::<T>(f64::NAN).map(|_| ());
        };
        fill_backward(ax, out, 0, 0, 1.0, [a, b], 1.0)?;
        if !scaled {
            for slot in out.iter_mut() {
                put(slot, post(slot.to_f64()))?;
            }
        }
    }
    if xf < 0.0 {
        for slot in out.iter_mut().skip(1).step_by(2) {
            *slot = T::ZERO - *slot;
        }
    }
    Ok(())
}

/// Fills `out[k] = I_k(x)` for `k = 0..out.len()` by the backward recurrence.
///
/// # Usage
///
/// The plain call is `bessel_i_fill(x, &mut out)`: `x` is dimensionless and `out` is the caller's slice, one value per order. Valid range: finite `x` (`x > 0` for the K forms) and at most 100001 orders. Options: none.
///
/// # Errors
///
/// As [`bessel_in`], plus [`Error::InvalidInput`] for `out.len() > 100001`.
///
/// # Examples
///
/// ```
/// let mut out = [0.0_f64; 3];
/// ricemath_special::bessel::bessel_i_fill(1.0, &mut out).unwrap();
/// assert!((out[2] - 0.135_747_669_767_038_3).abs() < 1e-14);
/// ```
///
/// For `x > 1e4` and `n^2 <= 3x` each order is the Hankel series (no backward run), so the cost
/// is linear in the order count; the unscaled form returns its overflow error at once for large `x`.
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_i_fill`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_i_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    i_fill(x, out, false)
}

/// Fills `out[k] = e^{-|x|} I_k(x)`; see [`bessel_i_fill`].
///
/// # Usage
///
/// The plain call is `bessel_ie_fill(x, &mut out)`: `x` is dimensionless and `out` is the caller's slice, one value per order. Valid range: finite `x` (`x > 0` for the K forms) and at most 100001 orders. Options: none.
///
/// # Errors
///
/// As [`bessel_i_fill`] (no overflow for large `x`).
///
/// # Examples
///
/// ```
/// let mut out = [0.0_f64; 2];
/// ricemath_special::bessel::bessel_ie_fill(1000.0, &mut out).unwrap();
/// assert!((out[0] - 0.012_617_240_455_891_26).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_ie_fill`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_ie_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    i_fill(x, out, true)
}

fn k_fill<T: Float>(x: T, out: &mut [T], scaled: bool) -> Result<(), Error> {
    check_fill(x, out.len())?;
    let xf = check_open_positive(x)?;
    let post = if scaled { 1.0 } else { libm::exp(-xf) };
    let (k0, k1) = if out.len() > 1 {
        (k_scaled01(false, xf), k_scaled01(true, xf))
    } else {
        (k_scaled01(false, xf), 0.0)
    };
    recur_fill(xf, out, (k0, k1), 0.0, 1.0, post)
}

/// Fills `out[k] = K_k(x)` for `k = 0..out.len()`, `x > 0`, by the forward recurrence.
///
/// # Usage
///
/// The plain call is `bessel_k_fill(x, &mut out)`: `x` is dimensionless and `out` is the caller's slice, one value per order. Valid range: finite `x` (`x > 0` for the K forms) and at most 100001 orders. Options: none.
///
/// # Errors
///
/// As [`bessel_kn`], plus [`Error::InvalidInput`] for `out.len() > 100001`.
///
/// # Examples
///
/// ```
/// let mut out = [0.0_f64; 3];
/// ricemath_special::bessel::bessel_k_fill(1.0, &mut out).unwrap();
/// assert!((out[2] - 1.624_838_898_635_177).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_k_fill`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_k_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    k_fill(x, out, false)
}

/// Fills `out[k] = e^x K_k(x)`; see [`bessel_k_fill`].
///
/// # Usage
///
/// The plain call is `bessel_ke_fill(x, &mut out)`: `x` is dimensionless and `out` is the caller's slice, one value per order. Valid range: finite `x` (`x > 0` for the K forms) and at most 100001 orders. Options: none.
///
/// # Errors
///
/// As [`bessel_k_fill`].
///
/// # Examples
///
/// ```
/// let mut out = [0.0_f64; 2];
/// ricemath_special::bessel::bessel_ke_fill(1000.0, &mut out).unwrap();
/// assert!((out[0] - 0.039_628_321_600_754_22).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_jn`]: `J` of any integer order.
/// - [`bessel_yn`]: `Y` of any integer order.
/// - [`bessel_in`]: `I` of any integer order.
///
/// # References
///
/// Method: `docs/methods/bessel.md#bessel_ke_fill`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_ke_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    k_fill(x, out, true)
}

#[rustfmt::skip]
#[path = "generated/bessel.rs"]
mod forms;
pub use forms::*;
