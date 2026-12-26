//! Zeros of the Bessel functions `J_n`, `Y_n` and `J_n'` of whole-number order `n`.
//!
//! Functions: [`bessel_j_zero`], [`bessel_y_zero`], [`bessel_j_prime_zero`], [`bessel_j_zeros`].
//! Order `0 <= n <= 100` and zero index `1 <= k <= 1000` are supported; outside this region
//! the functions give an error "not supported". The zeros are dimensionless real numbers.
//!
//! Convention: the zeros are positive and counted from 1. For `n = 0` the zero of `J_0'` at
//! `x = 0` is not counted, so the first zero of `J_0'` is `3.8317059702075123` (this is `j_{1,1}`);
//! other libraries differ here.
//!
//! Method (written from the equations of the task; no library code was read):
//!
//! ```text
//! first zero          a table made by tools/oracle/gen_bessel_zeros.py (mpmath, the oracle only)
//! next zero           consecutive zeros of one function are more than 2.4 apart (task text), so from
//!                     the last zero z the function is scanned from z + 2 in steps of 1/2 until its
//!                     sign changes; this brackets the next zero
//! refine              Newton steps kept inside the bracket (bisection when a step leaves it), until
//!                     the step is below half an ulp
//! derivative          J_n' = J_{n-1} - (n/x) J_n  (J_0' = -J_1), the same for Y; the
//!                     second derivative at a zero of J_n' is -(1 - n^2/x^2) J_n  (Bessel equation)
//! ```
//!
//! A zero is a constant, so there is no `_u` (uncertainty) form: it has no input to propagate
//! an uncertainty from. The `f32` forms are the same generic functions with `T = f32`.
//! Citation: the task text (`read: via`); the method is derived and was not read in a source.

use crate::bessel::{bessel_jn, bessel_yn};
use crate::bessel_zeros_table::{FIRST_J, FIRST_JP, FIRST_Y};
use crate::error::Error;
use crate::float::Float;

const N_MAX: u32 = 100;
const K_MAX: u32 = 1000;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    J,
    Y,
    Jp,
}

fn not_supported(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "not supported: outside n <= 100, 1 <= k <= 1000",
    }
}

fn check_n(n: u32) -> Result<(), Error> {
    if n > N_MAX {
        return Err(not_supported("n"));
    }
    Ok(())
}

fn check_k(k: u32) -> Result<(), Error> {
    if k == 0 || k > K_MAX {
        return Err(not_supported("k"));
    }
    Ok(())
}

/// `J_n` or `Y_n` at `x`.
fn base(kind: Kind, n: u32, x: f64) -> Result<f64, Error> {
    if kind == Kind::Y {
        bessel_yn(i32::try_from(n).unwrap_or(i32::MAX), x)
    } else {
        bessel_jn(i32::try_from(n).unwrap_or(i32::MAX), x)
    }
}

/// `J_n'` or `Y_n'` at `x`, given the value `v` of `J_n` or `Y_n`.
fn derivative(kind: Kind, n: u32, x: f64, v: f64) -> Result<f64, Error> {
    if n == 0 {
        return Ok(-base(kind, 1, x)?);
    }
    let lower = base(kind, n - 1, x)?;
    Ok(lower - f64::from(n) / x * v)
}

/// The function whose zero is wanted, and its derivative.
fn eval(kind: Kind, n: u32, x: f64) -> Result<(f64, f64), Error> {
    let v = base(kind, n, x)?;
    match kind {
        Kind::J | Kind::Y => {
            let d = derivative(kind, n, x, v)?;
            Ok((v, d))
        }
        Kind::Jp => {
            let d = derivative(Kind::J, n, x, v)?;
            let nx = f64::from(n) / x;
            Ok((d, -d / x - (1.0 - nx * nx) * v))
        }
    }
}

fn value_of(kind: Kind, n: u32, x: f64) -> Result<f64, Error> {
    Ok(eval(kind, n, x)?.0)
}

