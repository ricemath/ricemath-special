//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! The plain functions of the crate do not change. A `_u` function takes one [`Measured`] number
//! (a value and a standard deviation) for each real input, in the order of the plain function, and
//! gives an [`Uncertain`] result. The value has the bits of the plain result. The standard
//! deviation comes from the exact first derivative: `std_dev = |g| * u` for one input.
//! A `_propagate` function takes arrays and an optional correlation matrix and gives the gradient.

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// A measured number: a value and its standard deviation.
///
/// # Usage
///
/// Make one with [`Measured::new`] or, for an exact number, [`Measured::exact`].
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = Measured::new(0.5_f64, 0.01).unwrap();
/// assert_eq!(m.value(), 0.5);
/// assert!(Measured::new(0.5_f64, -1.0).is_err());
/// ```
///
/// # See also
///
/// [`Uncertain`]: the result of a `_u` call.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number. The value is not checked here: the function that gets it checks the range.
    ///
    /// # Usage
    ///
    /// `std_dev` has the unit of the value. For a temperature it is a difference.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_special::uncertain::Measured;
    /// assert_eq!(Measured::new(1.0_f64, 0.0).unwrap().std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`].
    ///
    /// # Errors
    ///
    /// `BadStdDev` when `std_dev` is negative, infinite or NaN.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev >= T::ZERO && std_dev.is_finite() {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number: the standard deviation is 0.
    ///
    /// # Usage
    ///
    /// Use it for an input that has no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_special::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`].
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// Read the nominal value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_special::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`].
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Read the standard deviation.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_special::uncertain::Measured;
    /// assert_eq!(Measured::new(2.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::value`].
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// The result of a `_u` call: value, standard deviation and an optional warning.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value, with the bits of the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: Float> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        match self.warning {
            Some(w) => write!(f, " (warning: {w})"),
            None => Ok(()),
        }
    }
}

/// An output that has no valid standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of an uncertain call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The name of the input, or empty.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call failed.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` call with one output: the output and the full gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivative of the output with respect to each input.
    pub gradient: [T; N],
}

fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(f64::NAN)
}

fn put<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(c) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *c = v;
    }
}

/// Check a correlation matrix: symmetric, unit diagonal, positive semidefinite.
pub(crate) fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        if (at(r, i, i) - 1.0).abs() > 1e-12 {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            if !((at(r, i, j) - at(r, j, i)).abs() <= 1e-12 && at(r, i, j).abs() <= 1.0 + 1e-12) {
                return bad("is not symmetric or has an entry outside [-1, 1]");
            }
        }
    }
    // LDL^T without pivoting: `l` holds the unit lower factor below the diagonal and D on it.
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut dj = at(r, j, j);
        for k in 0..j {
            dj -= at(&l, j, k) * at(&l, j, k) * at(&l, k, k);
        }
        if dj < -1e-12 {
            return bad("is not positive semidefinite");
        }
        let dj = if dj < 1e-12 { 0.0 } else { dj };
        put(&mut l, j, j, dj);
        for i in (j + 1)..N {
            let mut s = at(r, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k) * at(&l, k, k);
            }
            if dj == 0.0 {
                if s.abs() > 1e-9 {
                    return bad("is not positive semidefinite");
                }
            } else {
                put(&mut l, i, j, s / dj);
            }
        }
    }
    Ok(())
}

