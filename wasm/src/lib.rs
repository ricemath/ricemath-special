//! Numbered C ABI calls for all special functions, with no host callbacks.
//! One instance is for one thread; a Rust panic is a trap. The module allocates its lists.
mod distributions;
mod real_order;
mod stable;
mod zeta;
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_special::Float;
use ricemath_special::uncertain::{Propagated, UncertainError};
use ricemath_special_capi::{RmSpecialErrorDetail, fault_of, fault_u, position};
/// Unknown function number or incorrect argument count.
pub const RM_SPECIAL_WASM_BAD_CALL: i32 = 100;
/// Failure of dispatch or of the selected core function.
#[derive(Debug)]
pub enum CallError {
    /// Invalid number or argument count.
    BadCall(&'static str),
    /// Error returned by the core function.
    Core(ricemath_special::Error),
}
// One registry keeps names, arities, dispatch and bit-equivalence tests together.
macro_rules! functions {
    ($(($id:literal, $name:literal, $module:ident, $f:ident, $($arg:ident),+));+ ;
     after_order: $(($tid:literal, $tname:literal, $tmodule:ident, $tf:ident, $($targ:ident),+));+ ;
     tail_order: $(($uid:literal, $uname:literal, $umodule:ident, $uf:ident, $($uarg:ident),+));+ $(;)?) => {
        /// Function names in fixture plan order, each nul-terminated.
<<<<<<< HEAD
        pub const FUNCTION_NAMES: [&CStr; 60] = [$($name),+, c"expint_en", c"polygamma", $($tname),+, c"bessel_j_zero", c"bessel_y_zero", c"bessel_j_prime_zero", c"bessel_jy_nu", c"bessel_ik_nu", c"bessel_j_zeros"];
        /// Core argument names in C signature order for each number.
        pub const ARGUMENT_NAMES: [&[&str]; 60] = [$(&[$(stringify!($arg)),+]),+, &["n", "x"], &["n", "x"], $(&[$(stringify!($targ)),+]),+, &["n", "k"], &["n", "k"], &["n", "k"], &["nu", "x"], &["nu", "x"], &["n", "count"]];
=======
        pub const FUNCTION_NAMES: [&CStr; 105] = [$($name),+, c"expint_en", c"polygamma", $($tname),+, c"spherical_bessel_j", c"spherical_bessel_y", c"airy", c"airy_scaled", c"bessel_j_fill", c"bessel_y_fill", c"bessel_i_fill", c"bessel_ie_fill", c"bessel_k_fill", c"bessel_ke_fill", c"airy_ai_zeros", c"airy_aip_zeros", c"airy_bi_zeros", c"airy_bip_zeros", c"bessel_jn", c"bessel_yn", c"bessel_in", c"bessel_ine", c"bessel_kn", c"bessel_kne", $($uname),+];
        /// Core argument names in C signature order for each number.
        pub const ARGUMENT_NAMES: [&[&str]; 105] = [$(&[$(stringify!($arg)),+]),+, &["n", "x"], &["n", "x"], $(&[$(stringify!($targ)),+]),+, &["n", "x"], &["n", "x"], &["x"], &["x"], &["x", "len"], &["x", "len"], &["x", "len"], &["x", "len"], &["x", "len"], &["x", "len"], &["len"], &["len"], &["len"], &["len"], &["n", "x"], &["n", "x"], &["n", "x"], &["n", "x"], &["n", "x"], &["n", "x"], $(&[$(stringify!($uarg)),+]),+];
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
        /// Calls a numbered function, rounding arguments to `T` and replacing `out` on success.
        ///
        /// # Errors
        /// Returns `BadCall` for an invalid number or count, or `Core` for a core error.
        pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), CallError> {
            if function >= real_order::REAL_BASE {
                return real_order::call::<T>(function, args, out);
            }
            if function >= distributions::DIST_BASE {
                return distributions::call::<T>(function, args, out);
            }
            if function >= zeta::ZETA_BASE {
                return zeta::call::<T>(function, args, out);
            }
            if function >= stable::STABLE_BASE {
                return stable::call::<T>(function, args, out);
            }
            let names = ARGUMENT_NAMES.get(function as usize)
                .ok_or(CallError::BadCall("unknown function number"))?;
            if args.len() != names.len() {
                return Err(CallError::BadCall("wrong argument count"));
            }
            if (68..88).contains(&function) {
                return call_extra::<T>(function, args, out).map_err(CallError::Core);
            }
            let result = match (function, args) {
                (42 | 43, [n, x]) => {
                    let n = checked_order(*n).map_err(CallError::Core)?;
                    if function == 42 {
                        ricemath_special::incomplete_gamma::expint_en(n, T::from_f64(*x))
                    } else {
                        ricemath_special::polygamma::polygamma(n, T::from_f64(*x))
                    }
                }
                (54..=56, [n, k]) => {
                    let (n, k) = (checked_order(*n).map_err(CallError::Core)?, checked_order(*k).map_err(CallError::Core)?);
                    match function {
                        54 => ricemath_special::bessel_zeros::bessel_j_zero::<T>(n, k),
                        55 => ricemath_special::bessel_zeros::bessel_y_zero::<T>(n, k),
                        _ => ricemath_special::bessel_zeros::bessel_j_prime_zero::<T>(n, k),
                    }
                }
                (57 | 58, [nu, x]) => {
                    let (nu, x) = (T::from_f64(*nu), T::from_f64(*x));
                    let pair = if function == 57 {
                        ricemath_special::bessel_real::bessel_jy_nu(nu, x)
                    } else {
                        ricemath_special::bessel_real::bessel_ik_nu(nu, x)
                    }.map_err(CallError::Core)?;
                    out.clear();
                    out.push(pair.0.to_f64());
                    out.push(pair.1.to_f64());
                    return Ok(());
                }
                (59, [n, count]) => {
                    let n = checked_order(*n).map_err(CallError::Core)?;
                    let count = checked_order(*count).map_err(CallError::Core)?;
                    // A count above 100000 is refused: the module allocates the list.
                    if count > 100_000 {
                        return Err(CallError::Core(ricemath_special::Error::InvalidInput {
                            name: "count",
                            reason: "must be at most 100000",
                        }));
                    }
                    let mut zeros = vec![T::from_f64(0.0); count as usize];
                    ricemath_special::bessel_zeros::bessel_j_zeros(n, &mut zeros).map_err(CallError::Core)?;
                    out.clear();
                    out.extend(zeros.iter().map(|z| z.to_f64()));
                    return Ok(());
                }
                $(($id, [$($arg),+]) => ricemath_special::$module::$f($(T::from_f64(*$arg)),+),)+
                $(($tid, [$($targ),+]) => ricemath_special::$tmodule::$tf($(T::from_f64(*$targ)),+),)+
                $(($uid, [$($uarg),+]) => ricemath_special::$umodule::$uf($(T::from_f64(*$uarg)),+),)+
                _ => return Err(CallError::BadCall("wrong argument count")),
            }.map_err(CallError::Core)?;
            out.clear();
            out.push(result.to_f64());
            Ok(())
        }
        #[cfg(test)]
        mod dispatch_tests {
            use super::*;
            $(#[test]
            fn $f() {
                for value in [0.231_234_567_89, 0.714_567_891_23] {
                    let mut values = [value, value + 0.05, value + 0.1].into_iter();
                    $(let $arg = if stringify!($arg) == "ln_p" { -value } else if stringify!($arg) == "s" { value + 2.0 } else if stringify!($arg) == "k" { 0.0 } else if stringify!($arg) == "n" { 2.0 } else { values.next().unwrap_or(0.0) };)+
                    let mut out = vec![99.0, 98.0];
                    assert!(call::<f64>($id, &[$($arg),+], &mut out).is_ok());
                    assert_eq!(out.len(), 1);
                    assert_eq!(out.first().map(|v| v.to_bits()),
                        ricemath_special::$module::$f::<f64>($($arg),+).ok().map(f64::to_bits));
                    assert!(call::<f32>($id, &[$($arg),+], &mut out).is_ok());
                    assert_eq!(out.len(), 1);
                    assert_eq!(out.first().map(|v| v.to_bits()),
                        ricemath_special::$module::$f::<f32>($(<f32 as Float>::from_f64($arg)),+)
                            .ok().map(|v| f64::from(v).to_bits()));
                }
            })+
        }
    };
}
functions! {
    (0, c"beta", beta, beta, a, b);
    (1, c"beta_inc", incomplete_beta, beta_inc, a, b, x);
    (2, c"beta_inc_inv", beta_inc_inv, beta_inc_inv, a, b, p);
    (3, c"dawson", erfcx, dawson, x);
    (4, c"digamma", polygamma, digamma, x);
    (5, c"erf", erf, erf, x);
    (6, c"erf_inv", erf_inv, erf_inv, p);
    (7, c"erfc", erf, erfc, x);
    (8, c"erfc_inv", erf_inv, erfc_inv, q);
    (9, c"erfcx", erfcx, erfcx, x);
    (10, c"gamma", gamma, gamma, x);
    (11, c"gamma_p", incomplete_gamma, gamma_p, a, x);
    (12, c"gamma_p_inv", gamma_inv, gamma_p_inv, a, p);
    (13, c"gamma_q", incomplete_gamma, gamma_q, a, x);
    (14, c"gamma_q_inv", gamma_inv, gamma_q_inv, a, q);
    (15, c"gamma_ratio", gamma_ratio, gamma_ratio, a, b);
    (16, c"gamma_sign", gamma, gamma_sign, x);
    (17, c"ln_beta", beta, ln_beta, a, b);
    (18, c"ln_gamma", gamma, ln_gamma, x);
    (19, c"pochhammer", gamma_ratio, pochhammer, x, n);
    (20, c"trigamma", polygamma, trigamma, x);
    (21, c"erfi", erfcx, erfi, x);
    (22, c"ln_erfc", erfcx, ln_erfc, x);
    (23, c"normal_cdf", erfcx, normal_cdf, x);
    (24, c"ln_normal_cdf", erfcx, ln_normal_cdf, x);
    (25, c"normal_quantile", erf_inv, normal_quantile, p);
    (26, c"normal_quantile_upper", erf_inv, normal_quantile_upper, q);
    (27, c"ln_normal_quantile", erf_inv, ln_normal_quantile, ln_p);
    (28, c"binomial", gamma_ratio, binomial, n, k);
    (29, c"ln_binomial", gamma_ratio, ln_binomial, n, k);
    (30, c"ln_pochhammer", gamma_ratio, ln_pochhammer, x, n);
    (31, c"beta_inc_c", incomplete_beta, beta_inc_c, a, b, x);
    (32, c"student_t_cdf", incomplete_beta, student_t_cdf, df, t);
    (33, c"f_cdf", incomplete_beta, f_cdf, d1, d2, x);
    (34, c"f_sf", incomplete_beta, f_sf, d1, d2, x);
    (35, c"binomial_cdf", incomplete_beta, binomial_cdf, k, n, p);
    (36, c"expint_e1", incomplete_gamma, expint_e1, x);
    (37, c"hurwitz_zeta", polygamma, hurwitz_zeta, s, q);
    (38, c"zeta", polygamma, zeta, s);
    (39, c"zetac", polygamma, zetac, s);
    (40, c"dilog", polygamma, dilog, x);
    (41, c"dirichlet_eta", polygamma, dirichlet_eta, s);
    after_order:
    (44, c"struve_h0", struve, struve_h0, x);
    (45, c"struve_h1", struve, struve_h1, x);
    (46, c"struve_l0", struve, struve_l0, x);
    (47, c"struve_l1", struve, struve_l1, x);
<<<<<<< HEAD
    (48, c"bessel_j_nu", bessel_real, bessel_j_nu, nu, x);
    (49, c"bessel_y_nu", bessel_real, bessel_y_nu, nu, x);
    (50, c"bessel_i_nu", bessel_real, bessel_i_nu, nu, x);
    (51, c"bessel_k_nu", bessel_real, bessel_k_nu, nu, x);
    (52, c"bessel_i_nu_scaled", bessel_real, bessel_i_nu_scaled, nu, x);
    (53, c"bessel_k_nu_scaled", bessel_real, bessel_k_nu_scaled, nu, x);
=======
    (48, c"airy_ai", airy, airy_ai, x);
    (49, c"airy_aip", airy, airy_aip, x);
    (50, c"airy_bi", airy, airy_bi, x);
    (51, c"airy_bip", airy, airy_bip, x);
    (52, c"airy_aie", airy, airy_aie, x);
    (53, c"airy_aipe", airy, airy_aipe, x);
    (54, c"airy_bie", airy, airy_bie, x);
    (55, c"airy_bipe", airy, airy_bipe, x);
    (56, c"bessel_j0", bessel, bessel_j0, x);
    (57, c"bessel_j1", bessel, bessel_j1, x);
    (58, c"bessel_y0", bessel, bessel_y0, x);
    (59, c"bessel_y1", bessel, bessel_y1, x);
    (60, c"bessel_i0", bessel, bessel_i0, x);
    (61, c"bessel_i1", bessel, bessel_i1, x);
    (62, c"bessel_i0e", bessel, bessel_i0e, x);
    (63, c"bessel_i1e", bessel, bessel_i1e, x);
    (64, c"bessel_k0", bessel, bessel_k0, x);
    (65, c"bessel_k1", bessel, bessel_k1, x);
    (66, c"bessel_k0e", bessel, bessel_k0e, x);
    (67, c"bessel_k1e", bessel, bessel_k1e, x);
    tail_order:
    (88, c"fresnel_c", fresnel, fresnel_c, x);
    (89, c"fresnel_s", fresnel, fresnel_s, x);
    (90, c"fresnel_f", fresnel, fresnel_f, x);
    (91, c"fresnel_g", fresnel, fresnel_g, x);
    (92, c"sin_integral", trig_integrals, sin_integral, x);
    (93, c"sin_integral_si", trig_integrals, sin_integral_si, x);
    (94, c"cos_integral", trig_integrals, cos_integral, x);
    (95, c"cos_integral_cin", trig_integrals, cos_integral_cin, x);
    (96, c"sinh_integral", trig_integrals, sinh_integral, x);
    (97, c"cosh_integral", trig_integrals, cosh_integral, x);
    (98, c"trig_integral_f", trig_integrals, trig_integral_f, x);
    (99, c"trig_integral_g", trig_integrals, trig_integral_g, x);
    (100, c"expint_ein", expint_ei, expint_ein, x);
    (101, c"expint_ei", expint_ei, expint_ei, x);
    (102, c"expint_ei_scaled", expint_ei, expint_ei_scaled, x);
    (103, c"log_integral", expint_ei, log_integral, x);
    (104, c"log_integral_offset", expint_ei, log_integral_offset, s);
}
// Largest list a call may ask for; the core functions have their own, smaller limits.
const MAX_LEN: f64 = 1_048_576.0;
fn checked_len(n: f64) -> Result<usize, ricemath_special::Error> {
    if !(0.0..=MAX_LEN).contains(&n) || n - Float::floor(n) > 0.0 {
        return Err(ricemath_special::Error::InvalidInput {
            name: "len",
            reason: "must be a whole count in range",
        });
    }
    Ok(checked_order(n)? as usize)
}
// Functions 68 and above: whole-order, four-value, filled-list and zero-list forms.
fn call_extra<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), ricemath_special::Error> {
    use ricemath_special::{airy, bessel};
    type Fill<T> = fn(T, &mut [T]) -> Result<(), ricemath_special::Error>;
    type Zeros<T> = fn(&mut [T]) -> Result<(), ricemath_special::Error>;
    let arg = |i: usize| args.get(i).copied().unwrap_or(f64::NAN);
    let mut values: Vec<T> = Vec::new();
    match function {
        68 | 69 => {
            let n = checked_order(arg(0))?;
            let x = T::from_f64(arg(1));
            values.push(if function == 68 {
                bessel::spherical_bessel_j(n, x)?
            } else {
                bessel::spherical_bessel_y(n, x)?
            });
        }
        70 | 71 => {
            let x = T::from_f64(arg(0));
            let (a, b, c, d) = if function == 70 {
                airy::airy(x)?
            } else {
                airy::airy_scaled(x)?
            };
            values.extend([a, b, c, d]);
        }
        72..=77 => {
            let f: Fill<T> = match function {
                72 => bessel::bessel_j_fill,
                73 => bessel::bessel_y_fill,
                74 => bessel::bessel_i_fill,
                75 => bessel::bessel_ie_fill,
                76 => bessel::bessel_k_fill,
                _ => bessel::bessel_ke_fill,
            };
            values.resize(checked_len(arg(1))?, T::ZERO);
            f(T::from_f64(arg(0)), &mut values)?;
        }
        82..=87 => {
            let f: fn(i32, T) -> Result<T, ricemath_special::Error> = match function {
                82 => bessel::bessel_jn,
                83 => bessel::bessel_yn,
                84 => bessel::bessel_in,
                85 => bessel::bessel_ine,
                86 => bessel::bessel_kn,
                _ => bessel::bessel_kne,
            };
            let n = arg(0);
            if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&n)
                || n - Float::floor(n) > 0.0
            {
                return Err(ricemath_special::Error::InvalidInput {
                    name: "n",
                    reason: "must be a whole order in range",
                });
            }
            values.push(f(
                i32::try_from(n.to_string().parse::<i64>().unwrap_or(0)).unwrap_or(0),
                T::from_f64(arg(1)),
            )?);
        }
        _ => {
            let f: Zeros<T> = match function {
                78 => airy::airy_ai_zeros,
                79 => airy::airy_aip_zeros,
                80 => airy::airy_bi_zeros,
                _ => airy::airy_bip_zeros,
            };
            values.resize(checked_len(arg(0))?, T::ZERO);
            f(&mut values)?;
        }
    }
    out.clear();
    out.extend(values.iter().map(|v| v.to_f64()));
    Ok(())
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
}
/// Failure of a measured call: a detail ready for the caller.
pub type DetailError = Box<RmSpecialErrorDetail>;

