// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Generated uncertainty forms for independent inputs.
use crate::Float;
use crate::numeric_slope::std_devs;
use crate::uncertain::UncertainError;
use num_core::measured::{Measured, Uncertain};

/// [`airy_ai`](crate::airy::airy_ai) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::airy_ai_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`airy_ai`](crate::airy::airy_ai).
pub fn airy_ai_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::airy::airy_ai,
        &crate::uncertain::Rule {
            deriv: |x, _y| crate::airy::airy_aip(x).unwrap_or(f64::NAN),
            plain64: crate::airy::airy_ai,
            range: None,
            poles: false,
        },
    )
}

/// [`airy_aip`](crate::airy::airy_aip) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::airy_aip_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`airy_aip`](crate::airy::airy_aip).
pub fn airy_aip_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::airy::airy_aip,
        &crate::uncertain::Rule {
            deriv: |x, _y| crate::airy::airy_ai(x).map(|v| x * v).unwrap_or(f64::NAN),
            plain64: crate::airy::airy_aip,
            range: None,
            poles: false,
        },
    )
}

/// [`airy_bi`](crate::airy::airy_bi) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::airy_bi_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`airy_bi`](crate::airy::airy_bi).
pub fn airy_bi_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::airy::airy_bi,
        &crate::uncertain::Rule {
            deriv: |x, _y| crate::airy::airy_bip(x).unwrap_or(f64::NAN),
            plain64: crate::airy::airy_bi,
            range: None,
            poles: false,
        },
    )
}

/// [`airy_bip`](crate::airy::airy_bip) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::airy_bip_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`airy_bip`](crate::airy::airy_bip).
pub fn airy_bip_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::airy::airy_bip,
        &crate::uncertain::Rule {
            deriv: |x, _y| crate::airy::airy_bi(x).map(|v| x * v).unwrap_or(f64::NAN),
            plain64: crate::airy::airy_bip,
            range: None,
            poles: false,
        },
    )
}

/// [`airy_aie`](crate::airy::airy_aie) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::airy_aie_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`airy_aie`](crate::airy::airy_aie).
pub fn airy_aie_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::airy::airy_aie,
        &crate::uncertain::Rule {
            deriv: |x, y| {
                crate::airy::airy_aipe(x)
                    .map(|v| v + libm::sqrt(x) * y)
                    .unwrap_or(f64::NAN)
            },
            plain64: crate::airy::airy_aie,
            range: Some(("x", 0.0, f64::INFINITY)),
            poles: false,
        },
    )
}

/// [`airy_aipe`](crate::airy::airy_aipe) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::airy_aipe_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`airy_aipe`](crate::airy::airy_aipe).
pub fn airy_aipe_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::airy::airy_aipe,
        &crate::uncertain::Rule {
            deriv: |x, y| {
                crate::airy::airy_aie(x)
                    .map(|v| x * v + libm::sqrt(x) * y)
                    .unwrap_or(f64::NAN)
            },
            plain64: crate::airy::airy_aipe,
            range: Some(("x", 0.0, f64::INFINITY)),
            poles: false,
        },
    )
}

/// [`airy_bie`](crate::airy::airy_bie) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::airy_bie_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`airy_bie`](crate::airy::airy_bie).
pub fn airy_bie_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::airy::airy_bie,
        &crate::uncertain::Rule {
            deriv: |x, y| {
                crate::airy::airy_bipe(x)
                    .map(|v| v - libm::sqrt(x) * y)
                    .unwrap_or(f64::NAN)
            },
            plain64: crate::airy::airy_bie,
            range: Some(("x", 0.0, f64::INFINITY)),
            poles: false,
        },
    )
}

/// [`airy_bipe`](crate::airy::airy_bipe) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::airy_bipe_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`airy_bipe`](crate::airy::airy_bipe).
pub fn airy_bipe_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::airy::airy_bipe,
        &crate::uncertain::Rule {
            deriv: |x, y| {
                crate::airy::airy_bie(x)
                    .map(|v| x * v - libm::sqrt(x) * y)
                    .unwrap_or(f64::NAN)
            },
            plain64: crate::airy::airy_bipe,
            range: Some(("x", 0.0, f64::INFINITY)),
            poles: false,
        },
    )
}

