//! Optional C interface with measured inputs and one measured output: the `_u` exports.
//! The output is written only on status 0. Inspect `note` even on status 0.

#[cfg(feature = "std")]
use super::RM_SPECIAL_PANIC;
use super::uncertain::{
    RM_SPECIAL_NOTE_NEAR_LIMIT, RmMeasured, RmMeasuredOut, fault_u, null, position,
};
use super::{Fault, RM_SPECIAL_INVALID_INPUT, RmSpecialErrorDetail, finish};
use ricemath_special::Float;
use ricemath_special::uncertain::{Measured, Uncertain, UncertainError};

// A measured input: the deviation must be finite and at least 0.
fn measure<T: Float>(
    names: &[&'static str],
    name: &'static str,
    m: RmMeasured<T>,
) -> Result<Measured<T>, Fault> {
    Measured::new(m.value, m.std_dev)
        .map_err(|_| fault_u(&UncertainError::BadStdDev { input: name }, names))
}

// An input that has no propagation (a count or a degree): its deviation must be 0.
fn exact<T: Float>(
    names: &[&'static str],
    name: &'static str,
    m: RmMeasured<T>,
) -> Result<T, Fault> {
    let checked = measure(names, name, m)?;
    if checked.std_dev() == T::ZERO {
        Ok(m.value)
    } else {
        Err(Fault {
            code: RM_SPECIAL_INVALID_INPUT + position(names, name),
            field: "std_dev",
            reason: "must be 0 for this input",
        })
    }
}

// SAFETY contract: out is null or writable for one value.
unsafe fn run_u<T: Float>(
    names: &[&'static str],
    out: *mut RmMeasuredOut<T>,
    f: impl FnOnce() -> Result<Uncertain<T>, Fault>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(null(names, 1, "out"));
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault {
            code: RM_SPECIAL_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    let u = result?;
    let note = u
        .warning
        .map_or(0, |w| RM_SPECIAL_NOTE_NEAR_LIMIT + position(names, w.input));
    // SAFETY: out is nonnull, aligned and writable; all checks are done.
    unsafe {
        out.write(RmMeasuredOut {
            value: u.value,
            std_dev: u.std_dev,
            note,
        });
    }
    Ok(())
}

macro_rules! meas {
    ($f64:ident, $f32:ident, $core:path, $($shape:tt)+) => {
        meas!(@one $f64, f64, $core, $($shape)+);
        meas!(@one $f32, f32, $core, $($shape)+);
    };
    (@one $name:ident, $ty:ty, $core:path, [$($a:ident),+]) => {
        meas!(@fn N, $name, $ty, [$($a),+], [$(stringify!($a)),+],
            ($($a: RmMeasured<$ty>),+),
            { $(let $a = measure(&N, stringify!($a), $a)?;)+ $core($($a),+).map_err(|e| fault_u(&e, &N)) });
    };
    (@one $name:ident, $ty:ty, $core:path, u32 [$n:ident; $($a:ident),+]) => {
        meas!(@fn N, $name, $ty, [$n, $($a),+], [stringify!($n), $(stringify!($a)),+],
            ($n: u32, $($a: RmMeasured<$ty>),+),
            { $(let $a = measure(&N, stringify!($a), $a)?;)+ $core($n, $($a),+).map_err(|e| fault_u(&e, &N)) });
    };
    (@one $name:ident, $ty:ty, $core:path, exact [$($e:ident),+] [$($a:ident),+]) => {
        meas!(@fn N, $name, $ty, [$($e),+, $($a),+], [$(stringify!($e)),+, $(stringify!($a)),+],
            ($($e: RmMeasured<$ty>,)+ $($a: RmMeasured<$ty>),+),
            { $(let $e = exact(&N, stringify!($e), $e)?;)+
              $(let $a = measure(&N, stringify!($a), $a)?;)+
              $core($($e,)+ $($a),+).map_err(|e| fault_u(&e, &N)) });
    };
    (@one $name:ident, $ty:ty, $core:path, wide [$($e:ident),+] [$a:ident]) => {
        meas!(@fn N, $name, $ty, [$($e),+, $a], [$(stringify!($e)),+, stringify!($a)],
            ($($e: RmMeasured<$ty>,)+ $a: RmMeasured<$ty>),
            { $(let $e = exact(&N, stringify!($e), $e)?.to_f64();)+
              let $a = measure(&N, stringify!($a), $a)?;
              let wide = Measured::new($a.value().to_f64(), $a.std_dev().to_f64())
                  .map_err(|_| fault_u(&UncertainError::BadStdDev { input: stringify!($a) }, &N))?;
              $core($($e,)+ wide).map_err(|e| fault_u(&e, &N)).map(|u| Uncertain {
                  value: <$ty as Float>::from_f64(u.value),
                  std_dev: <$ty as Float>::from_f64(u.std_dev),
                  warning: u.warning,
              }) });
    };
    (@fn $names:ident, $name:ident, $ty:ty, [$($all:ident),+], [$($label:expr),+], ($($params:tt)+), $body:block) => {
        /// Measured call: the plain parameters become measured numbers, the result a measured output.
        ///
        /// # Safety
        /// `out` is writable for one value; `detail` is null or writable; no overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($params)+,
            out: *mut RmMeasuredOut<$ty>,
            detail: *mut RmSpecialErrorDetail,
        ) -> i32 {
            const $names: [&str; { [$(stringify!($all)),+].len() }] = [$($label),+];
            // SAFETY: the caller guarantees the pointer contracts.
            let result = unsafe { run_u(&$names, out, || $body) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
/// The `_u` exports.
pub mod measured_exports {
    use super::{RmMeasured, RmMeasuredOut, RmSpecialErrorDetail, exact, fault_u, finish, measure, run_u};
    use ricemath_special::Float;
    use ricemath_special::uncertain::{Measured, Uncertain, UncertainError};
    use ricemath_special::{
        beta, beta_inc_inv as bii, erf, erf_inv, erfcx, gamma, gamma_inv, gamma_ratio,
        incomplete_beta as ib, incomplete_gamma as ig, polygamma, struve,
        bessel_real as br, expint_ei as ei, faddeeva as fa, fresnel as fr, hyp1f1 as hy,
        lambert_w as lw, polylog as pl, stable as st, trig_integrals as ti,
    };
    meas!(rm_special_bessel_j_nu_u, rm_special_bessel_j_nu_u_f32, ricemath_special::bessel_real::bessel_j_nu_u, exact [nu] [x]);
    meas!(rm_special_bessel_y_nu_u, rm_special_bessel_y_nu_u_f32, ricemath_special::bessel_real::bessel_y_nu_u, exact [nu] [x]);
    meas!(rm_special_bessel_i_nu_u, rm_special_bessel_i_nu_u_f32, ricemath_special::bessel_real::bessel_i_nu_u, exact [nu] [x]);
    meas!(rm_special_bessel_k_nu_u, rm_special_bessel_k_nu_u_f32, ricemath_special::bessel_real::bessel_k_nu_u, exact [nu] [x]);
    meas!(rm_special_bessel_i_nu_scaled_u, rm_special_bessel_i_nu_scaled_u_f32, ricemath_special::bessel_real::bessel_i_nu_scaled_u, exact [nu] [x]);
    meas!(rm_special_bessel_k_nu_scaled_u, rm_special_bessel_k_nu_scaled_u_f32, ricemath_special::bessel_real::bessel_k_nu_scaled_u, exact [nu] [x]);
    meas!(rm_special_gamma_u, rm_special_gamma_u_f32, gamma::gamma_u, [x]);
    meas!(rm_special_ln_gamma_u, rm_special_ln_gamma_u_f32, gamma::ln_gamma_u, [x]);
    meas!(rm_special_digamma_u, rm_special_digamma_u_f32, polygamma::digamma_u, [x]);
    meas!(rm_special_trigamma_u, rm_special_trigamma_u_f32, polygamma::trigamma_u, [x]);
    meas!(rm_special_erf_u, rm_special_erf_u_f32, erf::erf_u, [x]);
    meas!(rm_special_erfc_u, rm_special_erfc_u_f32, erf::erfc_u, [x]);
    meas!(rm_special_erfcx_u, rm_special_erfcx_u_f32, erfcx::erfcx_u, [x]);
    meas!(rm_special_dawson_u, rm_special_dawson_u_f32, erfcx::dawson_u, [x]);
    meas!(rm_special_erf_inv_u, rm_special_erf_inv_u_f32, erf_inv::erf_inv_u, [p]);
    meas!(rm_special_erfc_inv_u, rm_special_erfc_inv_u_f32, erf_inv::erfc_inv_u, [q]);
    meas!(rm_special_beta_u, rm_special_beta_u_f32, beta::beta_u, [a, b]);
    meas!(rm_special_ln_beta_u, rm_special_ln_beta_u_f32, beta::ln_beta_u, [a, b]);
    meas!(rm_special_gamma_ratio_u, rm_special_gamma_ratio_u_f32, gamma_ratio::gamma_ratio_u, [a, b]);
    meas!(rm_special_pochhammer_u, rm_special_pochhammer_u_f32, gamma_ratio::pochhammer_u, [x, n]);
    meas!(rm_special_gamma_p_u, rm_special_gamma_p_u_f32, ig::gamma_p_u, [a, x]);
    meas!(rm_special_gamma_q_u, rm_special_gamma_q_u_f32, ig::gamma_q_u, [a, x]);
    meas!(rm_special_gamma_p_inv_u, rm_special_gamma_p_inv_u_f32, gamma_inv::gamma_p_inv_u, [a, p]);
    meas!(rm_special_gamma_q_inv_u, rm_special_gamma_q_inv_u_f32, gamma_inv::gamma_q_inv_u, [a, q]);
    meas!(rm_special_beta_inc_u, rm_special_beta_inc_u_f32, ib::beta_inc_u, [a, b, x]);
    meas!(rm_special_beta_inc_inv_u, rm_special_beta_inc_inv_u_f32, bii::beta_inc_inv_u, [a, b, p]);
    meas!(rm_special_erfi_u, rm_special_erfi_u_f32, erfcx::erfi_u, [x]);
    meas!(rm_special_ln_erfc_u, rm_special_ln_erfc_u_f32, erfcx::ln_erfc_u, [x]);
    meas!(rm_special_normal_cdf_u, rm_special_normal_cdf_u_f32, erfcx::normal_cdf_u, [x]);
    meas!(rm_special_ln_normal_cdf_u, rm_special_ln_normal_cdf_u_f32, erfcx::ln_normal_cdf_u, [x]);
    meas!(rm_special_normal_quantile_u, rm_special_normal_quantile_u_f32, erf_inv::normal_quantile_u, [p]);
    meas!(rm_special_normal_quantile_upper_u, rm_special_normal_quantile_upper_u_f32, erf_inv::normal_quantile_upper_u, [q]);
    meas!(rm_special_ln_normal_quantile_u, rm_special_ln_normal_quantile_u_f32, erf_inv::ln_normal_quantile_u, [ln_p]);
    meas!(rm_special_binomial_u, rm_special_binomial_u_f32, gamma_ratio::binomial_u, [n, k]);
    meas!(rm_special_ln_binomial_u, rm_special_ln_binomial_u_f32, gamma_ratio::ln_binomial_u, [n, k]);
    meas!(rm_special_ln_pochhammer_u, rm_special_ln_pochhammer_u_f32, gamma_ratio::ln_pochhammer_u, [x, n]);
    meas!(rm_special_beta_inc_c_u, rm_special_beta_inc_c_u_f32, ib::beta_inc_c_u, [a, b, x]);
    meas!(rm_special_student_t_cdf_u, rm_special_student_t_cdf_u_f32, ib::student_t_cdf_u, [df, t]);
    meas!(rm_special_f_cdf_u, rm_special_f_cdf_u_f32, ib::f_cdf_u, [d1, d2, x]);
    meas!(rm_special_f_sf_u, rm_special_f_sf_u_f32, ib::f_sf_u, [d1, d2, x]);
    meas!(rm_special_binomial_cdf_u, rm_special_binomial_cdf_u_f32, ib::binomial_cdf_u, exact [k, n] [p]);
    meas!(rm_special_expint_en_u, rm_special_expint_en_u_f32, ig::expint_en_u, u32 [n; x]);
    meas!(rm_special_expint_e1_u, rm_special_expint_e1_u_f32, ig::expint_e1_u, [x]);
    meas!(rm_special_polygamma_u, rm_special_polygamma_u_f32, polygamma::polygamma_u, u32 [n; x]);
    meas!(rm_special_hurwitz_zeta_u, rm_special_hurwitz_zeta_u_f32, polygamma::hurwitz_zeta_u, [s, q]);
    meas!(rm_special_zeta_u, rm_special_zeta_u_f32, polygamma::zeta_u, [s]);
    meas!(rm_special_zetac_u, rm_special_zetac_u_f32, polygamma::zetac_u, [s]);
    meas!(rm_special_dilog_u, rm_special_dilog_u_f32, polygamma::dilog_u, [x]);
    meas!(rm_special_dirichlet_eta_u, rm_special_dirichlet_eta_u_f32, polygamma::dirichlet_eta_u, [s]);
    meas!(rm_special_struve_h0_u, rm_special_struve_h0_u_f32, struve::struve_h0_u, [x]);
    meas!(rm_special_struve_h1_u, rm_special_struve_h1_u_f32, struve::struve_h1_u, [x]);
    meas!(rm_special_struve_l0_u, rm_special_struve_l0_u_f32, struve::struve_l0_u, [x]);
    meas!(rm_special_struve_l1_u, rm_special_struve_l1_u_f32, struve::struve_l1_u, [x]);
    meas!(rm_special_sin_integral_u, rm_special_sin_integral_u_f32, ti::sin_integral_u, [x]);
    meas!(rm_special_cos_integral_u, rm_special_cos_integral_u_f32, ti::cos_integral_u, [x]);
    meas!(rm_special_sinh_integral_u, rm_special_sinh_integral_u_f32, ti::sinh_integral_u, [x]);
    meas!(rm_special_cosh_integral_u, rm_special_cosh_integral_u_f32, ti::cosh_integral_u, [x]);
    meas!(rm_special_expint_ein_u, rm_special_expint_ein_u_f32, ei::expint_ein_u, [x]);
    meas!(rm_special_expint_ei_u, rm_special_expint_ei_u_f32, ei::expint_ei_u, [x]);
    meas!(rm_special_expint_ei_scaled_u, rm_special_expint_ei_scaled_u_f32, ei::expint_ei_scaled_u, [x]);
    meas!(rm_special_log_integral_u, rm_special_log_integral_u_f32, ei::log_integral_u, [x]);
    meas!(rm_special_log_integral_offset_u, rm_special_log_integral_offset_u_f32, ei::log_integral_offset_u, [x]);
    meas!(rm_special_fresnel_c_u, rm_special_fresnel_c_u_f32, fr::fresnel_c_u, [x]);
    meas!(rm_special_fresnel_s_u, rm_special_fresnel_s_u_f32, fr::fresnel_s_u, [x]);
    meas!(rm_special_log1pexp_u, rm_special_log1pexp_u_f32, st::log1pexp_u, [x]);
    meas!(rm_special_logit_u, rm_special_logit_u_f32, st::logit_u, [p]);
    meas!(rm_special_expit_u, rm_special_expit_u_f32, st::expit_u, [x]);
    meas!(rm_special_sinc_u, rm_special_sinc_u_f32, st::sinc_u, [x]);
    meas!(rm_special_exprel_u, rm_special_exprel_u_f32, st::exprel_u, [x]);
    meas!(rm_special_xlogy_u, rm_special_xlogy_u_f32, st::xlogy_u, [x, y]);
    meas!(rm_special_polylog_u, rm_special_polylog_u_f32, pl::polylog_u, [s, x]);
    meas!(rm_special_fermi_dirac_u, rm_special_fermi_dirac_u_f32, pl::fermi_dirac_u, [s, x]);
    meas!(rm_special_bose_einstein_u, rm_special_bose_einstein_u_f32, pl::bose_einstein_u, [s, x]);
    meas!(rm_special_bessel_j_nu_u, rm_special_bessel_j_nu_u_f32, br::bessel_j_nu_u, exact [nu] [x]);
    meas!(rm_special_bessel_y_nu_u, rm_special_bessel_y_nu_u_f32, br::bessel_y_nu_u, exact [nu] [x]);
    meas!(rm_special_bessel_i_nu_u, rm_special_bessel_i_nu_u_f32, br::bessel_i_nu_u, exact [nu] [x]);
    meas!(rm_special_bessel_k_nu_u, rm_special_bessel_k_nu_u_f32, br::bessel_k_nu_u, exact [nu] [x]);
    meas!(rm_special_bessel_i_nu_scaled_u, rm_special_bessel_i_nu_scaled_u_f32, br::bessel_i_nu_scaled_u, exact [nu] [x]);
    meas!(rm_special_bessel_k_nu_scaled_u, rm_special_bessel_k_nu_scaled_u_f32, br::bessel_k_nu_scaled_u, exact [nu] [x]);
    meas!(rm_special_hyp1f1_u, rm_special_hyp1f1_u_f32, hy::hyp1f1_u, wide [a, b] [x]);
    meas!(rm_special_hyperu_u, rm_special_hyperu_u_f32, hy::hyperu_u, wide [a, b] [x]);
    meas!(rm_special_lambert_w0_u, rm_special_lambert_w0_u_f32, lw::lambert_w0_u, [x]);
    meas!(rm_special_lambert_wm1_u, rm_special_lambert_wm1_u_f32, lw::lambert_wm1_u, [x]);
    meas!(rm_special_wright_omega_u, rm_special_wright_omega_u_f32, lw::wright_omega_u, [x]);
    meas!(rm_special_voigt_profile_u, rm_special_voigt_profile_u_f32, fa::voigt_profile_u, [x, sigma, gamma]);
}