fn text_detail(code: i32, field: &str, reason: &str) -> RmSpecialErrorDetail {
    let mut d = empty_detail();
    d.code = code;
    for (out, b) in d.field.iter_mut().take(31).zip(field.bytes()) {
        *out = c_char::from_ne_bytes([b]);
    }
    for (out, b) in d.reason.iter_mut().take(127).zip(reason.bytes()) {
        *out = c_char::from_ne_bytes([b]);
    }
    d
}

// Runs one `_propagate` core function. `vals` and `sds` hold the N measured inputs. The output is
// value, std_dev, N gradient entries and a note (0, or 1 + 256 * (input position + 1)).
fn go<T: Float, const N: usize>(
    names: &[&'static str],
    vals: &[f64],
    sds: &[f64],
    out: &mut Vec<f64>,
    f: impl FnOnce([T; N], [T; N], Option<[[T; N]; N]>) -> Result<Propagated<T, N>, UncertainError>,
) -> Result<(), DetailError> {
    let at = |s: &[f64], i: usize| T::from_f64(s.get(i).copied().unwrap_or(f64::NAN));
    let v: [T; N] = core::array::from_fn(|i| at(vals, i));
    let s: [T; N] = core::array::from_fn(|i| at(sds, i));
    let p = f(v, s, None).map_err(|e| Box::new(fault_u(&e, names).detail()))?;
    out.clear();
    out.push(p.output.value.to_f64());
    out.push(p.output.std_dev.to_f64());
    out.extend(p.gradient.iter().map(|g| g.to_f64()));
    let note = p.output.warning.map_or(0, |w| 1 + position(names, w.input));
    out.push(f64::from(note));
    Ok(())
}

// The exact leading inputs have zero gradient entries: insert them after the standard deviation.
fn shift_gradient(out: &mut Vec<f64>, exact: usize) {
    for _ in 0..exact {
        out.insert(2, 0.0);
    }
}

/// Calls a numbered function with measured inputs. `args` holds all values, then all standard
/// deviations. On success `out` holds value, `std_dev`, the gradient and a note code.
///
/// # Errors
/// Returns a detail for a bad call, a bad deviation or a core failure.
pub fn call_u<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), DetailError> {
    let bad = |r: &str| Box::new(text_detail(RM_SPECIAL_WASM_BAD_CALL, "", r));
    let names = *ARGUMENT_NAMES
        .get(function as usize)
        .ok_or_else(|| bad("unknown function number"))?;
    let n = names.len();
    if args.len() != 2 * n {
        return Err(bad("wrong argument count"));
    }
    if (48..88).contains(&function) {
        return Err(bad("no measured form for this function"));
    }
    let (v, s) = args.split_at(n);
    let exact_count = match function {
        35 => 2,
        42 | 43 => 1,
        _ => 0,
    };
    for (k, sd) in s.iter().take(exact_count).enumerate() {
        let name = names.get(k).copied().unwrap_or("");
        if !(sd.is_finite() && *sd >= 0.0) {
            return Err(Box::new(
                fault_u(&UncertainError::BadStdDev { input: name }, names).detail(),
            ));
        }
        if *sd != 0.0 {
            return Err(Box::new(text_detail(
                1 + position(names, name),
                "std_dev",
                "must be 0 for this input",
            )));
        }
    }
    dispatch_u::<T>(function, names, (v, s), out)
}

