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
            deriv: |x, _y| crate::airy::airy_ai(x).map_or(f64::NAN, |v| x * v),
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
            deriv: |x, _y| crate::airy::airy_bi(x).map_or(f64::NAN, |v| x * v),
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
            deriv: |x, y| crate::airy::airy_aipe(x).map_or(f64::NAN, |v| v + libm::sqrt(x) * y),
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
            deriv: |x, y| crate::airy::airy_aie(x).map_or(f64::NAN, |v| x * v + libm::sqrt(x) * y),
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
            deriv: |x, y| crate::airy::airy_bipe(x).map_or(f64::NAN, |v| v - libm::sqrt(x) * y),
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
            deriv: |x, y| crate::airy::airy_bie(x).map_or(f64::NAN, |v| x * v - libm::sqrt(x) * y),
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
            deriv: |x, _y| crate::bessel::bessel_j1(x).map_or(f64::NAN, |v| -v),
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
                    .map_or(f64::NAN, |v| if x == 0.0 { 0.5 } else { v - y / x })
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
            deriv: |x, _y| crate::bessel::bessel_y1(x).map_or(f64::NAN, |v| -v),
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
            deriv: |x, y| crate::bessel::bessel_y0(x).map_or(f64::NAN, |v| v - y / x),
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
                    .map_or(f64::NAN, |v| if x == 0.0 { 0.5 } else { v - y / x })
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
            deriv: |x, _y| crate::bessel::bessel_k1(x).map_or(f64::NAN, |v| -v),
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
            deriv: |x, y| crate::bessel::bessel_k0(x).map_or(f64::NAN, |v| -v - y / x),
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

