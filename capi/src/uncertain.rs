//! Optional C interface for numbers with an uncertainty: the `_propagate` exports.
//! Outputs are written only on status 0, all together. Returned strings are static.

#[cfg(feature = "std")]
use super::RM_SPECIAL_PANIC;
use super::{Fault, RM_SPECIAL_INVALID_INPUT, RM_SPECIAL_NULL_POINTER};
use super::{RmSpecialErrorDetail, fault_of, finish};
use core::ffi::c_char;
use ricemath_special::Float;
use ricemath_special::uncertain::{Propagated, UncertainError};

/// The correlation matrix is not valid.
pub const RM_SPECIAL_INVALID_CORRELATION: i32 = 7;
/// The only output has no valid standard deviation.
pub const RM_SPECIAL_UNAVAILABLE: i32 = 8;
/// Note kind: an input range or a formula seam is near.
pub const RM_SPECIAL_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output has no valid value and deviation.
pub const RM_SPECIAL_NOTE_UNAVAILABLE: i32 = 2;

/// A value with its standard deviation (input layout, both precisions).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmMeasured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
}

/// A value with its standard deviation and a note (output layout, both precisions).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmMeasuredOut<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// Zero, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Returns a static nul-terminated text for a note.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_note_text(note: i32) -> *const c_char {
    match note & 255 {
        0 => c"no note",
        RM_SPECIAL_NOTE_NEAR_LIMIT => c"near_limit: an input is near a limit or a formula seam",
        RM_SPECIAL_NOTE_UNAVAILABLE => c"unavailable: the output has no valid value or deviation",
        _ => c"unknown note",
    }
    .as_ptr()
}

/// Returns 256 times the one-based position of `name` in `names`, or 0.
#[must_use]
pub fn position(names: &[&str], name: &str) -> i32 {
    names
        .iter()
        .position(|n| *n == name)
        .and_then(|k| i32::try_from(k + 1).ok())
        .and_then(|k| k.checked_mul(256))
        .unwrap_or(0)
}