/// Refines a zero inside `[a, b]`; `sa` is the sign of the function at `a`.
fn refine(kind: Kind, n: u32, mut a: f64, mut b: f64, sa: bool) -> Result<f64, Error> {
    let mut x = f64::midpoint(a, b);
    for _ in 0..200 {
        let (f, df) = eval(kind, n, x)?;
        if f == 0.0 {
            return Ok(x);
        }
        if (f > 0.0) == sa {
            a = x;
        } else {
            b = x;
        }
        let mut next = x - f / df;
        if !(next > a && next < b) {
            next = f64::midpoint(a, b);
        }
        if (next - x).abs() <= 1.1e-16 * x || (b - a) <= 2.2e-16 * b {
            return Ok(next);
        }
        x = next;
    }
    Err(Error::NoConvergence {
        reason: "the zero refinement did not converge",
    })
}

/// The zero after `z` (the previous zero).
fn next_zero(kind: Kind, n: u32, z: f64) -> Result<f64, Error> {
    let mut a = z + 2.0;
    let fa = value_of(kind, n, a)?;
    let sa = fa > 0.0;
    for _ in 0..400 {
        let b = a + 0.5;
        let fb = value_of(kind, n, b)?;
        if (fb > 0.0) != sa {
            return refine(kind, n, a, b, sa);
        }
        a = b;
    }
    Err(Error::NoConvergence {
        reason: "no sign change found",
    })
}

fn first_zero(kind: Kind, n: u32) -> f64 {
    let i = n as usize;
    match kind {
        Kind::J => FIRST_J.get(i).copied().unwrap_or(f64::NAN),
        Kind::Y => FIRST_Y.get(i).copied().unwrap_or(f64::NAN),
        Kind::Jp => FIRST_JP.get(i).copied().unwrap_or(f64::NAN),
    }
}

fn zero_k(kind: Kind, n: u32, k: u32) -> Result<f64, Error> {
    let mut z = first_zero(kind, n);
    for _ in 1..k {
        z = next_zero(kind, n, z)?;
    }
    Ok(z)
}

/// The `k`-th positive zero `j_{n,k}` of the Bessel function `J_n` (dimensionless).
///
/// Valid for the order `n <= 100` and the index `1 <= k <= 1000`; `j_{0,1} = 2.404825557695773`.
///
/// # Usage
///
/// The plain call is `bessel_j_zero(n, k)`: `n` is the order from 0 to 100 and `k` is the zero index from 1 to 1000. Valid range: as given. Options: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] ("not supported") for `n > 100`, `k = 0` or `k > 1000`.
///
/// # Examples
///
/// ```
/// let z = ricemath_special::bessel_zeros::bessel_j_zero::<f64>(0, 1).unwrap();
/// assert!((z - 2.404_825_557_695_773).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_y_zero`]: zeros of `Y_n`.
/// - [`bessel_j_prime_zero`]: zeros of `J_n'`.
/// - [`bessel_j_zeros`]: the first zeros in one call.
///
/// # References
///
/// Method: `docs/methods/bessel_zeros.md#bessel_j_zero`. Sources (a locator is written only if it was read):
///
/// - Project owner (2026), Task text that asked for the real-order Bessel functions and their zeros; it quotes DLMF equations 10.2.2, 10.2.3, 10.25.2, 10.27.2, 10.27.3 and the zero spacing above 2.4 (locator: missing; not read; role: algorithm)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_j_zero<T: Float>(n: u32, k: u32) -> Result<T, Error> {
    check_n(n)?;
    check_k(k)?;
    Ok(T::from_f64(zero_k(Kind::J, n, k)?))
}

/// The `k`-th positive zero `y_{n,k}` of the Bessel function `Y_n` (dimensionless).
///
/// Valid for the order `n <= 100` and the index `1 <= k <= 1000`; `y_{0,1} = 0.8935769662791675`.
///
/// # Usage
///
/// The plain call is `bessel_y_zero(n, k)`: `n` is the order from 0 to 100 and `k` is the zero index from 1 to 1000. Valid range: as given. Options: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] ("not supported") for `n > 100`, `k = 0` or `k > 1000`.
///
/// # Examples
///
/// ```
/// let z = ricemath_special::bessel_zeros::bessel_y_zero::<f64>(0, 1).unwrap();
/// assert!((z - 0.893_576_966_279_167_5).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_j_zero`]: zeros of `J_n`.
/// - [`bessel_j_prime_zero`]: zeros of `J_n'`.
///
/// # References
///
/// Method: `docs/methods/bessel_zeros.md#bessel_y_zero`. Sources (a locator is written only if it was read):
///
/// - Project owner (2026), Task text that asked for the real-order Bessel functions and their zeros; it quotes DLMF equations 10.2.2, 10.2.3, 10.25.2, 10.27.2, 10.27.3 and the zero spacing above 2.4 (locator: missing; not read; role: algorithm)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_y_zero<T: Float>(n: u32, k: u32) -> Result<T, Error> {
    check_n(n)?;
    check_k(k)?;
    Ok(T::from_f64(zero_k(Kind::Y, n, k)?))
}

