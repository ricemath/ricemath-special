//! The Bessel functions of real order and the Bessel zero functions, numbered from `REAL_BASE`.
//! Number `REAL_BASE + i` is entry `i` of the list `real` in `special.js`.
use crate::{CallError, checked_len, checked_order};
use ricemath_special::Float;
use ricemath_special::{bessel_real as r, bessel_zeros as z};

/// First number of these functions.
pub(crate) const REAL_BASE: u32 = 500;
/// Number of these functions.
#[cfg(test)]
const COUNT: u32 = 12;

/// Core argument names of a function, for the error detail.
#[must_use]
pub(crate) fn argument_names(function: u32) -> &'static [&'static str] {
    match function.checked_sub(REAL_BASE) {
        Some(0..=7) => &["nu", "x"],
        Some(8..=10) => &["n", "k"],
        Some(11) => &["n", "len"],
        _ => &[],
    }
}

/// Calls one of these functions and replaces `out` with its value, its pair or its list.
///
/// # Errors
/// `BadCall` for a number out of range or a wrong argument count; `Core` for a core error.
pub(crate) fn call<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), CallError> {
    let names = argument_names(function);
    if names.is_empty() {
        return Err(CallError::BadCall("unknown function number"));
    }
    if args.len() != names.len() {
        return Err(CallError::BadCall("wrong argument count"));
    }
    let a = |i: usize| args.get(i).copied().unwrap_or(f64::NAN);
    let t = |i: usize| T::from_f64(a(i));
    let id = function - REAL_BASE;
    let mut values: Vec<T> = Vec::new();
    match id {
        0..=5 => {
            let f: fn(T, T) -> Result<T, ricemath_special::Error> = match id {
                0 => r::bessel_j_nu,
                1 => r::bessel_y_nu,
                2 => r::bessel_i_nu,
                3 => r::bessel_k_nu,
                4 => r::bessel_i_nu_scaled,
                _ => r::bessel_k_nu_scaled,
            };
            values.push(f(t(0), t(1)).map_err(CallError::Core)?);
        }
        6 | 7 => {
            let (p, q) = if id == 6 {
                r::bessel_jy_nu(t(0), t(1))
            } else {
                r::bessel_ik_nu(t(0), t(1))
            }
            .map_err(CallError::Core)?;
            values.extend([p, q]);
        }
        8..=10 => {
            let n = checked_order(a(0)).map_err(CallError::Core)?;
            let k = checked_order(a(1)).map_err(CallError::Core)?;
            let f: fn(u32, u32) -> Result<T, ricemath_special::Error> = match id {
                8 => z::bessel_j_zero,
                9 => z::bessel_y_zero,
                _ => z::bessel_j_prime_zero,
            };
            values.push(f(n, k).map_err(CallError::Core)?);
        }
        _ => {
            let n = checked_order(a(0)).map_err(CallError::Core)?;
            values.resize(checked_len(a(1)).map_err(CallError::Core)?, T::ZERO);
            z::bessel_j_zeros(n, &mut values).map_err(CallError::Core)?;
        }
    }
    out.clear();
    out.extend(values.iter().map(|v| v.to_f64()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_give_the_core_value() {
        let mut out = Vec::new();
        assert!(call::<f64>(REAL_BASE, &[0.5, 1.0], &mut out).is_ok());
        assert_eq!(out, [r::bessel_j_nu(0.5_f64, 1.0).unwrap()]);
        assert!(call::<f64>(REAL_BASE + 6, &[0.5, 1.0], &mut out).is_ok());
        let (j, y) = r::bessel_jy_nu(0.5_f64, 1.0).unwrap();
        assert_eq!(out, [j, y]);
        assert!(call::<f64>(REAL_BASE + 8, &[0.0, 1.0], &mut out).is_ok());
        assert_eq!(out, [z::bessel_j_zero::<f64>(0, 1).unwrap()]);
        assert!(call::<f64>(REAL_BASE + 11, &[0.0, 3.0], &mut out).is_ok());
        assert_eq!(out.len(), 3);
        for i in 0..COUNT {
            assert_ne!(argument_names(REAL_BASE + i).len(), 0);
        }
    }

    #[test]
    fn invalid_input_and_bad_counts_are_errors() {
        let mut out = vec![1.0];
        assert!(matches!(
            call::<f64>(REAL_BASE + 8, &[0.0, 0.0], &mut out),
            Err(CallError::Core(_))
        ));
        assert!(matches!(
            call::<f64>(REAL_BASE + 11, &[0.5, 3.0], &mut out),
            Err(CallError::Core(_))
        ));
        assert!(matches!(
            call::<f64>(REAL_BASE, &[1.0], &mut out),
            Err(CallError::BadCall(_))
        ));
        assert!(matches!(
            call::<f64>(REAL_BASE + COUNT, &[1.0], &mut out),
            Err(CallError::BadCall(_))
        ));
    }
}