fn dispatch_u<T: Float>(
    function: u32,
    names: &[&'static str],
    (v, s): (&[f64], &[f64]),
    out: &mut Vec<f64>,
) -> Result<(), DetailError> {
    use ricemath_special::{
        beta, beta_inc_inv as bii, erf, erf_inv, erfcx, expint_ei, fresnel, gamma, gamma_inv,
        gamma_ratio, incomplete_beta as ib, incomplete_gamma as ig, polygamma, struve,
        trig_integrals,
    };
    let bad = |r: &str| Box::new(text_detail(RM_SPECIAL_WASM_BAD_CALL, "", r));
    macro_rules! g {
        ($f:expr) => {
            go::<T, _>(names, v, s, out, $f)
        };
    }
    match function {
        16 | 90 | 91 | 93 | 95 | 98 | 99 => Err(bad("no measured form for this function")),
        0 => g!(beta::beta_propagate),
        1 => g!(ib::beta_inc_propagate),
        2 => g!(bii::beta_inc_inv_propagate),
        3 => g!(erfcx::dawson_propagate),
        4 => g!(polygamma::digamma_propagate),
        5 => g!(erf::erf_propagate),
        6 => g!(erf_inv::erf_inv_propagate),
        7 => g!(erf::erfc_propagate),
        8 => g!(erf_inv::erfc_inv_propagate),
        9 => g!(erfcx::erfcx_propagate),
        10 => g!(gamma::gamma_propagate),
        11 => g!(ig::gamma_p_propagate),
        12 => g!(gamma_inv::gamma_p_inv_propagate),
        13 => g!(ig::gamma_q_propagate),
        14 => g!(gamma_inv::gamma_q_inv_propagate),
        15 => g!(gamma_ratio::gamma_ratio_propagate),
        17 => g!(beta::ln_beta_propagate),
        18 => g!(gamma::ln_gamma_propagate),
        19 => g!(gamma_ratio::pochhammer_propagate),
        20 => g!(polygamma::trigamma_propagate),
        21 => g!(erfcx::erfi_propagate),
        22 => g!(erfcx::ln_erfc_propagate),
        23 => g!(erfcx::normal_cdf_propagate),
        24 => g!(erfcx::ln_normal_cdf_propagate),
        25 => g!(erf_inv::normal_quantile_propagate),
        26 => g!(erf_inv::normal_quantile_upper_propagate),
        27 => g!(erf_inv::ln_normal_quantile_propagate),
        28 => g!(gamma_ratio::binomial_propagate),
        29 => g!(gamma_ratio::ln_binomial_propagate),
        30 => g!(gamma_ratio::ln_pochhammer_propagate),
        31 => g!(ib::beta_inc_c_propagate),
        32 => g!(ib::student_t_cdf_propagate),
        33 => g!(ib::f_cdf_propagate),
        34 => g!(ib::f_sf_propagate),
        35 | 42 | 43 => dispatch_exact::<T>(function, names, (v, s), out),
        36 => g!(ig::expint_e1_propagate),
        37 => g!(polygamma::hurwitz_zeta_propagate),
        38 => g!(polygamma::zeta_propagate),
        39 => g!(polygamma::zetac_propagate),
        40 => g!(polygamma::dilog_propagate),
        41 => g!(polygamma::dirichlet_eta_propagate),
        44 => g!(struve::struve_h0_propagate),
        45 => g!(struve::struve_h1_propagate),
        46 => g!(struve::struve_l0_propagate),
        47 => g!(struve::struve_l1_propagate),
<<<<<<< HEAD
        _ => Err(bad("no measured form, or unknown function number")),
=======
        88 => g!(fresnel::fresnel_c_propagate),
        89 => g!(fresnel::fresnel_s_propagate),
        92 => g!(trig_integrals::sin_integral_propagate),
        94 => g!(trig_integrals::cos_integral_propagate),
        96 => g!(trig_integrals::sinh_integral_propagate),
        97 => g!(trig_integrals::cosh_integral_propagate),
        100 => g!(expint_ei::expint_ein_propagate),
        101 => g!(expint_ei::expint_ei_propagate),
        102 => g!(expint_ei::expint_ei_scaled_propagate),
        103 => g!(expint_ei::log_integral_propagate),
        104 => g!(expint_ei::log_integral_offset_propagate),
        _ => Err(bad("unknown function number")),
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
    }
}
// Functions whose leading inputs are exact whole numbers or counts.
fn dispatch_exact<T: Float>(
    function: u32,
    names: &[&'static str],
    (v, s): (&[f64], &[f64]),
    out: &mut Vec<f64>,
) -> Result<(), DetailError> {
    use ricemath_special::{incomplete_beta as ib, incomplete_gamma as ig, polygamma};
    let bad = |r: &str| Box::new(text_detail(RM_SPECIAL_WASM_BAD_CALL, "", r));
    match function {
        35 => match (v, s) {
            ([k, count, vr @ ..], [_, _, sr @ ..]) => {
                let (k, count) = (T::from_f64(*k), T::from_f64(*count));
                go::<T, 1>(names, vr, sr, out, |a, b, c| {
                    ib::binomial_cdf_propagate(k, count, a, b, c)
                })
                .map(|()| shift_gradient(out, 2))
            }
            _ => Err(bad("wrong argument count")),
        },
        42 | 43 => match (v, s) {
            ([n0, vr @ ..], [_, sr @ ..]) => {
                let order =
                    checked_order(*n0).map_err(|e| Box::new(fault_of(&e, names).detail()))?;
                let r = if function == 42 {
                    go::<T, 1>(names, vr, sr, out, |a, b, c| {
                        ig::expint_en_propagate(order, a, b, c)
                    })
                } else {
                    go::<T, 1>(names, vr, sr, out, |a, b, c| {
                        polygamma::polygamma_propagate(order, a, b, c)
                    })
                };
                r.map(|()| shift_gradient(out, 1))
            }
            _ => Err(bad("wrong argument count")),
        },
        _ => Err(bad("unknown function number")),
    }
}
fn checked_order(n: f64) -> Result<u32, ricemath_special::Error> {
    if !n.is_finite() || n < 0.0 || n > f64::from(u32::MAX) || n - Float::floor(n) > 0.0 {
        return Err(ricemath_special::Error::InvalidInput {
            name: "n",
            reason: "must be a whole order in range",
        });
    }
    if n == 0.0 {
        return Ok(0);
    }
    n.to_string()
        .parse()
        .map_err(|_| ricemath_special::Error::InvalidInput {
            name: "n",
            reason: "must be a whole order in range",
        })
}
fn empty_detail() -> RmSpecialErrorDetail {
    RmSpecialErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
struct State {
    args: Vec<f64>,
    results: Vec<f64>,
    detail: RmSpecialErrorDetail,
}
std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        args: Vec::new(), results: Vec::new(), detail: empty_detail(),
    });
}
fn args_ptr(count: u32) -> *mut f64 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.args.clear();
        s.args.resize(count as usize, 0.0);
        s.args.as_mut_ptr()
    })
}
/// One bulk call for a whole column: the loop is inside the module.
/// The argument list holds the first column (`len_a` values), then the second (`len_b` values, none for
/// one input). A column of length 1 is used for every row. The result list holds `rows` values, then
/// `rows` status codes (as f64). Returns 0, or `RM_SPECIAL_WASM_BAD_CALL` for a mistake in the call.
fn run_bulk(function: u32, rows: u32, len_a: u32, len_b: u32) -> i32 {
    use ricemath_special::bulk;
    let Some(id) = FUNCTION_NAMES
        .get(function as usize)
        .and_then(|n| n.to_str().ok())
        .and_then(bulk::function_id)
    else {
        return STATE.with(|s| bad_detail(&mut s.borrow_mut().detail, "function has no bulk call"));
    };
    let arity = bulk::function_info(id).map_or(0, |i| i.inputs.len());
    let (la, lb) = (len_a as usize, len_b as usize);
    let n = rows as usize;
    STATE.with(|s| {
        let State {
            args,
            results,
            detail,
        } = &mut *s.borrow_mut();
        let (a, rest) = args.split_at(la.min(args.len()));
        let b = rest.get(..lb).unwrap_or(&[]);
        if a.len() != la || (arity == 2 && b.len() != lb) {
            return bad_detail(detail, "argument list is too short");
        }
        let columns = [a, b];
        let Some(inputs) = columns.get(..arity) else {
            return bad_detail(detail, "wrong argument count");
        };
        results.clear();
        results.resize(2 * n, 0.0);
        let mut status = vec![0_i32; n];
        let (out, codes) = results.split_at_mut(n);
        if bulk::call_batch(id, inputs, &mut [out], &mut status).is_err() {
            results.clear();
            return bad_detail(detail, "column lengths differ");
        }
        for (slot, code) in codes.iter_mut().zip(&status) {
            *slot = f64::from(*code);
        }
        *detail = empty_detail();
        0
    })
}
fn bad_detail(detail: &mut RmSpecialErrorDetail, reason: &str) -> i32 {
    let mut d = empty_detail();
    d.code = RM_SPECIAL_WASM_BAD_CALL;
    for (out, b) in d.reason.iter_mut().take(127).zip(reason.bytes()) {
        *out = c_char::from_ne_bytes([b]);
    }
    *detail = d;
    RM_SPECIAL_WASM_BAD_CALL
}
fn run_u<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let State {
            args,
            results,
            detail,
        } = &mut *s.borrow_mut();
        results.clear();
        *detail = match call_u::<T>(function, args, results) {
            Ok(()) => empty_detail(),
            Err(d) => {
                results.clear();
                *d
            }
        };
        detail.code
    })
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let State {
            args,
            results,
            detail,
        } = &mut *s.borrow_mut();
        results.clear();
        *detail = match call::<T>(function, args, results) {
            Ok(()) => empty_detail(),
            Err(CallError::Core(e)) => {
                let names = if function >= real_order::REAL_BASE {
                    real_order::argument_names(function)
                } else if function >= distributions::DIST_BASE {
                    distributions::argument_names(function)
                } else if function >= zeta::ZETA_BASE {
                    zeta::argument_names(function)
                } else if function >= stable::STABLE_BASE {
                    stable::argument_names(function)
                } else {
                    ARGUMENT_NAMES
                        .get(function as usize)
                        .copied()
                        .unwrap_or(&[])
                };
                fault_of(&e, names).detail()
            }
            Err(CallError::BadCall(reason)) => {
                let mut d = empty_detail();
                d.code = RM_SPECIAL_WASM_BAD_CALL;
                for (out, b) in d.reason.iter_mut().take(127).zip(reason.bytes()) {
                    *out = c_char::from_ne_bytes([b]);
                }
                d
            }
        };
        detail.code
    })
}
// The ABI uses wasm32 offsets. Native callers keep the same low address bits
// for metadata checks and must not dereference the returned offsets.
fn wasm_address<T>(pointer: *const T) -> u32 {
    let [a, b, c, d, ..] = (pointer as usize).to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}