/// [`f_quantile_upper`](crate::distributions::f_quantile_upper) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::f_quantile_upper_u(m(0.3, 0.0006), m(5.0, 0.01), m(8.0, 0.016)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`f_quantile_upper`](crate::distributions::f_quantile_upper).
pub fn f_quantile_upper_u<T: Float>(
    q: Measured<T>,
    d1: Measured<T>,
    d2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::distributions::f_quantile_upper(q.value(), d1.value(), d2.value())?;
    let (spread, warning) = std_devs(
        |[q, d1, d2]: &[f64; 3]| {
            crate::distributions::f_quantile_upper::<f64>(*q, *d1, *d2)
                .ok()
                .map(|r| [r])
        },
        &["q", "d1", "d2"],
        &[q.value().to_f64(), d1.value().to_f64(), d2.value().to_f64()],
        &[
            q.std_dev().to_f64(),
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

/// [`binomial_sf`](crate::distributions::binomial_sf) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::binomial_sf_u(m(3.0, 0.0), m(10.0, 0.0), m(0.4, 0.001)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`binomial_sf`](crate::distributions::binomial_sf).
pub fn binomial_sf_u<T: Float>(
    k: Measured<T>,
    n: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::distributions::binomial_sf(k.value(), n.value(), p.value())?;
    let (spread, warning) = std_devs(
        |[k, n, p]: &[f64; 3]| {
            crate::distributions::binomial_sf::<f64>(*k, *n, *p)
                .ok()
                .map(|r| [r])
        },
        &["k", "n", "p"],
        &[k.value().to_f64(), n.value().to_f64(), p.value().to_f64()],
        &[
            k.std_dev().to_f64(),
            n.std_dev().to_f64(),
            p.std_dev().to_f64(),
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

/// [`neg_binomial_cdf`](crate::distributions::neg_binomial_cdf) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::neg_binomial_cdf_u(m(3.0, 0.0), m(4.0, 0.0), m(0.5, 0.001)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`neg_binomial_cdf`](crate::distributions::neg_binomial_cdf).
pub fn neg_binomial_cdf_u<T: Float>(
    k: Measured<T>,
    r: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::distributions::neg_binomial_cdf(k.value(), r.value(), p.value())?;
    let (spread, warning) = std_devs(
        |[k, r, p]: &[f64; 3]| {
            crate::distributions::neg_binomial_cdf::<f64>(*k, *r, *p)
                .ok()
                .map(|r| [r])
        },
        &["k", "r", "p"],
        &[k.value().to_f64(), r.value().to_f64(), p.value().to_f64()],
        &[
            k.std_dev().to_f64(),
            r.std_dev().to_f64(),
            p.std_dev().to_f64(),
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

/// [`voigt_profile_dx`](crate::faddeeva::voigt_profile_dx) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::voigt_profile_dx_u(m(0.8, 0.0016), m(1.2, 0.0024), m(0.7, 0.0014)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`voigt_profile_dx`](crate::faddeeva::voigt_profile_dx).
pub fn voigt_profile_dx_u<T: Float>(
    x: Measured<T>,
    sigma: Measured<T>,
    gamma: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::faddeeva::voigt_profile_dx(x.value(), sigma.value(), gamma.value())?;
    let (spread, warning) = std_devs(
        |[x, sigma, gamma]: &[f64; 3]| {
            crate::faddeeva::voigt_profile_dx::<f64>(*x, *sigma, *gamma)
                .ok()
                .map(|r| [r])
        },
        &["x", "sigma", "gamma"],
        &[
            x.value().to_f64(),
            sigma.value().to_f64(),
            gamma.value().to_f64(),
        ],
        &[
            x.std_dev().to_f64(),
            sigma.std_dev().to_f64(),
            gamma.std_dev().to_f64(),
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

/// [`voigt_profile_dsigma`](crate::faddeeva::voigt_profile_dsigma) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::voigt_profile_dsigma_u(m(0.8, 0.0016), m(1.2, 0.0024), m(0.7, 0.0014)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`voigt_profile_dsigma`](crate::faddeeva::voigt_profile_dsigma).
pub fn voigt_profile_dsigma_u<T: Float>(
    x: Measured<T>,
    sigma: Measured<T>,
    gamma: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result =
        crate::faddeeva::voigt_profile_dsigma(x.value(), sigma.value(), gamma.value())?;
    let (spread, warning) = std_devs(
        |[x, sigma, gamma]: &[f64; 3]| {
            crate::faddeeva::voigt_profile_dsigma::<f64>(*x, *sigma, *gamma)
                .ok()
                .map(|r| [r])
        },
        &["x", "sigma", "gamma"],
        &[
            x.value().to_f64(),
            sigma.value().to_f64(),
            gamma.value().to_f64(),
        ],
        &[
            x.std_dev().to_f64(),
            sigma.std_dev().to_f64(),
            gamma.std_dev().to_f64(),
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

/// [`voigt_profile_dgamma`](crate::faddeeva::voigt_profile_dgamma) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::voigt_profile_dgamma_u(m(0.8, 0.0016), m(1.2, 0.0024), m(0.7, 0.0014)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`voigt_profile_dgamma`](crate::faddeeva::voigt_profile_dgamma).
pub fn voigt_profile_dgamma_u<T: Float>(
    x: Measured<T>,
    sigma: Measured<T>,
    gamma: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result =
        crate::faddeeva::voigt_profile_dgamma(x.value(), sigma.value(), gamma.value())?;
    let (spread, warning) = std_devs(
        |[x, sigma, gamma]: &[f64; 3]| {
            crate::faddeeva::voigt_profile_dgamma::<f64>(*x, *sigma, *gamma)
                .ok()
                .map(|r| [r])
        },
        &["x", "sigma", "gamma"],
        &[
            x.value().to_f64(),
            sigma.value().to_f64(),
            gamma.value().to_f64(),
        ],
        &[
            x.std_dev().to_f64(),
            sigma.std_dev().to_f64(),
            gamma.std_dev().to_f64(),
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

/// [`fresnel_f`](crate::fresnel::fresnel_f) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::fresnel_f_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`fresnel_f`](crate::fresnel::fresnel_f).
pub fn fresnel_f_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::fresnel::fresnel_f(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::fresnel::fresnel_f::<f64>(*x).ok().map(|r| [r]),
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

/// [`fresnel_g`](crate::fresnel::fresnel_g) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::fresnel_g_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`fresnel_g`](crate::fresnel::fresnel_g).
pub fn fresnel_g_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::fresnel::fresnel_g(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::fresnel::fresnel_g::<f64>(*x).ok().map(|r| [r]),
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

/// [`hyp2f1`](crate::hyp2f1::hyp2f1) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::hyp2f1_u(m(0.5, 0.001), m(1.5, 0.003), m(2.5, 0.005), m(0.3, 0.0006)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`hyp2f1`](crate::hyp2f1::hyp2f1).
pub fn hyp2f1_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
    c: Measured<T>,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::hyp2f1::hyp2f1(a.value(), b.value(), c.value(), x.value())?;
    let (spread, warning) = std_devs(
        |[a, b, c, x]: &[f64; 4]| {
            crate::hyp2f1::hyp2f1::<f64>(*a, *b, *c, *x)
                .ok()
                .map(|r| [r])
        },
        &["a", "b", "c", "x"],
        &[
            a.value().to_f64(),
            b.value().to_f64(),
            c.value().to_f64(),
            x.value().to_f64(),
        ],
        &[
            a.std_dev().to_f64(),
            b.std_dev().to_f64(),
            c.std_dev().to_f64(),
            x.std_dev().to_f64(),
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

/// [`hyp2f1_regularized`](crate::hyp2f1::hyp2f1_regularized) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::hyp2f1_regularized_u(m(0.5, 0.001), m(1.5, 0.003), m(2.5, 0.005), m(0.3, 0.0006)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`hyp2f1_regularized`](crate::hyp2f1::hyp2f1_regularized).
pub fn hyp2f1_regularized_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
    c: Measured<T>,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result =
        crate::hyp2f1::hyp2f1_regularized(a.value(), b.value(), c.value(), x.value())?;
    let (spread, warning) = std_devs(
        |[a, b, c, x]: &[f64; 4]| {
            crate::hyp2f1::hyp2f1_regularized::<f64>(*a, *b, *c, *x)
                .ok()
                .map(|r| [r])
        },
        &["a", "b", "c", "x"],
        &[
            a.value().to_f64(),
            b.value().to_f64(),
            c.value().to_f64(),
            x.value().to_f64(),
        ],
        &[
            a.std_dev().to_f64(),
            b.std_dev().to_f64(),
            c.std_dev().to_f64(),
            x.std_dev().to_f64(),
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

/// [`lambert_w0_branch`](crate::lambert_w::lambert_w0_branch) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::lambert_w0_branch_u(m(0.3, 0.0006)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`lambert_w0_branch`](crate::lambert_w::lambert_w0_branch).
pub fn lambert_w0_branch_u<T: Float>(p: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::lambert_w::lambert_w0_branch(p.value())?;
    let (spread, warning) = std_devs(
        |[p]: &[f64; 1]| {
            crate::lambert_w::lambert_w0_branch::<f64>(*p)
                .ok()
                .map(|r| [r])
        },
        &["p"],
        &[p.value().to_f64()],
        &[p.std_dev().to_f64()],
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

/// [`lambert_wm1_branch`](crate::lambert_w::lambert_wm1_branch) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::lambert_wm1_branch_u(m(0.2, 0.0004)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`lambert_wm1_branch`](crate::lambert_w::lambert_wm1_branch).
pub fn lambert_wm1_branch_u<T: Float>(p: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::lambert_w::lambert_wm1_branch(p.value())?;
    let (spread, warning) = std_devs(
        |[p]: &[f64; 1]| {
            crate::lambert_w::lambert_wm1_branch::<f64>(*p)
                .ok()
                .map(|r| [r])
        },
        &["p"],
        &[p.value().to_f64()],
        &[p.std_dev().to_f64()],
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

/// [`lambert_w0_prime`](crate::lambert_w::lambert_w0_prime) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::lambert_w0_prime_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`lambert_w0_prime`](crate::lambert_w::lambert_w0_prime).
pub fn lambert_w0_prime_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::lambert_w::lambert_w0_prime(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::lambert_w::lambert_w0_prime::<f64>(*x)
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

/// [`lambert_wm1_prime`](crate::lambert_w::lambert_wm1_prime) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::lambert_wm1_prime_u(m(-0.2, 0.0004)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`lambert_wm1_prime`](crate::lambert_w::lambert_wm1_prime).
pub fn lambert_wm1_prime_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::lambert_w::lambert_wm1_prime(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::lambert_w::lambert_wm1_prime::<f64>(*x)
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

/// [`lambert_w0_prime_branch`](crate::lambert_w::lambert_w0_prime_branch) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::lambert_w0_prime_branch_u(m(0.3, 0.0006)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`lambert_w0_prime_branch`](crate::lambert_w::lambert_w0_prime_branch).
pub fn lambert_w0_prime_branch_u<T: Float>(p: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::lambert_w::lambert_w0_prime_branch(p.value())?;
    let (spread, warning) = std_devs(
        |[p]: &[f64; 1]| {
            crate::lambert_w::lambert_w0_prime_branch::<f64>(*p)
                .ok()
                .map(|r| [r])
        },
        &["p"],
        &[p.value().to_f64()],
        &[p.std_dev().to_f64()],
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

/// [`lambert_wm1_prime_branch`](crate::lambert_w::lambert_wm1_prime_branch) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::lambert_wm1_prime_branch_u(m(0.2, 0.0004)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`lambert_wm1_prime_branch`](crate::lambert_w::lambert_wm1_prime_branch).
pub fn lambert_wm1_prime_branch_u<T: Float>(
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::lambert_w::lambert_wm1_prime_branch(p.value())?;
    let (spread, warning) = std_devs(
        |[p]: &[f64; 1]| {
            crate::lambert_w::lambert_wm1_prime_branch::<f64>(*p)
                .ok()
                .map(|r| [r])
        },
        &["p"],
        &[p.value().to_f64()],
        &[p.std_dev().to_f64()],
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

/// [`wright_omega_prime`](crate::lambert_w::wright_omega_prime) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::wright_omega_prime_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`wright_omega_prime`](crate::lambert_w::wright_omega_prime).
pub fn wright_omega_prime_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::lambert_w::wright_omega_prime(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::lambert_w::wright_omega_prime::<f64>(*x)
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

/// [`fermi_dirac_minus_half`](crate::polylog::fermi_dirac_minus_half) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::fermi_dirac_minus_half_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`fermi_dirac_minus_half`](crate::polylog::fermi_dirac_minus_half).
pub fn fermi_dirac_minus_half_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::polylog::fermi_dirac_minus_half(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::polylog::fermi_dirac_minus_half::<f64>(*x)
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

/// [`fermi_dirac_half`](crate::polylog::fermi_dirac_half) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::fermi_dirac_half_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`fermi_dirac_half`](crate::polylog::fermi_dirac_half).
pub fn fermi_dirac_half_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::polylog::fermi_dirac_half(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::polylog::fermi_dirac_half::<f64>(*x)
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

/// [`fermi_dirac_three_halves`](crate::polylog::fermi_dirac_three_halves) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::fermi_dirac_three_halves_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`fermi_dirac_three_halves`](crate::polylog::fermi_dirac_three_halves).
pub fn fermi_dirac_three_halves_u<T: Float>(
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::polylog::fermi_dirac_three_halves(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::polylog::fermi_dirac_three_halves::<f64>(*x)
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

/// [`log1mexp`](crate::stable::log1mexp) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::log1mexp_u(m(-1.5, 0.003)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`log1mexp`](crate::stable::log1mexp).
pub fn log1mexp_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::log1mexp(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::stable::log1mexp::<f64>(*x).ok().map(|r| [r]),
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

/// [`logaddexp`](crate::stable::logaddexp) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::logaddexp_u(m(1.2, 0.0024), m(0.7, 0.0014)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`logaddexp`](crate::stable::logaddexp).
pub fn logaddexp_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::logaddexp(a.value(), b.value());
    let (spread, warning) = std_devs(
        |[a, b]: &[f64; 2]| Some([crate::stable::logaddexp::<f64>(*a, *b)]),
        &["a", "b"],
        &[a.value().to_f64(), b.value().to_f64()],
        &[a.std_dev().to_f64(), b.std_dev().to_f64()],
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

/// [`logsubexp`](crate::stable::logsubexp) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::logsubexp_u(m(1.2, 0.0024), m(0.5, 0.001)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`logsubexp`](crate::stable::logsubexp).
pub fn logsubexp_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::logsubexp(a.value(), b.value())?;
    let (spread, warning) = std_devs(
        |[a, b]: &[f64; 2]| crate::stable::logsubexp::<f64>(*a, *b).ok().map(|r| [r]),
        &["a", "b"],
        &[a.value().to_f64(), b.value().to_f64()],
        &[a.std_dev().to_f64(), b.std_dev().to_f64()],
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

/// [`log_expit`](crate::stable::log_expit) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::log_expit_u(m(0.8, 0.0016)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`log_expit`](crate::stable::log_expit).
pub fn log_expit_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::log_expit(x.value());
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| Some([crate::stable::log_expit::<f64>(*x)]),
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

/// [`xlog1py`](crate::stable::xlog1py) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::xlog1py_u(m(1.5, 0.003), m(0.4, 0.0008)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`xlog1py`](crate::stable::xlog1py).
pub fn xlog1py_u<T: Float>(x: Measured<T>, y: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::xlog1py(x.value(), y.value());
    let (spread, warning) = std_devs(
        |[x, y]: &[f64; 2]| Some([crate::stable::xlog1py::<f64>(*x, *y)]),
        &["x", "y"],
        &[x.value().to_f64(), y.value().to_f64()],
        &[x.std_dev().to_f64(), y.std_dev().to_f64()],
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

/// [`entr`](crate::stable::entr) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::entr_u(m(0.3, 0.0006)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`entr`](crate::stable::entr).
pub fn entr_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::entr(x.value());
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| Some([crate::stable::entr::<f64>(*x)]),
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

/// [`rel_entr`](crate::stable::rel_entr) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::rel_entr_u(m(0.3, 0.0006), m(0.6, 0.0012)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`rel_entr`](crate::stable::rel_entr).
pub fn rel_entr_u<T: Float>(
    x: Measured<T>,
    y: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::rel_entr(x.value(), y.value());
    let (spread, warning) = std_devs(
        |[x, y]: &[f64; 2]| Some([crate::stable::rel_entr::<f64>(*x, *y)]),
        &["x", "y"],
        &[x.value().to_f64(), y.value().to_f64()],
        &[x.std_dev().to_f64(), y.std_dev().to_f64()],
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

/// [`sinc_pi`](crate::stable::sinc_pi) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::sinc_pi_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`sinc_pi`](crate::stable::sinc_pi).
pub fn sinc_pi_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::sinc_pi(x.value());
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| Some([crate::stable::sinc_pi::<f64>(*x)]),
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

/// [`cosm1`](crate::stable::cosm1) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::cosm1_u(m(0.8, 0.0016)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`cosm1`](crate::stable::cosm1).
pub fn cosm1_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::cosm1(x.value());
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| Some([crate::stable::cosm1::<f64>(*x)]),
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

/// [`powm1`](crate::stable::powm1) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::powm1_u(m(1.5, 0.003), m(0.7, 0.0014)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`powm1`](crate::stable::powm1).
pub fn powm1_u<T: Float>(x: Measured<T>, y: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::powm1(x.value(), y.value())?;
    let (spread, warning) = std_devs(
        |[x, y]: &[f64; 2]| crate::stable::powm1::<f64>(*x, *y).ok().map(|r| [r]),
        &["x", "y"],
        &[x.value().to_f64(), y.value().to_f64()],
        &[x.std_dev().to_f64(), y.std_dev().to_f64()],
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

/// [`sqrt1pm1`](crate::stable::sqrt1pm1) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::sqrt1pm1_u(m(0.4, 0.0008)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`sqrt1pm1`](crate::stable::sqrt1pm1).
pub fn sqrt1pm1_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::sqrt1pm1(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::stable::sqrt1pm1::<f64>(*x).ok().map(|r| [r]),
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

/// [`log1pmx`](crate::stable::log1pmx) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::log1pmx_u(m(0.5, 0.001)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`log1pmx`](crate::stable::log1pmx).
pub fn log1pmx_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::log1pmx(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| crate::stable::log1pmx::<f64>(*x).ok().map(|r| [r]),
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

/// [`hypot3`](crate::stable::hypot3) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::hypot3_u(m(1.0, 0.002), m(2.0, 0.004), m(3.0, 0.006)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`hypot3`](crate::stable::hypot3).
pub fn hypot3_u<T: Float>(
    x: Measured<T>,
    y: Measured<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::stable::hypot3(x.value(), y.value(), z.value());
    let (spread, warning) = std_devs(
        |[x, y, z]: &[f64; 3]| Some([crate::stable::hypot3::<f64>(*x, *y, *z)]),
        &["x", "y", "z"],
        &[x.value().to_f64(), y.value().to_f64(), z.value().to_f64()],
        &[
            x.std_dev().to_f64(),
            y.std_dev().to_f64(),
            z.std_dev().to_f64(),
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

/// [`sin_integral_si`](crate::trig_integrals::sin_integral_si) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::sin_integral_si_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`sin_integral_si`](crate::trig_integrals::sin_integral_si).
pub fn sin_integral_si_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::trig_integrals::sin_integral_si(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::trig_integrals::sin_integral_si::<f64>(*x)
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

/// [`cos_integral_cin`](crate::trig_integrals::cos_integral_cin) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::cos_integral_cin_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`cos_integral_cin`](crate::trig_integrals::cos_integral_cin).
pub fn cos_integral_cin_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::trig_integrals::cos_integral_cin(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::trig_integrals::cos_integral_cin::<f64>(*x)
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

/// [`trig_integral_f`](crate::trig_integrals::trig_integral_f) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::trig_integral_f_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`trig_integral_f`](crate::trig_integrals::trig_integral_f).
pub fn trig_integral_f_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::trig_integrals::trig_integral_f(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::trig_integrals::trig_integral_f::<f64>(*x)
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

/// [`trig_integral_g`](crate::trig_integrals::trig_integral_g) for independent measured inputs.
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
/// let r = ricemath_special::uncertain_rest::trig_integral_g_u(m(1.2, 0.0024)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`trig_integral_g`](crate::trig_integrals::trig_integral_g).
pub fn trig_integral_g_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::trig_integrals::trig_integral_g(x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::trig_integrals::trig_integral_g::<f64>(*x)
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
