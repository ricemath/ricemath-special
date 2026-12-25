//! The complex zeta, Hardy Z, zero and Dirichlet functions of `ricemath_special::zeta_complex`,
//! numbered from `ZETA_BASE`. A complex result is two numbers in `out`: `re`, then `im`.
use crate::CallError;
use ricemath_special::zeta_complex as z;
use ricemath_special::{Error, Float};

/// First number of these functions; number `ZETA_BASE + i` is entry `i` of the list in `special.js`.
pub(crate) const ZETA_BASE: u32 = 300;

/// Core argument names of a function of this module, for the error detail.
#[must_use]
pub(crate) fn argument_names(function: u32) -> &'static [&'static str] {
    match function.checked_sub(ZETA_BASE) {
        Some(0) => &["re", "im"],
        Some(1) => &["re", "im", "a"],
        Some(2 | 3) => &["t"],
        Some(4) => &["n"],
        Some(5) => &["n"],
        Some(6) => &["k"],
        Some(7) => &["q", "n", "m"],
        Some(8) => &["re", "im", "q", "n"],
        Some(9) => &["q", "n"],
        _ => &[],
    }
}

fn whole(name: &'static str, v: f64) -> Result<u32, Error> {
    if v.is_finite() && v >= 0.0 && v <= f64::from(u32::MAX) && v - Float::floor(v) == 0.0 {
        Ok(v.to_string().parse().unwrap_or(0))
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be a whole number in range",
        })
    }
}

fn pair<T: Float>(r: (T, T), out: &mut Vec<f64>) {
    out.clear();
    out.push(r.0.to_f64());
    out.push(r.1.to_f64());
}

fn one<T: Float>(r: T, out: &mut Vec<f64>) {
    out.clear();
    out.push(r.to_f64());
}

fn run<T: Float>(id: u32, a: &[f64], out: &mut Vec<f64>) -> Result<(), Error> {
    let t = |i: usize| T::from_f64(a.get(i).copied().unwrap_or(0.0));
    let w = |name: &'static str, i: usize| whole(name, a.get(i).copied().unwrap_or(0.0));
    match id {
        0 => pair(z::zeta_complex(t(0), t(1))?, out),
        1 => pair(z::hurwitz_zeta_complex(t(0), t(1), t(2))?, out),
        2 => one(z::riemann_siegel_theta(t(0))?, out),
        3 => one(z::hardy_z(t(0))?, out),
        4 => {
            // The Gram index may be -1; a whole number below -1 is also an input error of the core.
            let n = a.first().copied().unwrap_or(0.0);
            if !(n.is_finite() && n - Float::floor(n) == 0.0 && (-2.0..=1.0e9).contains(&n)) {
                return Err(Error::InvalidInput {
                    name: "n",
                    reason: "must be a whole number in range",
                });
            }
            one(
                z::gram_point::<T>(n.to_string().parse().unwrap_or(i32::MIN))?,
                out,
            );
        }
        5 => one(z::zeta_zero::<T>(w("n", 0)?)?, out),
        6 => one(z::stieltjes_gamma::<T>(w("k", 0)?)?, out),
        7 => {
            let chi = z::DirichletCharacter::new(w("q", 0)?, w("n", 1)?)?;
            pair(chi.value::<T>(w("m", 2)?), out);
        }
        8 => {
            let chi = z::DirichletCharacter::new(w("q", 2)?, w("n", 3)?)?;
            pair(z::dirichlet_l(t(0), t(1), &chi)?, out);
        }
        9 => {
            let chi = z::DirichletCharacter::new(w("q", 0)?, w("n", 1)?)?;
            out.clear();
            out.push(f64::from(chi.order()));
            out.push(f64::from(chi.conductor()));
            out.push(f64::from(u8::from(chi.is_even())));
            out.push(f64::from(u8::from(chi.is_principal())));
        }
        _ => unreachable!("the count is checked by the caller"),
    }
    Ok(())
}

/// Calls a function of this module.
///
/// # Errors
/// `BadCall` for an unknown number or a wrong count, `Core` for a core error.
pub(crate) fn call<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), CallError> {
    let id = function - ZETA_BASE.min(function);
    if function < ZETA_BASE || id > 9 {
        return Err(CallError::BadCall("unknown function number"));
    }
    if args.len() != argument_names(function).len() {
        return Err(CallError::BadCall("wrong argument count"));
    }
    run::<T>(id, args, out).map_err(CallError::Core)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_give_the_core_value() {
        let mut out = Vec::new();
        assert!(call::<f64>(ZETA_BASE, &[2.0, 0.0], &mut out).is_ok());
        let want = z::zeta_complex(2.0_f64, 0.0).unwrap();
        assert_eq!(out, [want.0, want.1]);
        assert!(call::<f64>(ZETA_BASE + 5, &[1.0], &mut out).is_ok());
        assert_eq!(out, [z::zeta_zero::<f64>(1).unwrap()]);
        assert!(call::<f64>(ZETA_BASE + 9, &[4.0, 3.0], &mut out).is_ok());
        assert_eq!(out, [2.0, 4.0, 0.0, 0.0]);
        assert!(call::<f64>(ZETA_BASE + 4, &[-1.0], &mut out).is_ok());
    }

    #[test]
    fn invalid_input_and_bad_counts_are_errors() {
        let mut out = vec![1.0];
        assert!(matches!(
            call::<f64>(ZETA_BASE, &[1.0, 0.0], &mut out),
            Err(CallError::Core(_))
        ));
        assert!(matches!(
            call::<f64>(ZETA_BASE + 5, &[1.5], &mut out),
            Err(CallError::Core(_))
        ));
        assert!(matches!(
            call::<f64>(ZETA_BASE + 7, &[8.0, 2.0, 1.0], &mut out),
            Err(CallError::Core(_))
        ));
        assert!(matches!(
            call::<f64>(ZETA_BASE, &[1.0], &mut out),
            Err(CallError::BadCall(_))
        ));
        assert!(matches!(
            call::<f64>(ZETA_BASE + 10, &[1.0], &mut out),
            Err(CallError::BadCall(_))
        ));
    }
}