macro_rules! exports {
    ($($doc:literal, $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $value:expr);+ $(;)?) => {
        $(#[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $value })+
    };
}
exports! {
    "Allocates and zeros f64 arguments; returns their address.",
    rm_special_wasm_args(count: u32) -> u32, wasm_address(args_ptr(count));
    "Runs a numbered function in f64 precision.",
    rm_special_wasm_call(function: u32) -> i32, run::<f64>(function);
    "Runs one bulk call for a whole column; results are the values, then the status codes.",
    rm_special_wasm_call_bulk(function: u32, rows: u32, len_a: u32, len_b: u32) -> i32, run_bulk(function, rows, len_a, len_b);
    "Runs in f32 precision, widening the result to f64.",
    rm_special_wasm_call_f32(function: u32) -> i32, run::<f32>(function);
    "Runs a measured call: values then deviations as arguments; results are `value`, `std_dev`, gradient, note.",
    rm_special_wasm_call_u(function: u32) -> i32, run_u::<f64>(function);
    "Runs a measured call in f32 precision, widening the results to f64.",
    rm_special_wasm_call_u_f32(function: u32) -> i32, run_u::<f32>(function);
    "Returns the address of the last call's f64 results.",
    rm_special_wasm_result_ptr() -> u32, STATE.with(|s| wasm_address(s.borrow().results.as_ptr()));
    "Returns one on success, zero after a failed call.",
    rm_special_wasm_result_len() -> u32, STATE.with(|s| u32::try_from(s.borrow().results.len()).unwrap_or(0));
    "Returns the address of the last call's 208-byte detail.",
    rm_special_wasm_detail_ptr() -> u32, STATE.with(|s| wasm_address(core::ptr::from_ref(&s.borrow().detail)));
    "Returns a nul-terminated core argument name, or zero for an unknown position.",
    rm_special_wasm_arg_name(function: u32, index: u32) -> u32, arg_name_ptr(function, index);
<<<<<<< HEAD
    "Returns the number of callable functions.", rm_special_wasm_function_count() -> u32, 60;
=======
    "Returns the number of callable functions.", rm_special_wasm_function_count() -> u32, 105;
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
    "Returns a nul-terminated function name, or zero for an unknown number.",
    rm_special_wasm_function_name(function: u32) -> u32,
    FUNCTION_NAMES.get(function as usize).map_or(0, |n| wasm_address(n.as_ptr()));
    "Returns the nul-terminated error kind name, including `bad_call` for code 100.",
    rm_special_wasm_kind_name(code: i32) -> u32, wasm_address(kind_name(code));
    "Returns the nul-terminated core library version.",
    rm_special_wasm_version() -> u32, wasm_address(ricemath_special_capi::rm_special_version());
}
std::thread_local! {
    static NAME: RefCell<[u8; 40]> = const { RefCell::new([0; 40]) };
}
fn arg_name_ptr(function: u32, index: u32) -> u32 {
    let Some(name) = ARGUMENT_NAMES
        .get(function as usize)
        .and_then(|names| names.get(index as usize))
    else {
        return 0;
    };
    NAME.with(|buffer| {
        let mut buffer = buffer.borrow_mut();
        *buffer = [0; 40];
        for (out, b) in buffer.iter_mut().take(39).zip(name.bytes()) {
            *out = b;
        }
        wasm_address(buffer.as_ptr())
    })
}
fn kind_name(code: i32) -> *const c_char {
    if code == RM_SPECIAL_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        ricemath_special_capi::rm_special_error_kind_name(code)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_special as core_math;
    #[test]
    fn wasm_addresses_preserve_low_32_bits() {
        for (address, expected) in [
            (0, 0),
            (1, 1),
            (0x1234_5678, 0x1234_5678),
            (0xffff_ffff, u32::MAX),
            (usize::MAX, u32::MAX),
        ] {
            let pointer = core::ptr::without_provenance::<u8>(address);
            assert_eq!(wasm_address(pointer), expected);
        }
    }
    #[test]
    fn measured_calls_keep_plain_value_bits_and_report_shape() {
        for id in (0..48_u32).filter(|id| *id != 16) {
            let n = ARGUMENT_NAMES[id as usize].len();
            let values: Vec<f64> = (0..n)
                .map(|i| 0.4 + 0.1 * f64::from(u8::try_from(i).unwrap_or(0)))
                .collect();
            let mut plain = Vec::new();
            let mut measured = Vec::new();
            // Whole orders for the exact inputs; the remaining values are interior points.
            let mut args = values.clone();
            if matches!(id, 42 | 43) {
                args[0] = 2.0;
            }
            if id == 35 {
                args[0] = 2.0;
                args[1] = 6.0;
            }
            if call::<f64>(id, &args, &mut plain).is_err() {
                continue;
            }
            args.extend(core::iter::repeat_n(0.0, n));
            assert!(
                call_u::<f64>(id, &args, &mut measured).is_ok(),
                "function {id}"
            );
            assert_eq!(measured.len(), n + 3, "function {id}");
            assert_eq!(measured[0].to_bits(), plain[0].to_bits(), "function {id}");
            assert_eq!(measured[1], 0.0, "function {id}");
        }
        let mut out = Vec::new();
        assert!(call_u::<f64>(16, &[0.5, 0.0], &mut out).is_err());
        assert!(call_u::<f64>(10, &[0.5], &mut out).is_err());
        let bad = call_u::<f64>(10, &[0.5, -1.0], &mut out).err();
        assert_eq!(bad.map(|d| d.code), Some(1 + 256));
    }
    fn set_args(values: &[f64]) {
        let ptr = args_ptr(u32::try_from(values.len()).unwrap_or(0));
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            assert_eq!(ptr, s.args.as_mut_ptr());
            s.args.copy_from_slice(values);
        });
    }
    #[test]
    fn core_errors_and_success_replace_state() {
        set_args(&[2.5, f64::NAN]);
        assert_eq!(run::<f64>(11), 513);
        let e = core_math::gamma_p(2.5, f64::NAN).err();
        assert!(e.is_some());
        let Some(e) = e else { return };
        STATE.with(|s| {
            let s = s.borrow();
            assert_eq!(s.results.len(), 0);
            assert_eq!(s.detail, fault_of(&e, &["a", "x"]).detail());
            assert_eq!(s.detail.field.first().map(|c| c.to_ne_bytes()), Some(*b"x"));
        });
        set_args(&[-3.0]);
        assert_eq!(run::<f64>(10), 2);
        STATE.with(|s| {
            assert_eq!(s.borrow().results.len(), 0);
            assert_eq!(s.borrow().detail.field, [0; 32]);
        });
        set_args(&[0.5]);
        assert_eq!(run::<f64>(10), 0);
        STATE.with(|s| {
            assert_eq!(s.borrow().detail, empty_detail());
            assert_eq!(s.borrow().results.len(), 1);
        });
        assert_eq!(run::<f32>(10), 0);
        STATE.with(|s| {
            assert_eq!(
                s.borrow().results,
                vec![f64::from(core_math::gamma(0.5_f32).unwrap_or(0.0))]
            );
        });
    }
    #[test]
    fn bad_calls_clear_results_and_record_reason() {
        for (id, args, reason) in [
<<<<<<< HEAD
            (60, vec![0.5], "unknown function number"),
=======
            (105, vec![0.5], "unknown function number"),
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
            (10, vec![0.5, 0.5], "wrong argument count"),
            (1, vec![0.5, 0.5], "wrong argument count"),
        ] {
            set_args(&[0.5]);
            assert_eq!(run::<f64>(10), 0);
            set_args(&args);
            assert_eq!(run::<f64>(id), 100);
            STATE.with(|s| {
                let s = s.borrow();
                assert_eq!(s.results.len(), 0);
                assert_eq!(s.detail.code, 100);
                assert_eq!(s.detail.field, [0; 32]);
                let text: Vec<u8> = s
                    .detail
                    .reason
                    .iter()
                    .map(|c| c.to_ne_bytes()[0])
                    .take_while(|&b| b != 0)
                    .collect();
                assert_eq!(text, reason.as_bytes());
            });
        }
    }
    #[test]
    fn names_follow_fixture_plan_and_metadata_matches() {
        let fixture = include_str!("../../tests/fixtures.rs");
        let plan = fixture
            .split("const PLAN: [&str; 21] = [")
            .nth(1)
            .and_then(|s| s.split("];").next())
            .unwrap_or("");
        let names: Vec<_> = plan
            .lines()
            .filter_map(|l| {
                l.trim()
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix("\","))
            })
            .collect();
        assert_eq!(
            FUNCTION_NAMES[..21]
                .iter()
                .map(|n| n.to_str().unwrap_or(""))
                .collect::<Vec<_>>(),
            names.as_slice()
        );
<<<<<<< HEAD
        assert_eq!(rm_special_wasm_function_count(), 60);
        assert_eq!(rm_special_wasm_function_name(60), 0);
=======
        assert_eq!(rm_special_wasm_function_count(), 105);
        assert_eq!(rm_special_wasm_function_name(105), 0);
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
        // SAFETY: kind_name returns a static, null-terminated C string.
        let name = unsafe { CStr::from_ptr(kind_name(100)) };
        assert_eq!(name.to_bytes(), b"bad_call");
        assert_eq!(
            kind_name(513),
            ricemath_special_capi::rm_special_error_kind_name(513)
        );
        assert_eq!(
            rm_special_wasm_version(),
            wasm_address(ricemath_special_capi::rm_special_version())
        );
        assert_eq!(env!("CARGO_PKG_VERSION"), core_math::VERSION);
        assert_eq!(size_of::<RmSpecialErrorDetail>(), 208);
    }
}