/// Maps an uncertain-call error to a fault, keeping the field and reason.
#[must_use]
pub fn fault_u(e: &UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => Fault {
            code: RM_SPECIAL_INVALID_INPUT + position(names, input),
            field: "std_dev",
            reason: "must be finite and at least 0",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_SPECIAL_INVALID_CORRELATION,
            field: "correlation",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_SPECIAL_UNAVAILABLE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(p) => fault_of(p, names),
        _ => Fault {
            code: super::RM_SPECIAL_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

pub(crate) fn null(names: &[&str], extra: i32, field: &'static str) -> Fault {
    let k = i32::try_from(names.len()).unwrap_or(0) + extra;
    Fault {
        code: RM_SPECIAL_NULL_POINTER + 256 * k,
        field,
        reason: "the pointer is null",
    }
}

// SAFETY contract: p is valid for reads of at least i + 1 values.
unsafe fn read_at<T: Copy>(p: *const T, i: usize) -> T {
    // SAFETY: the caller guarantees the pointer covers index i.
    let q = unsafe { p.add(i) };
    // SAFETY: q is in bounds, aligned and readable.
    unsafe { q.read() }
}

// SAFETY contract: p is valid for writes of at least i + 1 values.
unsafe fn write_at<T: Copy>(p: *mut T, i: usize, v: T) {
    // SAFETY: the caller guarantees the pointer covers index i.
    let q = unsafe { p.add(i) };
    // SAFETY: q is in bounds, aligned and writable.
    unsafe { q.write(v) }
}

// SAFETY contract: input holds N values; correlation is null or N*N values (row-major);
// out is writable for one value; gradient is null or writable for N values.
unsafe fn run<T: Float, const N: usize>(
    names: &[&str; N],
    input: *const RmMeasured<T>,
    correlation: *const T,
    out: *mut RmMeasuredOut<T>,
    gradient: *mut T,
    f: impl FnOnce([T; N], [T; N], Option<[[T; N]; N]>) -> Result<Propagated<T, N>, UncertainError>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(null(names, 1, "out"));
    }
    if input.is_null() {
        return Err(null(names, 2, "in"));
    }
    // SAFETY: input is nonnull and the caller guarantees N readable values.
    let m: [RmMeasured<T>; N] = core::array::from_fn(|i| {
        // SAFETY: input is nonnull and the caller guarantees N readable values.
        unsafe { read_at(input, i) }
    });
    let value = m.map(|e| e.value);
    let sd = m.map(|e| e.std_dev);
    let corr = if correlation.is_null() {
        None
    } else {
        // SAFETY: the caller guarantees N*N readable values.
        Some(core::array::from_fn(|i| {
            core::array::from_fn(|j| {
                // SAFETY: the caller guarantees N*N readable values.
                unsafe { read_at(correlation, i * N + j) }
            })
        }))
    };
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| f(value, sd, corr)))
    else {
        return Err(Fault {
            code: RM_SPECIAL_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = f(value, sd, corr);
    let p = result.map_err(|e| fault_u(&e, names))?;
    let note = p
        .output
        .warning
        .map_or(0, |w| RM_SPECIAL_NOTE_NEAR_LIMIT + position(names, w.input));
    // SAFETY: out is nonnull, aligned and writable; all checks are done, so the writes are complete.
    unsafe {
        out.write(RmMeasuredOut {
            value: p.output.value,
            std_dev: p.output.std_dev,
            note,
        });
    }
    if !gradient.is_null() {
        for (i, g) in p.gradient.iter().enumerate() {
            // SAFETY: gradient is nonnull and the caller guarantees N writable values.
            unsafe { write_at(gradient, i, *g) };
        }
    }
    Ok(())
}

macro_rules! prop {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, [$($arg:literal),+]) => {
        prop!(@one $doc, $f64, f64, $core, [$($arg),+]);
        prop!(@one $doc, $f32, f32, $core, [$($arg),+]);
    };
    (@one $doc:literal, $name:ident, $ty:ty, $core:path, [$($arg:literal),+]) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `input` holds one measured value per input; `correlation` is null or holds
        /// the row-major matrix; `out` is writable for one value; `gradient` is null or
        /// writable for one value per input; `detail` is null or writable; no overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            input: *const RmMeasured<$ty>,
            correlation: *const $ty,
            out: *mut RmMeasuredOut<$ty>,
            gradient: *mut $ty,
            detail: *mut RmSpecialErrorDetail,
        ) -> i32 {
            // SAFETY: the caller guarantees the pointer contracts.
            let result = unsafe {
                run(&[$($arg),+], input, correlation, out, gradient, |v, s, c| {
                    $core(v, s, c)
                })
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! propx {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, [$($e:ident $(: $et:ty)?),+], [$($arg:literal),+]) => {
        propx!(@one $doc, $f64, f64, $core, [$($e $(: $et)?),+], [$($arg),+]);
        propx!(@one $doc, $f32, f32, $core, [$($e $(: $et)?),+], [$($arg),+]);
    };
    (@one $doc:literal, $name:ident, $ty:ty, $core:path, [$($e:ident $(: $et:ty)?),+], [$($arg:literal),+]) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// The pointer contracts of the other `_propagate` exports hold; `gradient` covers the
        /// measured inputs only.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($e: propx!(@ty $ty $(, $et)?),)+
            input: *const RmMeasured<$ty>,
            correlation: *const $ty,
            out: *mut RmMeasuredOut<$ty>,
            gradient: *mut $ty,
            detail: *mut RmSpecialErrorDetail,
        ) -> i32 {
            // SAFETY: the caller guarantees the pointer contracts.
            let result = unsafe {
                run(&[$($arg),+], input, correlation, out, gradient, |v, s, c| {
                    $core($($e,)+ v, s, c)
                })
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
    (@ty $ty:ty) => { $ty };
    (@ty $ty:ty, $et:ty) => { $et };
}

#[rustfmt::skip]
/// The `_propagate` exports.
pub mod exports {
    use super::{RmMeasured, RmMeasuredOut, RmSpecialErrorDetail, finish, run};
    use ricemath_special::{
        beta, beta_inc_inv as bii, erf, erf_inv, erfcx, gamma, gamma_inv, gamma_ratio,
        incomplete_beta as ib, incomplete_gamma as ig, polygamma, struve,
        expint_ei as ei, fresnel as fr, polylog as pl, stable as st, trig_integrals as ti,
    };
    prop!("Propagation for `gamma`.", rm_special_gamma_propagate, rm_special_gamma_propagate_f32, gamma::gamma_propagate, ["x"]);
    prop!("Propagation for `ln_gamma`.", rm_special_ln_gamma_propagate, rm_special_ln_gamma_propagate_f32, gamma::ln_gamma_propagate, ["x"]);
    prop!("Propagation for `digamma`.", rm_special_digamma_propagate, rm_special_digamma_propagate_f32, polygamma::digamma_propagate, ["x"]);
    prop!("Propagation for `trigamma`.", rm_special_trigamma_propagate, rm_special_trigamma_propagate_f32, polygamma::trigamma_propagate, ["x"]);
    prop!("Propagation for `erf`.", rm_special_erf_propagate, rm_special_erf_propagate_f32, erf::erf_propagate, ["x"]);
    prop!("Propagation for `erfc`.", rm_special_erfc_propagate, rm_special_erfc_propagate_f32, erf::erfc_propagate, ["x"]);
    prop!("Propagation for `erfcx`.", rm_special_erfcx_propagate, rm_special_erfcx_propagate_f32, erfcx::erfcx_propagate, ["x"]);
    prop!("Propagation for `dawson`.", rm_special_dawson_propagate, rm_special_dawson_propagate_f32, erfcx::dawson_propagate, ["x"]);
    prop!("Propagation for `erf_inv`.", rm_special_erf_inv_propagate, rm_special_erf_inv_propagate_f32, erf_inv::erf_inv_propagate, ["p"]);
    prop!("Propagation for `erfc_inv`.", rm_special_erfc_inv_propagate, rm_special_erfc_inv_propagate_f32, erf_inv::erfc_inv_propagate, ["q"]);
    prop!("Propagation for `beta`.", rm_special_beta_propagate, rm_special_beta_propagate_f32, beta::beta_propagate, ["a", "b"]);
    prop!("Propagation for `ln_beta`.", rm_special_ln_beta_propagate, rm_special_ln_beta_propagate_f32, beta::ln_beta_propagate, ["a", "b"]);
    prop!("Propagation for `gamma_ratio`.", rm_special_gamma_ratio_propagate, rm_special_gamma_ratio_propagate_f32, gamma_ratio::gamma_ratio_propagate, ["a", "b"]);
    prop!("Propagation for `pochhammer`.", rm_special_pochhammer_propagate, rm_special_pochhammer_propagate_f32, gamma_ratio::pochhammer_propagate, ["x", "n"]);
    prop!("Propagation for `gamma_p`.", rm_special_gamma_p_propagate, rm_special_gamma_p_propagate_f32, ig::gamma_p_propagate, ["a", "x"]);
    prop!("Propagation for `gamma_q`.", rm_special_gamma_q_propagate, rm_special_gamma_q_propagate_f32, ig::gamma_q_propagate, ["a", "x"]);
    prop!("Propagation for `gamma_p_inv`.", rm_special_gamma_p_inv_propagate, rm_special_gamma_p_inv_propagate_f32, gamma_inv::gamma_p_inv_propagate, ["a", "p"]);
    prop!("Propagation for `gamma_q_inv`.", rm_special_gamma_q_inv_propagate, rm_special_gamma_q_inv_propagate_f32, gamma_inv::gamma_q_inv_propagate, ["a", "q"]);
    prop!("Propagation for `beta_inc`.", rm_special_beta_inc_propagate, rm_special_beta_inc_propagate_f32, ib::beta_inc_propagate, ["a", "b", "x"]);
    prop!("Propagation for `beta_inc_inv`.", rm_special_beta_inc_inv_propagate, rm_special_beta_inc_inv_propagate_f32, bii::beta_inc_inv_propagate, ["a", "b", "p"]);
    prop!("Propagation for `erfi`.", rm_special_erfi_propagate, rm_special_erfi_propagate_f32, erfcx::erfi_propagate, ["x"]);
    prop!("Propagation for `ln_erfc`.", rm_special_ln_erfc_propagate, rm_special_ln_erfc_propagate_f32, erfcx::ln_erfc_propagate, ["x"]);
    prop!("Propagation for `normal_cdf`.", rm_special_normal_cdf_propagate, rm_special_normal_cdf_propagate_f32, erfcx::normal_cdf_propagate, ["x"]);
    prop!("Propagation for `ln_normal_cdf`.", rm_special_ln_normal_cdf_propagate, rm_special_ln_normal_cdf_propagate_f32, erfcx::ln_normal_cdf_propagate, ["x"]);
    prop!("Propagation for `normal_quantile`.", rm_special_normal_quantile_propagate, rm_special_normal_quantile_propagate_f32, erf_inv::normal_quantile_propagate, ["p"]);
    prop!("Propagation for `normal_quantile_upper`.", rm_special_normal_quantile_upper_propagate, rm_special_normal_quantile_upper_propagate_f32, erf_inv::normal_quantile_upper_propagate, ["q"]);
    prop!("Propagation for `ln_normal_quantile`.", rm_special_ln_normal_quantile_propagate, rm_special_ln_normal_quantile_propagate_f32, erf_inv::ln_normal_quantile_propagate, ["ln_p"]);
    prop!("Propagation for `binomial`.", rm_special_binomial_propagate, rm_special_binomial_propagate_f32, gamma_ratio::binomial_propagate, ["n", "k"]);
    prop!("Propagation for `ln_binomial`.", rm_special_ln_binomial_propagate, rm_special_ln_binomial_propagate_f32, gamma_ratio::ln_binomial_propagate, ["n", "k"]);
    prop!("Propagation for `ln_pochhammer`.", rm_special_ln_pochhammer_propagate, rm_special_ln_pochhammer_propagate_f32, gamma_ratio::ln_pochhammer_propagate, ["x", "n"]);
    prop!("Propagation for `beta_inc_c`.", rm_special_beta_inc_c_propagate, rm_special_beta_inc_c_propagate_f32, ib::beta_inc_c_propagate, ["a", "b", "x"]);
    prop!("Propagation for `student_t_cdf`.", rm_special_student_t_cdf_propagate, rm_special_student_t_cdf_propagate_f32, ib::student_t_cdf_propagate, ["df", "t"]);
    prop!("Propagation for `f_cdf`.", rm_special_f_cdf_propagate, rm_special_f_cdf_propagate_f32, ib::f_cdf_propagate, ["d1", "d2", "x"]);
    prop!("Propagation for `f_sf`.", rm_special_f_sf_propagate, rm_special_f_sf_propagate_f32, ib::f_sf_propagate, ["d1", "d2", "x"]);
    prop!("Propagation for `expint_e1`.", rm_special_expint_e1_propagate, rm_special_expint_e1_propagate_f32, ig::expint_e1_propagate, ["x"]);
    prop!("Propagation for `hurwitz_zeta`.", rm_special_hurwitz_zeta_propagate, rm_special_hurwitz_zeta_propagate_f32, polygamma::hurwitz_zeta_propagate, ["s", "q"]);
    prop!("Propagation for `zeta`.", rm_special_zeta_propagate, rm_special_zeta_propagate_f32, polygamma::zeta_propagate, ["s"]);
    prop!("Propagation for `zetac`.", rm_special_zetac_propagate, rm_special_zetac_propagate_f32, polygamma::zetac_propagate, ["s"]);
    prop!("Propagation for `dilog`.", rm_special_dilog_propagate, rm_special_dilog_propagate_f32, polygamma::dilog_propagate, ["x"]);
    prop!("Propagation for `dirichlet_eta`.", rm_special_dirichlet_eta_propagate, rm_special_dirichlet_eta_propagate_f32, polygamma::dirichlet_eta_propagate, ["s"]);
    prop!("Propagation for `struve_h0`.", rm_special_struve_h0_propagate, rm_special_struve_h0_propagate_f32, struve::struve_h0_propagate, ["x"]);
    prop!("Propagation for `struve_h1`.", rm_special_struve_h1_propagate, rm_special_struve_h1_propagate_f32, struve::struve_h1_propagate, ["x"]);
    prop!("Propagation for `struve_l0`.", rm_special_struve_l0_propagate, rm_special_struve_l0_propagate_f32, struve::struve_l0_propagate, ["x"]);
    prop!("Propagation for `struve_l1`.", rm_special_struve_l1_propagate, rm_special_struve_l1_propagate_f32, struve::struve_l1_propagate, ["x"]);
    prop!("Propagation for `sin_integral`.", rm_special_sin_integral_propagate, rm_special_sin_integral_propagate_f32, ti::sin_integral_propagate, ["x"]);
    prop!("Propagation for `cos_integral`.", rm_special_cos_integral_propagate, rm_special_cos_integral_propagate_f32, ti::cos_integral_propagate, ["x"]);
    prop!("Propagation for `sinh_integral`.", rm_special_sinh_integral_propagate, rm_special_sinh_integral_propagate_f32, ti::sinh_integral_propagate, ["x"]);
    prop!("Propagation for `cosh_integral`.", rm_special_cosh_integral_propagate, rm_special_cosh_integral_propagate_f32, ti::cosh_integral_propagate, ["x"]);
    prop!("Propagation for `expint_ein`.", rm_special_expint_ein_propagate, rm_special_expint_ein_propagate_f32, ei::expint_ein_propagate, ["x"]);
    prop!("Propagation for `expint_ei`.", rm_special_expint_ei_propagate, rm_special_expint_ei_propagate_f32, ei::expint_ei_propagate, ["x"]);
    prop!("Propagation for `expint_ei_scaled`.", rm_special_expint_ei_scaled_propagate, rm_special_expint_ei_scaled_propagate_f32, ei::expint_ei_scaled_propagate, ["x"]);
    prop!("Propagation for `log_integral`.", rm_special_log_integral_propagate, rm_special_log_integral_propagate_f32, ei::log_integral_propagate, ["x"]);
    prop!("Propagation for `log_integral_offset`.", rm_special_log_integral_offset_propagate, rm_special_log_integral_offset_propagate_f32, ei::log_integral_offset_propagate, ["x"]);
    prop!("Propagation for `fresnel_c`.", rm_special_fresnel_c_propagate, rm_special_fresnel_c_propagate_f32, fr::fresnel_c_propagate, ["x"]);
    prop!("Propagation for `fresnel_s`.", rm_special_fresnel_s_propagate, rm_special_fresnel_s_propagate_f32, fr::fresnel_s_propagate, ["x"]);
    prop!("Propagation for `log1pexp`.", rm_special_log1pexp_propagate, rm_special_log1pexp_propagate_f32, st::log1pexp_propagate, ["x"]);
    prop!("Propagation for `logit`.", rm_special_logit_propagate, rm_special_logit_propagate_f32, st::logit_propagate, ["p"]);
    prop!("Propagation for `expit`.", rm_special_expit_propagate, rm_special_expit_propagate_f32, st::expit_propagate, ["x"]);
    prop!("Propagation for `sinc`.", rm_special_sinc_propagate, rm_special_sinc_propagate_f32, st::sinc_propagate, ["x"]);
    prop!("Propagation for `exprel`.", rm_special_exprel_propagate, rm_special_exprel_propagate_f32, st::exprel_propagate, ["x"]);
    prop!("Propagation for `xlogy`.", rm_special_xlogy_propagate, rm_special_xlogy_propagate_f32, st::xlogy_propagate, ["x", "y"]);
    prop!("Propagation for `polylog`.", rm_special_polylog_propagate, rm_special_polylog_propagate_f32, pl::polylog_propagate, ["s", "x"]);
    prop!("Propagation for `fermi_dirac`.", rm_special_fermi_dirac_propagate, rm_special_fermi_dirac_propagate_f32, pl::fermi_dirac_propagate, ["s", "x"]);
    prop!("Propagation for `bose_einstein`.", rm_special_bose_einstein_propagate, rm_special_bose_einstein_propagate_f32, pl::bose_einstein_propagate, ["s", "x"]);
    propx!("Propagation for `binomial_cdf`; `k` and `n` are exact.", rm_special_binomial_cdf_propagate, rm_special_binomial_cdf_propagate_f32, ib::binomial_cdf_propagate, [k, n], ["p"]);
    propx!("Propagation for `expint_en`; `n` is exact.", rm_special_expint_en_propagate, rm_special_expint_en_propagate_f32, ig::expint_en_propagate, [n: u32], ["x"]);
    propx!("Propagation for `polygamma`; `n` is exact.", rm_special_polygamma_propagate, rm_special_polygamma_propagate_f32, polygamma::polygamma_propagate, [n: u32], ["x"]);
}