/// How a one-input function is differentiated and limited.
pub(crate) struct Rule {
    /// The derivative from the input and the plain result, both as `f64`.
    pub deriv: fn(f64, f64) -> f64,
    /// The plain function in `f64`: an `f32` call calculates the slope from the `f64` result.
    pub plain64: fn(f64) -> Result<f64, Error>,
    /// The name and the open range of the input, when it has one.
    pub range: Option<(&'static str, f64, f64)>,
    /// The function has poles at the nonpositive integers.
    pub poles: bool,
}

const NO_SLOPE: Unavailable = Unavailable {
    reason: "slope of the output with respect to x is not finite",
};
const POLE: Unavailable = Unavailable {
    reason: "x is within 2 std_dev of a pole at a nonpositive integer",
};

fn check_sd<T: Float>(name: &'static str, s: T) -> Result<(), UncertainError> {
    if s >= T::ZERO && s.is_finite() {
        Ok(())
    } else {
        Err(UncertainError::BadStdDev { input: name })
    }
}

/// The derivative of the output with respect to the input, from the rule, in `f64`.
fn slope<T: Float>(
    x: T,
    s: T,
    plain: fn(T) -> Result<T, Error>,
    rule: &Rule,
) -> Result<(T, f64), UncertainError> {
    let y = plain(x)?;
    let (xv, sv) = (x.to_f64(), s.to_f64());
    if rule.poles && sv > 0.0 {
        let n = xv.round();
        if n <= 0.0 && (xv - n).abs() <= 2.0 * sv {
            return Err(UncertainError::Unavailable(POLE));
        }
    }
    let y64 = if T::MANTISSA_DIGITS > 24 {
        y.to_f64()
    } else {
        (rule.plain64)(xv)?
    };
    let g = (rule.deriv)(xv, y64);
    Ok((y, g))
}

/// Run a one-input `_u` function.
pub(crate) fn unary<T: Float>(
    x: Measured<T>,
    plain: fn(T) -> Result<T, Error>,
    rule: &Rule,
) -> Result<Uncertain<T>, UncertainError> {
    let (y, g) = slope(x.value, x.std_dev, plain, rule)?;
    if x.std_dev == T::ZERO {
        return Ok(Uncertain {
            value: y,
            std_dev: T::ZERO,
            warning: None,
        });
    }
    let sd = T::from_f64(g.abs() * x.std_dev.to_f64());
    if !g.is_finite() || !sd.is_finite() {
        return Err(UncertainError::Unavailable(NO_SLOPE));
    }
    let (xv, sv) = (x.value.to_f64(), x.std_dev.to_f64());
    let warning = match rule.range {
        Some((name, lo, hi)) if xv - 2.0 * sv <= lo || xv + 2.0 * sv >= hi => Some(Warning {
            kind: WarningKind::NearLimit,
            input: name,
        }),
        _ => None,
    };
    Ok(Uncertain {
        value: y,
        std_dev: sd,
        warning,
    })
}

/// Run a one-input `_propagate` function.
pub(crate) fn unary_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    plain: fn(T) -> Result<T, Error>,
    rule: &Rule,
) -> Result<Propagated<T, 1>, UncertainError> {
    check_sd("x", std_dev[0])?;
    if let Some(r) = correlation {
        check_correlation(&[[r[0][0].to_f64()]])?;
    }
    let (y, g) = slope(value[0], std_dev[0], plain, rule)?;
    if !g.is_finite() {
        return Err(UncertainError::Unavailable(NO_SLOPE));
    }
    let sd = T::from_f64(g.abs() * std_dev[0].to_f64());
    if !sd.is_finite() {
        return Err(UncertainError::Unavailable(NO_SLOPE));
    }
    let out = unary(Measured::new(value[0], std_dev[0])?, plain, rule)?;
    Ok(Propagated {
        output: Uncertain {
            value: y,
            std_dev: sd,
            warning: out.warning,
        },
        gradient: [T::from_f64(g)],
    })
}