/// [`bessel_jn`](crate::bessel::bessel_jn) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_jn_u(2, m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_jn`](crate::bessel::bessel_jn).
pub fn bessel_jn_u<T: Float>(n: i32, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::bessel::bessel_jn(n, x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::bessel::bessel_jn::<f64>(n, *x).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`bessel_j0`](crate::bessel::bessel_j0) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_j0_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_j0`](crate::bessel::bessel_j0).
pub fn bessel_j0_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::bessel::bessel_j0,
        &crate::uncertain::Rule {
            deriv: |x, _y| crate::bessel::bessel_j1(x).map(|v| -v).unwrap_or(f64::NAN),
            plain64: crate::bessel::bessel_j0,
            range: None,
            poles: false,
        },
    )
}

/// [`bessel_j1`](crate::bessel::bessel_j1) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_j1_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_j1`](crate::bessel::bessel_j1).
pub fn bessel_j1_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::bessel::bessel_j1,
        &crate::uncertain::Rule {
            deriv: |x, y| {
                crate::bessel::bessel_j0(x)
                    .map(|v| if x == 0.0 { 0.5 } else { v - y / x })
                    .unwrap_or(f64::NAN)
            },
            plain64: crate::bessel::bessel_j1,
            range: None,
            poles: false,
        },
    )
}

/// [`bessel_yn`](crate::bessel::bessel_yn) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_yn_u(2, m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_yn`](crate::bessel::bessel_yn).
pub fn bessel_yn_u<T: Float>(n: i32, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::bessel::bessel_yn(n, x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::bessel::bessel_yn::<f64>(n, *x).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`bessel_y0`](crate::bessel::bessel_y0) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_y0_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_y0`](crate::bessel::bessel_y0).
pub fn bessel_y0_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::bessel::bessel_y0,
        &crate::uncertain::Rule {
            deriv: |x, _y| crate::bessel::bessel_y1(x).map(|v| -v).unwrap_or(f64::NAN),
            plain64: crate::bessel::bessel_y0,
            range: Some(("x", 0.0, f64::INFINITY)),
            poles: false,
        },
    )
}

/// [`bessel_y1`](crate::bessel::bessel_y1) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_y1_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_y1`](crate::bessel::bessel_y1).
pub fn bessel_y1_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::bessel::bessel_y1,
        &crate::uncertain::Rule {
            deriv: |x, y| {
                crate::bessel::bessel_y0(x)
                    .map(|v| v - y / x)
                    .unwrap_or(f64::NAN)
            },
            plain64: crate::bessel::bessel_y1,
            range: Some(("x", 0.0, f64::INFINITY)),
            poles: false,
        },
    )
}

/// [`bessel_in`](crate::bessel::bessel_in) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_in_u(2, m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_in`](crate::bessel::bessel_in).
pub fn bessel_in_u<T: Float>(n: i32, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::bessel::bessel_in(n, x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::bessel::bessel_in::<f64>(n, *x).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`bessel_ine`](crate::bessel::bessel_ine) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_ine_u(2, m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_ine`](crate::bessel::bessel_ine).
pub fn bessel_ine_u<T: Float>(n: i32, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::bessel::bessel_ine(n, x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::bessel::bessel_ine::<f64>(n, *x).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`bessel_i0`](crate::bessel::bessel_i0) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_i0_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_i0`](crate::bessel::bessel_i0).
pub fn bessel_i0_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::bessel::bessel_i0,
        &crate::uncertain::Rule {
            deriv: |x, _y| crate::bessel::bessel_i1(x).unwrap_or(f64::NAN),
            plain64: crate::bessel::bessel_i0,
            range: None,
            poles: false,
        },
    )
}

/// [`bessel_i1`](crate::bessel::bessel_i1) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_i1_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_i1`](crate::bessel::bessel_i1).
pub fn bessel_i1_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::bessel::bessel_i1,
        &crate::uncertain::Rule {
            deriv: |x, y| {
                crate::bessel::bessel_i0(x)
                    .map(|v| if x == 0.0 { 0.5 } else { v - y / x })
                    .unwrap_or(f64::NAN)
            },
            plain64: crate::bessel::bessel_i1,
            range: None,
            poles: false,
        },
    )
}

