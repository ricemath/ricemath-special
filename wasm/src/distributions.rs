//! The distribution functions of `ricemath_special::distributions`, numbered from `DIST_BASE`.
//! Number `DIST_BASE + i` is entry `i` of the list `dist` in `special.js`.
use crate::CallError;
use ricemath_special::Float;
use ricemath_special::distributions as d;

/// First number of the distribution functions.
pub(crate) const DIST_BASE: u32 = 400;

/// The number of distribution functions.
pub(crate) const DIST_COUNT: u32 = 16;

/// Core argument names of a distribution function, for the error detail.
#[must_use]
pub(crate) fn argument_names(function: u32) -> &'static [&'static str] {
    match function.checked_sub(DIST_BASE) {
        Some(0 | 1) => &["x", "k"],
        Some(2) => &["p", "k"],
        Some(3) => &["q", "k"],
        Some(4 | 5) => &["x", "shape", "scale"],
        Some(6) => &["p", "shape", "scale"],
        Some(7 | 8) => &["k", "mean"],
        Some(9) => &["t", "df"],
        Some(10) => &["p", "df"],
        Some(11) => &["confidence", "df"],
        Some(12) => &["p", "d1", "d2"],
        Some(13) => &["q", "d1", "d2"],
        Some(14) => &["k", "n", "p"],
        Some(15) => &["k", "r", "p"],
        _ => &[],
    }
}

/// Calls a distribution function and replaces `out` with its value.
///
/// # Errors
/// `BadCall` for a number out of range or a wrong argument count; `Core` for a core error.
pub(crate) fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), CallError> {
    let names = argument_names(function);
    if names.is_empty() {
        return Err(CallError::BadCall("unknown function number"));
    }
    if args.len() != names.len() {
        return Err(CallError::BadCall("wrong argument count"));
    }
    let a = |i: usize| T::from_f64(args[i]);
    let r = match function - DIST_BASE {
        0 => d::chi2_cdf(a(0), a(1)),
        1 => d::chi2_sf(a(0), a(1)),
        2 => d::chi_square_quantile(a(0), a(1)),
        3 => d::chi_square_quantile_upper(a(0), a(1)),
        4 => d::gamma_dist_cdf(a(0), a(1), a(2)),
        5 => d::gamma_dist_sf(a(0), a(1), a(2)),
        6 => d::gamma_dist_quantile(a(0), a(1), a(2)),
        7 => d::poisson_cdf(a(0), a(1)),
        8 => d::poisson_sf(a(0), a(1)),
        9 => d::student_t_sf(a(0), a(1)),
        10 => d::student_t_ppf(a(0), a(1)),
        11 => d::student_t_two_sided_quantile(a(0), a(1)),
        12 => d::f_quantile(a(0), a(1), a(2)),
        13 => d::f_quantile_upper(a(0), a(1), a(2)),
        14 => d::binomial_sf(a(0), a(1), a(2)),
        _ => d::neg_binomial_cdf(a(0), a(1), a(2)),
    }
    .map_err(CallError::Core)?;
    out.clear();
    out.push(r.to_f64());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_give_the_core_value() {
        let mut out = Vec::new();
        assert!(call::<f64>(DIST_BASE, &[2.0, 2.0], &mut out).is_ok());
        assert_eq!(out, [d::chi2_cdf(2.0_f64, 2.0).unwrap()]);
        assert!(call::<f64>(DIST_BASE + 15, &[2.0, 3.0, 0.5], &mut out).is_ok());
        assert_eq!(out, [d::neg_binomial_cdf(2.0_f64, 3.0, 0.5).unwrap()]);
        for i in 0..DIST_COUNT {
            assert!(!argument_names(DIST_BASE + i).is_empty());
        }
    }

    #[test]
    fn invalid_input_and_bad_counts_are_errors() {
        let mut out = vec![1.0];
        assert!(matches!(
            call::<f64>(DIST_BASE, &[1.0, 0.0], &mut out),
            Err(CallError::Core(_))
        ));
        assert!(matches!(
            call::<f64>(DIST_BASE, &[1.0], &mut out),
            Err(CallError::BadCall(_))
        ));
        assert!(matches!(
            call::<f64>(DIST_BASE + 16, &[1.0], &mut out),
            Err(CallError::BadCall(_))
        ));
    }
}