/// How an N-input function is differentiated and limited.
pub(crate) struct NRule<const N: usize> {
    /// The names of the inputs.
    pub names: [&'static str; N],
    /// The open lower limit of each input (`-inf` for none).
    pub lo: [f64; N],
    /// The open upper limit of each input (`inf` for none).
    pub hi: [f64; N],
    /// The plain function in `f64`: an `f32` call calculates the slope from the `f64` result.
    pub plain64: fn([f64; N]) -> Result<f64, Error>,
    /// The partial derivatives from the inputs and the plain result, as `f64`.
    pub grad: fn(&[f64; N], f64) -> [f64; N],
}

const NO_SLOPE_N: Unavailable = Unavailable {
    reason: "slope of the output with respect to an input with std_dev > 0 is not finite",
};

fn get<T: Copy, const N: usize>(a: &[T; N], i: usize) -> Option<T> {
    a.get(i).copied()
}

/// Run an N-input `_propagate` function. `_u` calls it with `corr = None` and drops the gradient.
pub(crate) fn nary<T: Float, const N: usize>(
    value: [T; N],
    std_dev: [T; N],
    corr: Option<[[T; N]; N]>,
    plain: fn([T; N]) -> Result<T, Error>,
    rule: &NRule<N>,
) -> Result<Propagated<T, N>, UncertainError> {
    for i in 0..N {
        if let (Some(s), Some(&name)) = (get(&std_dev, i), rule.names.get(i)) {
            check_sd(name, s)?;
        }
    }
    let mut r = [[0.0_f64; N]; N];
    for i in 0..N {
        put(&mut r, i, i, 1.0);
    }
    if let Some(c) = corr {
        for i in 0..N {
            for j in 0..N {
                let v = c
                    .get(i)
                    .and_then(|row| row.get(j))
                    .map_or(f64::NAN, |x| x.to_f64());
                put(&mut r, i, j, v);
            }
        }
        check_correlation(&r)?;
    }
    let y = plain(value)?;
    let mut v64 = [0.0_f64; N];
    let mut s64 = [0.0_f64; N];
    for (i, (v, s)) in v64.iter_mut().zip(s64.iter_mut()).enumerate() {
        *v = get(&value, i).map_or(f64::NAN, Float::to_f64);
        *s = get(&std_dev, i).map_or(f64::NAN, Float::to_f64);
    }
    let y64 = if T::MANTISSA_DIGITS > 24 {
        y.to_f64()
    } else {
        (rule.plain64)(v64)?
    };
    let g = (rule.grad)(&v64, y64);
    let mut gradient = [T::ZERO; N];
    let mut var = 0.0_f64;
    let mut warning = None;
    for i in 0..N {
        let (gi, si) = (get(&g, i).unwrap_or(f64::NAN), get(&s64, i).unwrap_or(0.0));
        if si > 0.0 && !gi.is_finite() {
            return Err(UncertainError::Unavailable(NO_SLOPE_N));
        }
        if let Some(c) = gradient.get_mut(i) {
            *c = T::from_f64(gi);
        }
        if warning.is_none() {
            let vi = get(&v64, i).unwrap_or(0.0);
            let lo = get(&rule.lo, i).unwrap_or(f64::NEG_INFINITY);
            let hi = get(&rule.hi, i).unwrap_or(f64::INFINITY);
            if si > 0.0 && (vi - 2.0 * si <= lo || vi + 2.0 * si >= hi) {
                warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: get(&rule.names, i).unwrap_or(""),
                });
            }
        }
    }
    for i in 0..N {
        for j in 0..N {
            let (si, sj) = (get(&s64, i).unwrap_or(0.0), get(&s64, j).unwrap_or(0.0));
            if si > 0.0 && sj > 0.0 {
                var +=
                    get(&g, i).unwrap_or(0.0) * get(&g, j).unwrap_or(0.0) * si * sj * at(&r, i, j);
            }
        }
    }
    let sd = T::from_f64(var.max(0.0)).sqrt();
    if !sd.is_finite() {
        return Err(UncertainError::Unavailable(NO_SLOPE_N));
    }
    Ok(Propagated {
        output: Uncertain {
            value: y,
            std_dev: sd,
            warning,
        },
        gradient,
    })
}

/// Run an N-input `_u` function (inputs not correlated).
pub(crate) fn nary_u<T: Float, const N: usize>(
    x: [Measured<T>; N],
    plain: fn([T; N]) -> Result<T, Error>,
    rule: &NRule<N>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = x.map(|m| m.value());
    let std_dev = x.map(|m| m.std_dev());
    Ok(nary(value, std_dev, None, plain, rule)?.output)
}