/// [`bessel_i0e`](crate::bessel::bessel_i0e) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_i0e_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_i0e`](crate::bessel::bessel_i0e).
pub fn bessel_i0e_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::bessel::bessel_i0e(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::bessel::bessel_i0e::<f64>(*x).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`bessel_i1e`](crate::bessel::bessel_i1e) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_i1e_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_i1e`](crate::bessel::bessel_i1e).
pub fn bessel_i1e_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::bessel::bessel_i1e(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::bessel::bessel_i1e::<f64>(*x).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`bessel_kn`](crate::bessel::bessel_kn) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_kn_u(2, m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_kn`](crate::bessel::bessel_kn).
pub fn bessel_kn_u<T: Float>(n: i32, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::bessel::bessel_kn(n, x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::bessel::bessel_kn::<f64>(n, *x).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`bessel_kne`](crate::bessel::bessel_kne) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_kne_u(2, m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_kne`](crate::bessel::bessel_kne).
pub fn bessel_kne_u<T: Float>(n: i32, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::bessel::bessel_kne(n, x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::bessel::bessel_kne::<f64>(n, *x).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`bessel_k0`](crate::bessel::bessel_k0) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_k0_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_k0`](crate::bessel::bessel_k0).
pub fn bessel_k0_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::bessel::bessel_k0,
        &crate::uncertain::Rule {
            deriv: |x, _y| crate::bessel::bessel_k1(x).map(|v| -v).unwrap_or(f64::NAN),
            plain64: crate::bessel::bessel_k0,
            range: Some(("x", 0.0, f64::INFINITY)),
            poles: false,
        },
    )
}

/// [`bessel_k1`](crate::bessel::bessel_k1) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_k1_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_k1`](crate::bessel::bessel_k1).
pub fn bessel_k1_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    crate::uncertain::unary(
        x,
        crate::bessel::bessel_k1,
        &crate::uncertain::Rule {
            deriv: |x, y| {
                crate::bessel::bessel_k0(x)
                    .map(|v| -v - y / x)
                    .unwrap_or(f64::NAN)
            },
            plain64: crate::bessel::bessel_k1,
            range: Some(("x", 0.0, f64::INFINITY)),
            poles: false,
        },
    )
}