/// The `k`-th positive zero of the derivative `J_n'` (dimensionless).
///
/// Valid for the order `n <= 100` and the index `1 <= k <= 1000`. For `n = 0` the zero at
/// `x = 0` is not counted, so the first zero is `3.8317059702075123` (`j_{1,1}`); libraries differ here.
///
/// # Usage
///
/// The plain call is `bessel_j_prime_zero(n, k)`: `n` is the order from 0 to 100 and `k` is the zero index from 1 to 1000. Valid range: as given. Options: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] ("not supported") for `n > 100`, `k = 0` or `k > 1000`.
///
/// # Examples
///
/// ```
/// let z = ricemath_special::bessel_zeros::bessel_j_prime_zero::<f64>(1, 1).unwrap();
/// assert!((z - 1.841_183_781_340_659_3).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`bessel_j_zero`]: zeros of `J_n`.
/// - [`bessel_y_zero`]: zeros of `Y_n`.
///
/// # References
///
/// Method: `docs/methods/bessel_zeros.md#bessel_j_prime_zero`. Sources (a locator is written only if it was read):
///
/// - Project owner (2026), Task text that asked for the real-order Bessel functions and their zeros; it quotes DLMF equations 10.2.2, 10.2.3, 10.25.2, 10.27.2, 10.27.3 and the zero spacing above 2.4 (locator: missing; not read; role: algorithm)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_j_prime_zero<T: Float>(n: u32, k: u32) -> Result<T, Error> {
    check_n(n)?;
    check_k(k)?;
    Ok(T::from_f64(zero_k(Kind::Jp, n, k)?))
}

/// Fills `out` with the first `out.len()` positive zeros of `J_n` (dimensionless).
///
/// Valid for `n <= 100` and `out.len() <= 1000`; an empty slice is valid and does nothing.
/// One pass: it costs less than calling [`bessel_j_zero`] for each index.
///
/// # Usage
///
/// The plain call is `bessel_j_zeros(n, out)`: `n` is the order from 0 to 100 and `out` is the slice to fill (no allocation). Valid range: as given. Options: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] ("not supported") for `n > 100` or `out.len() > 1000`.
///
/// # Examples
///
/// ```
/// let mut z = [0.0_f64; 3];
/// ricemath_special::bessel_zeros::bessel_j_zeros(0, &mut z).unwrap();
/// assert!((z[2] - 8.653_727_912_911_012).abs() < 1e-13);
/// ```
///
/// # See also
///
/// - [`bessel_j_zero`]: one zero.
///
/// # References
///
/// Method: `docs/methods/bessel_zeros.md#bessel_j_zeros`. Sources (a locator is written only if it was read):
///
/// - Project owner (2026), Task text that asked for the real-order Bessel functions and their zeros; it quotes DLMF equations 10.2.2, 10.2.3, 10.25.2, 10.27.2, 10.27.3 and the zero spacing above 2.4 (locator: missing; not read; role: algorithm)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
pub fn bessel_j_zeros<T: Float>(n: u32, out: &mut [T]) -> Result<(), Error> {
    check_n(n)?;
    if out.len() > K_MAX as usize {
        return Err(not_supported("out"));
    }
    let mut z = 0.0;
    for (i, slot) in out.iter_mut().enumerate() {
        z = if i == 0 {
            first_zero(Kind::J, n)
        } else {
            next_zero(Kind::J, n, z)?
        };
        *slot = T::from_f64(z);
    }
    Ok(())
}