/// [`bessel_k0e`](crate::bessel::bessel_k0e) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_k0e_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_k0e`](crate::bessel::bessel_k0e).
pub fn bessel_k0e_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::bessel::bessel_k0e(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::bessel::bessel_k0e::<f64>(*x).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`bessel_k1e`](crate::bessel::bessel_k1e) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::bessel_k1e_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`bessel_k1e`](crate::bessel::bessel_k1e).
pub fn bessel_k1e_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::bessel::bessel_k1e(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::bessel::bessel_k1e::<f64>(*x).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`spherical_bessel_j`](crate::bessel::spherical_bessel_j) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::spherical_bessel_j_u(2, m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`spherical_bessel_j`](crate::bessel::spherical_bessel_j).
pub fn spherical_bessel_j_u<T: Float>(
    n: u32,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::bessel::spherical_bessel_j(n, x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::bessel::spherical_bessel_j::<f64>(n, *x)
                .ok()
                .map(|r| [r])
        },
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`spherical_bessel_y`](crate::bessel::spherical_bessel_y) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::spherical_bessel_y_u(2, m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`spherical_bessel_y`](crate::bessel::spherical_bessel_y).
pub fn spherical_bessel_y_u<T: Float>(
    n: u32,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::bessel::spherical_bessel_y(n, x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::bessel::spherical_bessel_y::<f64>(n, *x)
                .ok()
                .map(|r| [r])
        },
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`chi2_cdf`](crate::distributions::chi2_cdf) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::chi2_cdf_u(m(3.0, 0.006), m(4.0, 0.008)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`chi2_cdf`](crate::distributions::chi2_cdf).
pub fn chi2_cdf_u<T: Float>(
    x: Measured<T>,
    k: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::distributions::chi2_cdf(x.value(), k.value())?;
    let (spread, warning) = std_devs(
        |[x, k]: &[f64; 2]| {
            crate::distributions::chi2_cdf::<f64>(*x, *k)
                .ok()
                .map(|r| [r])
        },
        &["x", "k"],
        &[x.value().to_f64(), k.value().to_f64()],
        &[x.std_dev().to_f64(), k.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`chi2_sf`](crate::distributions::chi2_sf) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::chi2_sf_u(m(3.0, 0.006), m(4.0, 0.008)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`chi2_sf`](crate::distributions::chi2_sf).
pub fn chi2_sf_u<T: Float>(x: Measured<T>, k: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::distributions::chi2_sf(x.value(), k.value())?;
    let (spread, warning) = std_devs(
        |[x, k]: &[f64; 2]| {
            crate::distributions::chi2_sf::<f64>(*x, *k)
                .ok()
                .map(|r| [r])
        },
        &["x", "k"],
        &[x.value().to_f64(), k.value().to_f64()],
        &[x.std_dev().to_f64(), k.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`chi_square_quantile`](crate::distributions::chi_square_quantile) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::chi_square_quantile_u(m(0.3, 0.0006), m(4.0, 0.008)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`chi_square_quantile`](crate::distributions::chi_square_quantile).
pub fn chi_square_quantile_u<T: Float>(
    p: Measured<T>,
    k: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::distributions::chi_square_quantile(p.value(), k.value())?;
    let (spread, warning) = std_devs(
        |[p, k]: &[f64; 2]| {
            crate::distributions::chi_square_quantile::<f64>(*p, *k)
                .ok()
                .map(|r| [r])
        },
        &["p", "k"],
        &[p.value().to_f64(), k.value().to_f64()],
        &[p.std_dev().to_f64(), k.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`chi_square_quantile_upper`](crate::distributions::chi_square_quantile_upper) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::chi_square_quantile_upper_u(m(0.3, 0.0006), m(4.0, 0.008)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`chi_square_quantile_upper`](crate::distributions::chi_square_quantile_upper).
pub fn chi_square_quantile_upper_u<T: Float>(
    q: Measured<T>,
    k: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::distributions::chi_square_quantile_upper(q.value(), k.value())?;
    let (spread, warning) = std_devs(
        |[q, k]: &[f64; 2]| {
            crate::distributions::chi_square_quantile_upper::<f64>(*q, *k)
                .ok()
                .map(|r| [r])
        },
        &["q", "k"],
        &[q.value().to_f64(), k.value().to_f64()],
        &[q.std_dev().to_f64(), k.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`gamma_dist_cdf`](crate::distributions::gamma_dist_cdf) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::gamma_dist_cdf_u(m(3.0, 0.006), m(2.5, 0.005), m(1.5, 0.003)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`gamma_dist_cdf`](crate::distributions::gamma_dist_cdf).
pub fn gamma_dist_cdf_u<T: Float>(
    x: Measured<T>,
    shape: Measured<T>,
    scale: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result =
        crate::distributions::gamma_dist_cdf(x.value(), shape.value(), scale.value())?;
    let (spread, warning) = std_devs(
        |[x, shape, scale]: &[f64; 3]| {
            crate::distributions::gamma_dist_cdf::<f64>(*x, *shape, *scale)
                .ok()
                .map(|r| [r])
        },
        &["x", "shape", "scale"],
        &[
            x.value().to_f64(),
            shape.value().to_f64(),
            scale.value().to_f64(),
        ],
        &[
            x.std_dev().to_f64(),
            shape.std_dev().to_f64(),
            scale.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`gamma_dist_sf`](crate::distributions::gamma_dist_sf) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::gamma_dist_sf_u(m(3.0, 0.006), m(2.5, 0.005), m(1.5, 0.003)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`gamma_dist_sf`](crate::distributions::gamma_dist_sf).
pub fn gamma_dist_sf_u<T: Float>(
    x: Measured<T>,
    shape: Measured<T>,
    scale: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result =
        crate::distributions::gamma_dist_sf(x.value(), shape.value(), scale.value())?;
    let (spread, warning) = std_devs(
        |[x, shape, scale]: &[f64; 3]| {
            crate::distributions::gamma_dist_sf::<f64>(*x, *shape, *scale)
                .ok()
                .map(|r| [r])
        },
        &["x", "shape", "scale"],
        &[
            x.value().to_f64(),
            shape.value().to_f64(),
            scale.value().to_f64(),
        ],
        &[
            x.std_dev().to_f64(),
            shape.std_dev().to_f64(),
            scale.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`gamma_dist_quantile`](crate::distributions::gamma_dist_quantile) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::gamma_dist_quantile_u(m(0.3, 0.0006), m(2.5, 0.005), m(1.5, 0.003)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`gamma_dist_quantile`](crate::distributions::gamma_dist_quantile).
pub fn gamma_dist_quantile_u<T: Float>(
    p: Measured<T>,
    shape: Measured<T>,
    scale: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result =
        crate::distributions::gamma_dist_quantile(p.value(), shape.value(), scale.value())?;
    let (spread, warning) = std_devs(
        |[p, shape, scale]: &[f64; 3]| {
            crate::distributions::gamma_dist_quantile::<f64>(*p, *shape, *scale)
                .ok()
                .map(|r| [r])
        },
        &["p", "shape", "scale"],
        &[
            p.value().to_f64(),
            shape.value().to_f64(),
            scale.value().to_f64(),
        ],
        &[
            p.std_dev().to_f64(),
            shape.std_dev().to_f64(),
            scale.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`poisson_cdf`](crate::distributions::poisson_cdf) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::poisson_cdf_u(m(3.0, 0.0), m(2.5, 0.005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`poisson_cdf`](crate::distributions::poisson_cdf).
pub fn poisson_cdf_u<T: Float>(
    k: Measured<T>,
    mean: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::distributions::poisson_cdf(k.value(), mean.value())?;
    let (spread, warning) = std_devs(
        |[k, mean]: &[f64; 2]| {
            crate::distributions::poisson_cdf::<f64>(*k, *mean)
                .ok()
                .map(|r| [r])
        },
        &["k", "mean"],
        &[k.value().to_f64(), mean.value().to_f64()],
        &[k.std_dev().to_f64(), mean.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`poisson_sf`](crate::distributions::poisson_sf) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::poisson_sf_u(m(3.0, 0.0), m(2.5, 0.005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`poisson_sf`](crate::distributions::poisson_sf).
pub fn poisson_sf_u<T: Float>(
    k: Measured<T>,
    mean: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::distributions::poisson_sf(k.value(), mean.value())?;
    let (spread, warning) = std_devs(
        |[k, mean]: &[f64; 2]| {
            crate::distributions::poisson_sf::<f64>(*k, *mean)
                .ok()
                .map(|r| [r])
        },
        &["k", "mean"],
        &[k.value().to_f64(), mean.value().to_f64()],
        &[k.std_dev().to_f64(), mean.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`student_t_sf`](crate::distributions::student_t_sf) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::student_t_sf_u(m(1.2, 0.0024), m(8.0, 0.016)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`student_t_sf`](crate::distributions::student_t_sf).
pub fn student_t_sf_u<T: Float>(
    t: Measured<T>,
    df: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::distributions::student_t_sf(t.value(), df.value())?;
    let (spread, warning) = std_devs(
        |[t, df]: &[f64; 2]| {
            crate::distributions::student_t_sf::<f64>(*t, *df)
                .ok()
                .map(|r| [r])
        },
        &["t", "df"],
        &[t.value().to_f64(), df.value().to_f64()],
        &[t.std_dev().to_f64(), df.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`student_t_ppf`](crate::distributions::student_t_ppf) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::student_t_ppf_u(m(0.8, 0.0016), m(8.0, 0.016)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`student_t_ppf`](crate::distributions::student_t_ppf).
pub fn student_t_ppf_u<T: Float>(
    p: Measured<T>,
    df: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::distributions::student_t_ppf(p.value(), df.value())?;
    let (spread, warning) = std_devs(
        |[p, df]: &[f64; 2]| {
            crate::distributions::student_t_ppf::<f64>(*p, *df)
                .ok()
                .map(|r| [r])
        },
        &["p", "df"],
        &[p.value().to_f64(), df.value().to_f64()],
        &[p.std_dev().to_f64(), df.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`student_t_two_sided_quantile`](crate::distributions::student_t_two_sided_quantile) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::student_t_two_sided_quantile_u(m(0.8, 0.0016), m(8.0, 0.016)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`student_t_two_sided_quantile`](crate::distributions::student_t_two_sided_quantile).
pub fn student_t_two_sided_quantile_u<T: Float>(
    confidence: Measured<T>,
    df: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result =
        crate::distributions::student_t_two_sided_quantile(confidence.value(), df.value())?;
    let (spread, warning) = std_devs(
        |[confidence, df]: &[f64; 2]| {
            crate::distributions::student_t_two_sided_quantile::<f64>(*confidence, *df)
                .ok()
                .map(|r| [r])
        },
        &["confidence", "df"],
        &[confidence.value().to_f64(), df.value().to_f64()],
        &[confidence.std_dev().to_f64(), df.std_dev().to_f64()],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}

/// [`f_quantile`](crate::distributions::f_quantile) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::f_quantile_u(m(0.3, 0.0006), m(5.0, 0.01), m(8.0, 0.016)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`f_quantile`](crate::distributions::f_quantile).
pub fn f_quantile_u<T: Float>(
    p: Measured<T>,
    d1: Measured<T>,
    d2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::distributions::f_quantile(p.value(), d1.value(), d2.value())?;
    let (spread, warning) = std_devs(
        |[p, d1, d2]: &[f64; 3]| {
            crate::distributions::f_quantile::<f64>(*p, *d1, *d2)
                .ok()
                .map(|r| [r])
        },
        &["p", "d1", "d2"],
        &[p.value().to_f64(), d1.value().to_f64(), d2.value().to_f64()],
        &[
            p.std_dev().to_f64(),
            d1.std_dev().to_f64(),
            d2.std_dev().to_f64(),
        ],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
            reason: "standard deviation is not finite in the result type",
        }));
    }
    Ok(Uncertain {
        value: plain_result,
        std_dev,
        warning,
    })
}
