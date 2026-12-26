//! Stateless C interface to `ricemath-special`.
//! Outputs are written only on status 0. Returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_special::Error;

mod bulk;
pub use bulk::*;
mod uncertain;
pub use uncertain::exports::*;
mod measured;
pub use measured::measured_exports::*;
pub use measured::*;
pub use uncertain::*;

// The core functions return errors and do not panic. A no_std static library
// supplies the final panic handler and requires an aborting panic strategy.
#[cfg(all(not(feature = "std"), not(test)))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// The operation succeeded.
pub const RM_SPECIAL_OK: i32 = 0;
/// An input is invalid.
pub const RM_SPECIAL_INVALID_INPUT: i32 = 1;
/// No finite value exists.
pub const RM_SPECIAL_NO_VALUE: i32 = 2;
/// The iteration did not converge.
pub const RM_SPECIAL_NO_CONVERGENCE: i32 = 3;
/// The output pointer is null.
pub const RM_SPECIAL_NULL_POINTER: i32 = 4;
/// The core call panicked.
pub const RM_SPECIAL_PANIC: i32 = 5;
/// The core returned an unrecognized error variant.
pub const RM_SPECIAL_UNKNOWN_ERROR: i32 = 6;

/// Encodes the error kind and the position of a named invalid input.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    let kind = match e {
        Error::InvalidInput { .. } => RM_SPECIAL_INVALID_INPUT,
        Error::NoValue { .. } => RM_SPECIAL_NO_VALUE,
        Error::NoConvergence { .. } => RM_SPECIAL_NO_CONVERGENCE,
        _ => RM_SPECIAL_UNKNOWN_ERROR,
    };
    let offset = if let Error::InvalidInput { name, .. } = e {
        inputs
            .iter()
            .position(|input| input == name)
            .and_then(|k| i32::try_from(k).ok())
            .and_then(|k| k.checked_add(1))
            .and_then(|k| k.checked_mul(256))
            .unwrap_or(0)
    } else {
        0
    };
    kind + offset
}

/// Caller-owned error details, shared by both floating-point precisions.
/// Numeric fields are zero unless their corresponding `set` bit is present.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSpecialErrorDetail {
    /// The complete C status code, including the argument position.
    pub code: i32,
    /// Bits identifying valid numeric fields; always zero in this crate.
    pub set: u32,
    /// Expected count, valid only with `RM_SPECIAL_DETAIL_EXPECTED`.
    pub expected: u64,
    /// Observed count, valid only with `RM_SPECIAL_DETAIL_FOUND`.
    pub found: u64,
    /// Index, valid only with `RM_SPECIAL_DETAIL_INDEX`.
    pub index: u64,
    /// Expected value, valid only with `RM_SPECIAL_DETAIL_EXPECTED_VALUE`.
    pub expected_value: f64,
    /// Observed value, valid only with `RM_SPECIAL_DETAIL_FOUND_VALUE`.
    pub found_value: f64,
    /// Core argument name as nul-terminated UTF-8, or empty.
    pub field: [c_char; 32],
    /// Explanation as nul-terminated UTF-8, or empty on success.
    pub reason: [c_char; 128],
}

/// The expected count is valid.
pub const RM_SPECIAL_DETAIL_EXPECTED: u32 = 1;
/// The observed count is valid.
pub const RM_SPECIAL_DETAIL_FOUND: u32 = 2;
/// The index is valid.
pub const RM_SPECIAL_DETAIL_INDEX: u32 = 4;
/// The expected value is valid.
pub const RM_SPECIAL_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The observed value is valid.
pub const RM_SPECIAL_DETAIL_FOUND_VALUE: u32 = 16;

/// Compact error carried until the final C boundary write.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// Maps a core error without changing its field name or explanation.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

fn text<const N: usize>(s: &str) -> [c_char; N] {
    let mut buffer = [0; N];
    let len = s
        .char_indices()
        .map(|(i, c)| i + c.len_utf8())
        .take_while(|&end| end < N)
        .last()
        .unwrap_or(0);
    for (out, byte) in buffer.iter_mut().zip(s.bytes().take(len)) {
        *out = c_char::from_ne_bytes([byte]);
    }
    buffer
}

impl Fault {
    /// Expands the error into a zero-padded, caller-owned detail struct.
    #[must_use]
    pub fn detail(&self) -> RmSpecialErrorDetail {
        RmSpecialErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: text(self.field),
            reason: text(self.reason),
        }
    }
}

// SAFETY contract: detail is null or aligned and writable for one detail struct.
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmSpecialErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: the caller guarantees alignment and writability; no read is needed.
        unsafe {
            detail.write(fault.detail());
        }
    }
    fault.code
}

// SAFETY contract: out must be null or aligned and writable for one T.
unsafe fn call<T: Copy>(
    out: *mut T,
    inputs: &[&str],
    f: impl FnOnce() -> Result<T, Error>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(Fault {
            code: RM_SPECIAL_NULL_POINTER + 256 * (i32::try_from(inputs.len()).unwrap_or(0) + 1),
            field: "out",
            reason: "the pointer is null",
        });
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
    match result {
        Ok(value) => {
            // SAFETY: out is nonnull and the caller guarantees alignment and writability.
            unsafe {
                *out = value;
            }
            Ok(())
        }
        Err(error) => Err(fault_of(&error, inputs)),
    }
}

macro_rules! f1 {
    ($doc:literal, $name:ident, $f32:ident, $core:path, $arg:ident) => {
        f2!(@emit $doc, $name, $f32, $core, $arg);
    };
}

macro_rules! f2 {
    ($doc:literal, $name:ident, $f32:ident, $core:path, $a:ident, $b:ident) => {
        f3!(@emit $doc, $name, $f32, $core, $a, $b);
    };
    (@emit $doc:literal, $name:ident, $f32:ident, $core:path, $arg:ident) => {
        f3!(@emit $doc, $name, $f32, $core, $arg);
    };
}

macro_rules! f3 {
    ($doc:literal, $name:ident, $f32:ident, $core:path, $a:ident, $b:ident, $c:ident) => {
        f3!(@emit $doc, $name, $f32, $core, $a, $b, $c);
    };
    (@emit $doc:literal, $name:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value.
        /// `detail` is null, or aligned and valid for a write of one struct,
        /// and it does not overlap `out`. Overlap is not checked.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: f64,)+ out: *mut f64, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call(out, &[$(stringify!($arg)),+], || $core($($arg),+)) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value.
        /// `detail` is null, or aligned and valid for a write of one struct,
        /// and it does not overlap `out`. Overlap is not checked.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32($($arg: f32,)+ out: *mut f32, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call(out, &[$(stringify!($arg)),+], || $core($($arg),+)) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! f_ok1 {
    ($doc:literal, $name:ident, $f32:ident, $core:path, $a:ident) => {
        f_ok!(@emit $doc, $name, $f32, $core, $a);
    };
}

macro_rules! f_ok2 {
    ($doc:literal, $name:ident, $f32:ident, $core:path, $a:ident, $b:ident) => {
        f_ok!(@emit $doc, $name, $f32, $core, $a, $b);
    };
}

macro_rules! f_ok3 {
    ($doc:literal, $name:ident, $f32:ident, $core:path, $a:ident, $b:ident, $c:ident) => {
        f_ok!(@emit $doc, $name, $f32, $core, $a, $b, $c);
    };
}

macro_rules! f_ok {
    (@emit $doc:literal, $name:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value.
        /// `detail` is null, or aligned and valid for a write of one struct,
        /// and it does not overlap `out`. Overlap is not checked.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: f64,)+ out: *mut f64, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call(out, &[$(stringify!($arg)),+], || Ok($core($($arg),+))) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value.
        /// `detail` is null, or aligned and valid for a write of one struct,
        /// and it does not overlap `out`. Overlap is not checked.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32($($arg: f32,)+ out: *mut f32, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call(out, &[$(stringify!($arg)),+], || Ok($core($($arg),+))) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

/// Returns the low byte containing the error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_error_kind(code: i32) -> i32 {
    code & 255
}

/// Returns a static nul-terminated name for an error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_error_kind_name(code: i32) -> *const c_char {
    match rm_special_error_kind(code) {
        RM_SPECIAL_OK => c"ok",
        RM_SPECIAL_INVALID_INPUT => c"invalid_input",
        RM_SPECIAL_NO_VALUE => c"no_value",
        RM_SPECIAL_NO_CONVERGENCE => c"no_convergence",
        RM_SPECIAL_NULL_POINTER => c"null_pointer",
        RM_SPECIAL_PANIC => c"panic",
        RM_SPECIAL_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

/// Returns the static nul-terminated library version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_version() -> *const c_char {
    const VERSION: &core::ffi::CStr = match core::ffi::CStr::from_bytes_with_nul(
        concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes(),
    ) {
        Ok(version) => version,
        Err(_) => c"unknown",
    };
    VERSION.as_ptr()
}

#[rustfmt::skip]
f1!("The gamma function `Gamma(x)`.", rm_special_gamma, rm_special_gamma_f32, ricemath_special::gamma, x);
#[rustfmt::skip]
f1!("The natural logarithm of the absolute value of the gamma function, `ln |Gamma(x)|`.", rm_special_ln_gamma, rm_special_ln_gamma_f32, ricemath_special::ln_gamma, x);
#[rustfmt::skip]
f1!("The sign of the gamma function: `1` or `-1`.", rm_special_gamma_sign, rm_special_gamma_sign_f32, ricemath_special::gamma_sign, x);
#[rustfmt::skip]
f1!("The digamma function `psi(x) = d ln Gamma(x) / dx`.", rm_special_digamma, rm_special_digamma_f32, ricemath_special::digamma, x);
#[rustfmt::skip]
f1!("The trigamma function `psi'(x)`, the derivative of `digamma`.", rm_special_trigamma, rm_special_trigamma_f32, ricemath_special::trigamma, x);
#[rustfmt::skip]
f1!("The error function `erf(x)`.", rm_special_erf, rm_special_erf_f32, ricemath_special::erf, x);
#[rustfmt::skip]
f1!("The complementary error function `erfc(x) = 1 - erf(x)`.", rm_special_erfc, rm_special_erfc_f32, ricemath_special::erfc, x);
#[rustfmt::skip]
f1!("The scaled complementary error function `erfcx(x) = exp(x^2) erfc(x)`.", rm_special_erfcx, rm_special_erfcx_f32, ricemath_special::erfcx, x);
#[rustfmt::skip]
f1!("The Dawson function `F(x) = exp(-x^2) * integral from 0 to x of exp(t^2) dt`.", rm_special_dawson, rm_special_dawson_f32, ricemath_special::dawson, x);
#[rustfmt::skip]
f1!("The inverse error function `erf_inv(p)`, the `x` with `erf(x) = p`.", rm_special_erf_inv, rm_special_erf_inv_f32, ricemath_special::erf_inv, p);
#[rustfmt::skip]
f1!("The inverse complementary error function `erfc_inv(q)`, the `x` with `erfc(x) = q`.", rm_special_erfc_inv, rm_special_erfc_inv_f32, ricemath_special::erfc_inv, q);

#[rustfmt::skip]
f2!("The beta function `B(a, b) = Gamma(a) Gamma(b) / Gamma(a + b)`.", rm_special_beta, rm_special_beta_f32, ricemath_special::beta, a, b);
#[rustfmt::skip]
f2!("The natural logarithm of beta, `ln B(a, b)`.", rm_special_ln_beta, rm_special_ln_beta_f32, ricemath_special::ln_beta, a, b);
#[rustfmt::skip]
f2!("The ratio of two gamma values, `Gamma(a) / Gamma(b)`.", rm_special_gamma_ratio, rm_special_gamma_ratio_f32, ricemath_special::gamma_ratio, a, b);
#[rustfmt::skip]
f2!("The rising factorial (Pochhammer symbol) `(x)_n`.", rm_special_pochhammer, rm_special_pochhammer_f32, ricemath_special::pochhammer, x, n);
#[rustfmt::skip]
f2!("The regularized lower incomplete gamma function `P(a, x)`.", rm_special_gamma_p, rm_special_gamma_p_f32, ricemath_special::gamma_p, a, x);
#[rustfmt::skip]
f2!("The regularized upper incomplete gamma function `Q(a, x) = 1 - P(a, x)`.", rm_special_gamma_q, rm_special_gamma_q_f32, ricemath_special::gamma_q, a, x);
#[rustfmt::skip]
f2!("The inverse in `x` of `P(a, x)`: `P(a, gamma_p_inv(a, p)) = p`.", rm_special_gamma_p_inv, rm_special_gamma_p_inv_f32, ricemath_special::gamma_p_inv, a, p);
#[rustfmt::skip]
f2!("The inverse in `x` of `Q(a, x)`: `Q(a, gamma_q_inv(a, q)) = q`.", rm_special_gamma_q_inv, rm_special_gamma_q_inv_f32, ricemath_special::gamma_q_inv, a, q);
#[rustfmt::skip]
f3!("The regularized incomplete beta function `I_x(a, b) = integral_0^x t^(a-1) (1-t)^(b-1) dt / B(a, b)`.", rm_special_beta_inc, rm_special_beta_inc_f32, ricemath_special::beta_inc, a, b, x);
#[rustfmt::skip]
f3!("The quantile `x` in `[0, 1]` satisfying `I_x(a, b) = p`.", rm_special_beta_inc_inv, rm_special_beta_inc_inv_f32, ricemath_special::beta_inc_inv, a, b, p);

#[rustfmt::skip]
f2!("The chi-square cumulative distribution `P(k/2, x/2)` at `x` with `k` degrees of freedom.", rm_special_chi2_cdf, rm_special_chi2_cdf_f32, ricemath_special::distributions::chi2_cdf, x, k);
#[rustfmt::skip]
f2!("The chi-square survival function `Q(k/2, x/2)`.", rm_special_chi2_sf, rm_special_chi2_sf_f32, ricemath_special::distributions::chi2_sf, x, k);
#[rustfmt::skip]
f2!("The chi-square quantile: the `x` with `chi2_cdf(x, k) = p`.", rm_special_chi_square_quantile, rm_special_chi_square_quantile_f32, ricemath_special::distributions::chi_square_quantile, p, k);
#[rustfmt::skip]
f2!("The upper-tail chi-square quantile: the `x` with `chi2_sf(x, k) = q`.", rm_special_chi_square_quantile_upper, rm_special_chi_square_quantile_upper_f32, ricemath_special::distributions::chi_square_quantile_upper, q, k);
#[rustfmt::skip]
f2!("The Poisson cumulative probability `P(N <= k)` for the given `mean`.", rm_special_poisson_cdf, rm_special_poisson_cdf_f32, ricemath_special::distributions::poisson_cdf, k, mean);
#[rustfmt::skip]
f2!("The Poisson survival probability `P(N > k)` for the given `mean`.", rm_special_poisson_sf, rm_special_poisson_sf_f32, ricemath_special::distributions::poisson_sf, k, mean);
#[rustfmt::skip]
f2!("The Student t upper-tail probability `P(T > t)` with `df` degrees of freedom.", rm_special_student_t_sf, rm_special_student_t_sf_f32, ricemath_special::distributions::student_t_sf, t, df);
#[rustfmt::skip]
f2!("The Student t quantile: the `t` with `P(T <= t) = p`.", rm_special_student_t_ppf, rm_special_student_t_ppf_f32, ricemath_special::distributions::student_t_ppf, p, df);
#[rustfmt::skip]
f2!("The two-sided Student t quantile: the `t >= 0` with `P(-t <= T <= t) = confidence`.", rm_special_student_t_two_sided_quantile, rm_special_student_t_two_sided_quantile_f32, ricemath_special::distributions::student_t_two_sided_quantile, confidence, df);
#[rustfmt::skip]
f3!("The gamma distribution cumulative probability at `x` for `shape` and `scale`.", rm_special_gamma_dist_cdf, rm_special_gamma_dist_cdf_f32, ricemath_special::distributions::gamma_dist_cdf, x, shape, scale);
#[rustfmt::skip]
f3!("The gamma distribution survival function at `x` for `shape` and `scale`.", rm_special_gamma_dist_sf, rm_special_gamma_dist_sf_f32, ricemath_special::distributions::gamma_dist_sf, x, shape, scale);
#[rustfmt::skip]
f3!("The gamma distribution quantile: the `x` with cdf `p`.", rm_special_gamma_dist_quantile, rm_special_gamma_dist_quantile_f32, ricemath_special::distributions::gamma_dist_quantile, p, shape, scale);
#[rustfmt::skip]
f3!("The F distribution quantile: the `x` with `f_cdf(x, d1, d2) = p`.", rm_special_f_quantile, rm_special_f_quantile_f32, ricemath_special::distributions::f_quantile, p, d1, d2);
#[rustfmt::skip]
f3!("The upper-tail F distribution quantile: the `x` with `f_sf(x, d1, d2) = q`.", rm_special_f_quantile_upper, rm_special_f_quantile_upper_f32, ricemath_special::distributions::f_quantile_upper, q, d1, d2);
#[rustfmt::skip]
f3!("The binomial survival probability `P(X > k)` for `n` trials and success probability `p`.", rm_special_binomial_sf, rm_special_binomial_sf_f32, ricemath_special::distributions::binomial_sf, k, n, p);
#[rustfmt::skip]
f3!("The negative binomial cumulative probability `P(X <= k)`: failures before `r` successes, success probability `p`.", rm_special_neg_binomial_cdf, rm_special_neg_binomial_cdf_f32, ricemath_special::distributions::neg_binomial_cdf, k, r, p);

f_ok1!(
    "The softplus `ln(1 + e^x)` without overflow.",
    rm_special_log1pexp,
    rm_special_log1pexp_f32,
    ricemath_special::stable::log1pexp,
    x
);
f1!(
    "The value `ln(1 - e^x)` for `x <= 0`.",
    rm_special_log1mexp,
    rm_special_log1mexp_f32,
    ricemath_special::stable::log1mexp,
    x
);
f_ok2!(
    "The value `ln(e^a + e^b)` without overflow.",
    rm_special_logaddexp,
    rm_special_logaddexp_f32,
    ricemath_special::stable::logaddexp,
    a,
    b
);
f2!(
    "The value `ln(e^a - e^b)` for `a >= b`.",
    rm_special_logsubexp,
    rm_special_logsubexp_f32,
    ricemath_special::stable::logsubexp,
    a,
    b
);
f1!(
    "The logit `ln(p / (1 - p))` for `p` in `[0, 1]`.",
    rm_special_logit,
    rm_special_logit_f32,
    ricemath_special::stable::logit,
    p
);
f_ok1!(
    "The logistic function `1 / (1 + e^-x)`.",
    rm_special_expit,
    rm_special_expit_f32,
    ricemath_special::stable::expit,
    x
);
f_ok1!(
    "The value `ln(expit(x))` without underflow.",
    rm_special_log_expit,
    rm_special_log_expit_f32,
    ricemath_special::stable::log_expit,
    x
);
f_ok2!(
    "The value `x ln y`, zero when `x` is zero.",
    rm_special_xlogy,
    rm_special_xlogy_f32,
    ricemath_special::stable::xlogy,
    x,
    y
);
f_ok2!(
    "The value `x ln(1 + y)`, zero when `x` is zero.",
    rm_special_xlog1py,
    rm_special_xlog1py_f32,
    ricemath_special::stable::xlog1py,
    x,
    y
);
f_ok1!(
    "The entropy term `-x ln x`.",
    rm_special_entr,
    rm_special_entr_f32,
    ricemath_special::stable::entr,
    x
);
f_ok2!(
    "The relative entropy term `x ln(x / y)`.",
    rm_special_rel_entr,
    rm_special_rel_entr_f32,
    ricemath_special::stable::rel_entr,
    x,
    y
);
f_ok1!(
    "The value `sin(x) / x`.",
    rm_special_sinc,
    rm_special_sinc_f32,
    ricemath_special::stable::sinc,
    x
);
f_ok1!(
    "The normalized value `sin(pi x) / (pi x)`.",
    rm_special_sinc_pi,
    rm_special_sinc_pi_f32,
    ricemath_special::stable::sinc_pi,
    x
);
f_ok1!(
    "The value `cos(x) - 1` without cancellation.",
    rm_special_cosm1,
    rm_special_cosm1_f32,
    ricemath_special::stable::cosm1,
    x
);
f_ok1!(
    "The value `(e^x - 1) / x`.",
    rm_special_exprel,
    rm_special_exprel_f32,
    ricemath_special::stable::exprel,
    x
);
f2!(
    "The value `x^y - 1` without cancellation.",
    rm_special_powm1,
    rm_special_powm1_f32,
    ricemath_special::stable::powm1,
    x,
    y
);
f1!(
    "The value `sqrt(1 + x) - 1` for `x >= -1`.",
    rm_special_sqrt1pm1,
    rm_special_sqrt1pm1_f32,
    ricemath_special::stable::sqrt1pm1,
    x
);
f1!(
    "The value `ln(1 + x) - x` for `x > -1`.",
    rm_special_log1pmx,
    rm_special_log1pmx_f32,
    ricemath_special::stable::log1pmx,
    x
);
f_ok3!(
    "The value `sqrt(x^2 + y^2 + z^2)` without overflow.",
    rm_special_hypot3,
    rm_special_hypot3_f32,
    ricemath_special::stable::hypot3,
    x,
    y,
    z
);

macro_rules! slice_export {
    ($t:ty, $lse:ident, $lsew:ident) => {
        /// The value `ln(sum(e^x[i]))` of `len` values at `x`.
        ///
        /// # Safety
        /// `x` must be null only when `len` is zero, else valid for `len` reads. `out` and `detail` follow the other exports.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $lse(
            x: *const $t,
            len: u64,
            out: *mut $t,
            detail: *mut RmSpecialErrorDetail,
        ) -> i32 {
            let result = match slice_of(x, len) {
                // SAFETY: the caller guarantees the output pointer contract.
                Ok(xs) => unsafe {
                    call(out, &["x", "len"], || {
                        Ok(ricemath_special::stable::logsumexp(xs))
                    })
                },
                Err(fault) => Err(fault),
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
        /// The value `ln|sum(w[i] e^x[i])|` in `out`, and the sign of the sum in `sign`.
        ///
        /// # Safety
        /// `x` and `w` must be valid for `len` reads (null only when `len` is zero).
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $lsew(
            x: *const $t,
            w: *const $t,
            len: u64,
            out: *mut $t,
            sign: *mut $t,
            detail: *mut RmSpecialErrorDetail,
        ) -> i32 {
            let result = match (slice_of(x, len), slice_of(w, len)) {
                (Ok(xs), Ok(ws)) => {
                    let mut pair = None;
                    // SAFETY: the caller guarantees the output pointer contract.
                    let r = unsafe {
                        call(out, &["x", "w", "len"], || {
                            let v = ricemath_special::stable::logsumexp_weighted(xs, ws)?;
                            pair = Some(v.1);
                            Ok(v.0)
                        })
                    };
                    if r.is_ok() && !sign.is_null() {
                        if let Some(sg) = pair {
                            // SAFETY: sign is nonnull and the caller guarantees it is writable.
                            unsafe {
                                *sign = sg;
                            }
                        }
                    }
                    r
                }
                (Err(fault), _) | (_, Err(fault)) => Err(fault),
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

// SAFETY contract: p is null only when len is zero, else valid for len reads.
fn slice_of<'a, T>(p: *const T, len: u64) -> Result<&'a [T], Fault> {
    if len == 0 {
        return Ok(&[]);
    }
    match usize::try_from(len) {
        Ok(n) if !p.is_null() => {
            // SAFETY: the caller guarantees p is valid for len reads.
            Ok(unsafe { core::slice::from_raw_parts(p, n) })
        }
        _ => Err(Fault {
            code: RM_SPECIAL_NULL_POINTER + 256,
            field: "x",
            reason: "the pointer is null",
        }),
    }
}

slice_export!(f64, rm_special_logsumexp, rm_special_logsumexp_weighted);
slice_export!(
    f32,
    rm_special_logsumexp_f32,
    rm_special_logsumexp_weighted_f32
);

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! remaining_tests {
        ($module:ident, $ty:ty;
         two: $(($two:ident, $core2:ident, $a:literal, $b:literal, $xs:expr, $ys:expr)),+;
         three: $(($three:ident, $core3:ident, $c:literal)),+;
         errors: $gp:ident, $bi:ident, $bii:ident, $gpi:ident;
         all: $(($export:ident, ($($arg:expr),+))),+) => {
            mod $module {
                use super::*;

                #[test]
                fn grids_match_core_bits_and_errors() {
                    $(for x in $xs {
                        for y in $ys {
                            let mut out: $ty = 42.0;
                            // SAFETY: out is aligned and writable; null detail is allowed.
                            let status = unsafe { $two(x, y, &raw mut out, core::ptr::null_mut()) };
                            remaining_tests!(@check $ty, status, out, ricemath_special::$core2::<$ty>(x, y), &[$a, $b]);
                        }
                    })+
                    $(for z in [0.1, 0.5, 0.9] {
                        let mut out: $ty = 42.0;
                        // SAFETY: out is aligned and writable; null detail is allowed.
                        let status = unsafe { $three(2.5, 3.5, z, &raw mut out, core::ptr::null_mut()) };
                        remaining_tests!(@check $ty, status, out, ricemath_special::$core3::<$ty>(2.5, 3.5, z), &["a", "b", $c]);
                    })+
                }

                #[test]
                fn argument_codes_null_outputs_and_details() {
                    let mut out: $ty = 42.0;
                    let mut detail = dirty_detail();
                    // SAFETY: out and detail are aligned, writable and disjoint; nulls are allowed.
                    unsafe {
                        assert_eq!($gp(<$ty>::NAN, 1.5, &raw mut out, core::ptr::null_mut()), 257);
                        assert_eq!($gp(2.5, <$ty>::NAN, &raw mut out, &raw mut detail), 513);
                        check_detail(&detail, 513, "x", "must be finite and at least 0");
                        assert_eq!($gp(2.5, <$ty>::NAN, &raw mut out, core::ptr::null_mut()), 513);
                        assert_eq!($bi(2.5, 3.5, <$ty>::NAN, &raw mut out, core::ptr::null_mut()), 769);
                        detail = dirty_detail();
                        assert_eq!($bii(2.5, 3.5, <$ty>::NAN, &raw mut out, &raw mut detail), 769);
                        check_detail(&detail, 769, "p", "must be finite and inside the domain of the function");
                        assert_eq!($bii(2.5, 3.5, <$ty>::NAN, &raw mut out, core::ptr::null_mut()), 769);
                        assert_eq!($gpi(1e-10, 1.0, &raw mut out, core::ptr::null_mut()), 2);
                        assert_eq!($gp(2.5, 1.5, core::ptr::null_mut(), core::ptr::null_mut()), 772);
                        assert_eq!($bi(2.5, 3.5, 0.5, core::ptr::null_mut(), core::ptr::null_mut()), 1028);
                        // Null output takes precedence over invalid inputs.
                        assert_eq!($gp(<$ty>::NAN, <$ty>::NAN, core::ptr::null_mut(), core::ptr::null_mut()), 772);
                        assert_eq!($bi(2.5, 3.5, <$ty>::NAN, core::ptr::null_mut(), core::ptr::null_mut()), 1028);
                    }
                    assert_eq!(out.to_bits(), <$ty>::to_bits(42.0));
                }

                #[test]
                fn all_21_root_exports_are_callable() {
                    $(let mut out: $ty = 42.0;
                    // SAFETY: out is aligned and writable; null detail is allowed.
                    assert_eq!(unsafe { $export($($arg,)+ &raw mut out, core::ptr::null_mut()) }, 0);)+
                }
            }
        };
        (@check $ty:ty, $status:ident, $out:ident, $result:expr, $names:expr) => {
            match $result {
                Ok(value) => {
                    assert_eq!($status, 0);
                    assert_eq!($out.to_bits(), value.to_bits());
                }
                Err(error) => {
                    assert_eq!($status, error_code(&error, $names));
                    assert_eq!($out.to_bits(), <$ty>::to_bits(42.0));
                }
            }
        };
    }

    #[rustfmt::skip]
    remaining_tests!(f64_remaining, f64;
        two:
        (rm_special_beta, beta, "a", "b", [0.5, 2.5, 7.25], [0.5, 2.5, 7.25]),
        (rm_special_ln_beta, ln_beta, "a", "b", [0.5, 2.5, 7.25], [0.5, 2.5, 7.25]),
        (rm_special_gamma_ratio, gamma_ratio, "a", "b", [0.5, 2.5, 7.25], [0.5, 2.5, 7.25]),
        (rm_special_pochhammer, pochhammer, "x", "n", [0.5, 2.5, -1.5], [0.5, 3.0]),
        (rm_special_gamma_p, gamma_p, "a", "x", [0.5, 2.5, 7.25], [0.25, 2.0, 9.0]),
        (rm_special_gamma_q, gamma_q, "a", "x", [0.5, 2.5, 7.25], [0.25, 2.0, 9.0]),
        (rm_special_gamma_p_inv, gamma_p_inv, "a", "p", [0.5, 2.5, 7.25], [0.1, 0.5, 0.9]),
        (rm_special_gamma_q_inv, gamma_q_inv, "a", "q", [0.5, 2.5, 7.25], [0.1, 0.5, 0.9]);
        three: (rm_special_beta_inc, beta_inc, "x"), (rm_special_beta_inc_inv, beta_inc_inv, "p");
        errors: rm_special_gamma_p, rm_special_beta_inc, rm_special_beta_inc_inv, rm_special_gamma_p_inv;
        all:
        (rm_special_gamma, (0.5)),
        (rm_special_ln_gamma, (0.5)),
        (rm_special_gamma_sign, (0.5)),
        (rm_special_digamma, (0.5)),
        (rm_special_trigamma, (0.5)),
        (rm_special_erf, (0.5)),
        (rm_special_erfc, (0.5)),
        (rm_special_erfcx, (0.5)),
        (rm_special_dawson, (0.5)),
        (rm_special_erf_inv, (0.5)),
        (rm_special_erfc_inv, (0.5)),
        (rm_special_beta, (2.5, 0.5)),
        (rm_special_ln_beta, (2.5, 0.5)),
        (rm_special_gamma_ratio, (2.5, 0.5)),
        (rm_special_pochhammer, (2.5, 0.5)),
        (rm_special_gamma_p, (2.5, 0.5)),
        (rm_special_gamma_q, (2.5, 0.5)),
        (rm_special_gamma_p_inv, (2.5, 0.5)),
        (rm_special_gamma_q_inv, (2.5, 0.5)),
        (rm_special_beta_inc, (2.5, 3.5, 0.5)),
        (rm_special_beta_inc_inv, (2.5, 3.5, 0.5))
    );

    #[rustfmt::skip]
    remaining_tests!(f32_remaining, f32;
        two:
        (rm_special_beta_f32, beta, "a", "b", [0.5, 2.5, 7.25], [0.5, 2.5, 7.25]),
        (rm_special_ln_beta_f32, ln_beta, "a", "b", [0.5, 2.5, 7.25], [0.5, 2.5, 7.25]),
        (rm_special_gamma_ratio_f32, gamma_ratio, "a", "b", [0.5, 2.5, 7.25], [0.5, 2.5, 7.25]),
        (rm_special_pochhammer_f32, pochhammer, "x", "n", [0.5, 2.5, -1.5], [0.5, 3.0]),
        (rm_special_gamma_p_f32, gamma_p, "a", "x", [0.5, 2.5, 7.25], [0.25, 2.0, 9.0]),
        (rm_special_gamma_q_f32, gamma_q, "a", "x", [0.5, 2.5, 7.25], [0.25, 2.0, 9.0]),
        (rm_special_gamma_p_inv_f32, gamma_p_inv, "a", "p", [0.5, 2.5, 7.25], [0.1, 0.5, 0.9]),
        (rm_special_gamma_q_inv_f32, gamma_q_inv, "a", "q", [0.5, 2.5, 7.25], [0.1, 0.5, 0.9]);
        three: (rm_special_beta_inc_f32, beta_inc, "x"), (rm_special_beta_inc_inv_f32, beta_inc_inv, "p");
        errors: rm_special_gamma_p_f32, rm_special_beta_inc_f32, rm_special_beta_inc_inv_f32, rm_special_gamma_p_inv_f32;
        all:
        (rm_special_gamma_f32, (0.5)),
        (rm_special_ln_gamma_f32, (0.5)),
        (rm_special_gamma_sign_f32, (0.5)),
        (rm_special_digamma_f32, (0.5)),
        (rm_special_trigamma_f32, (0.5)),
        (rm_special_erf_f32, (0.5)),
        (rm_special_erfc_f32, (0.5)),
        (rm_special_erfcx_f32, (0.5)),
        (rm_special_dawson_f32, (0.5)),
        (rm_special_erf_inv_f32, (0.5)),
        (rm_special_erfc_inv_f32, (0.5)),
        (rm_special_beta_f32, (2.5, 0.5)),
        (rm_special_ln_beta_f32, (2.5, 0.5)),
        (rm_special_gamma_ratio_f32, (2.5, 0.5)),
        (rm_special_pochhammer_f32, (2.5, 0.5)),
        (rm_special_gamma_p_f32, (2.5, 0.5)),
        (rm_special_gamma_q_f32, (2.5, 0.5)),
        (rm_special_gamma_p_inv_f32, (2.5, 0.5)),
        (rm_special_gamma_q_inv_f32, (2.5, 0.5)),
        (rm_special_beta_inc_f32, (2.5, 3.5, 0.5)),
        (rm_special_beta_inc_inv_f32, (2.5, 3.5, 0.5))
    );

    macro_rules! compare {
        ($ty:ty, $export:ident, $core:ident, $arg:literal, $points:expr) => {{
            for x in $points {
                let mut out: $ty = 42.0;
                // SAFETY: out is aligned and writable for one value.
                let status = unsafe { $export(x, &raw mut out, core::ptr::null_mut()) };
                match ricemath_special::$core(x) {
                    Ok(value) => {
                        assert_eq!(status, 0);
                        assert_eq!(out.to_bits(), value.to_bits());
                    }
                    Err(error) => {
                        assert_eq!(status, error_code(&error, &[$arg, "out"]));
                        assert_eq!(out.to_bits(), <$ty>::to_bits(42.0));
                    }
                }
            }
            // SAFETY: null is explicitly accepted by the interface.
            let status = unsafe { $export(0.5, core::ptr::null_mut(), core::ptr::null_mut()) };
            assert_eq!(status, 516);
        }};
    }

    macro_rules! precision_tests {
        ($test:ident, $ty:ty, $gamma:ident, $ln_gamma:ident, $gamma_sign:ident,
         $digamma:ident, $trigamma:ident, $erf:ident, $erfc:ident, $erfcx:ident,
         $dawson:ident, $erf_inv:ident, $erfc_inv:ident) => {
            #[test]
            fn $test() {
                let points: [$ty; 4] = [-2.5, 0.25, 1.5, 3.25];
                compare!($ty, $gamma, gamma, "x", points);
                compare!($ty, $ln_gamma, ln_gamma, "x", points);
                compare!($ty, $gamma_sign, gamma_sign, "x", points);
                compare!($ty, $digamma, digamma, "x", points);
                compare!($ty, $trigamma, trigamma, "x", points);
                compare!($ty, $erf, erf, "x", points);
                compare!($ty, $erfc, erfc, "x", points);
                compare!($ty, $erfcx, erfcx, "x", points);
                compare!($ty, $dawson, dawson, "x", points);
                compare!($ty, $erf_inv, erf_inv, "p", [-1.0, 0.125, 0.5, 0.875]);
                compare!($ty, $erfc_inv, erfc_inv, "q", [0.25, 1.0, 1.75]);
            }
        };
    }

    type Export<T> = unsafe extern "C" fn(T, *mut T, *mut RmSpecialErrorDetail) -> i32;

    fn check_one<T: ricemath_special::Float>(export: Export<T>, core: fn(T) -> Result<T, Error>) {
        for x in [-40.0, -2.5, 0.0, 0.25, 1.5, 800.0] {
            let x = T::from_f64(x);
            let mut out = T::from_f64(42.0);
            // SAFETY: out is aligned and writable for one value.
            let status = unsafe { export(x, &raw mut out, core::ptr::null_mut()) };
            match core(x) {
                Ok(value) => {
                    assert_eq!(status, 0);
                    assert_eq!(out.to_f64().to_bits(), value.to_f64().to_bits());
                }
                Err(error) => {
                    assert_eq!(status, error_code(&error, &["x", "out"]));
                    assert_eq!(out.to_f64().to_bits(), 42.0_f64.to_bits());
                }
            }
        }
        // SAFETY: null is explicitly accepted by the interface.
        let status = unsafe {
            export(
                T::from_f64(0.5),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 516);
    }

    #[test]
    fn struve_exports_agree_with_core() {
        use ricemath_special::struve;
        check_one::<f64>(rm_special_struve_h0, struve::struve_h0);
        check_one::<f64>(rm_special_struve_h1, struve::struve_h1);
        check_one::<f64>(rm_special_struve_l0, struve::struve_l0);
        check_one::<f64>(rm_special_struve_l1, struve::struve_l1);
        check_one::<f32>(rm_special_struve_h0_f32, struve::struve_h0);
        check_one::<f32>(rm_special_struve_h1_f32, struve::struve_h1);
        check_one::<f32>(rm_special_struve_l0_f32, struve::struve_l0);
        check_one::<f32>(rm_special_struve_l1_f32, struve::struve_l1);
    }

    #[test]
    fn bessel_and_airy_exports_agree_with_core() {
        use ricemath_special::{airy, bessel};
        check_one::<f64>(rm_special_bessel_j0, bessel::bessel_j0);
        check_one::<f64>(rm_special_bessel_k1e, bessel::bessel_k1e);
        check_one::<f32>(rm_special_bessel_y1_f32, bessel::bessel_y1);
        check_one::<f64>(rm_special_airy_ai, airy::airy_ai);
        check_one::<f64>(rm_special_airy_bie, airy::airy_bie);
        check_one::<f32>(rm_special_airy_aip_f32, airy::airy_aip);
        let mut out = 0.0_f64;
        // SAFETY: out is writable for one value; detail may be null.
        let status = unsafe { rm_special_bessel_jn(3, 2.5, &raw mut out, core::ptr::null_mut()) };
        assert_eq!(status, 0);
        assert_eq!(
            out.to_bits(),
            bessel::bessel_jn(3, 2.5_f64).unwrap().to_bits()
        );
        // SAFETY: as above; an invalid x is reported.
        let status =
            unsafe { rm_special_bessel_jn(3, f64::NAN, &raw mut out, core::ptr::null_mut()) };
        assert_eq!(status, 1 + 256 * 2);
        let mut fill = [0.0_f64; 5];
        // SAFETY: fill holds five values.
        let status =
            unsafe { rm_special_bessel_j_fill(1.5, fill.as_mut_ptr(), 5, core::ptr::null_mut()) };
        assert_eq!(status, 0);
        let mut want = [0.0_f64; 5];
        bessel::bessel_j_fill(1.5, &mut want).unwrap();
        assert_eq!(fill.map(f64::to_bits), want.map(f64::to_bits));
        // SAFETY: a null buffer is accepted and reported.
        let status = unsafe {
            rm_special_bessel_j_fill(1.5, core::ptr::null_mut(), 5, core::ptr::null_mut())
        };
        assert_eq!(status, 4 + 256 * 2);
        let mut quad = [0.0_f64; 4];
        // SAFETY: quad holds four values.
        let status = unsafe { rm_special_airy(0.5, quad.as_mut_ptr(), core::ptr::null_mut()) };
        assert_eq!(status, 0);
        let (a, b, c, d) = airy::airy(0.5_f64).unwrap();
        assert_eq!(quad.map(f64::to_bits), [a, b, c, d].map(f64::to_bits));
        let mut zeros = [0.0_f64; 3];
        // SAFETY: zeros holds three values.
        let status =
            unsafe { rm_special_airy_ai_zeros(zeros.as_mut_ptr(), 3, core::ptr::null_mut()) };
        assert_eq!(status, 0);
        let mut want = [0.0_f64; 3];
        airy::airy_ai_zeros(&mut want).unwrap();
        assert_eq!(zeros.map(f64::to_bits), want.map(f64::to_bits));
        // SAFETY: quad holds four values; scaled Airy rejects a negative x.
        let status =
            unsafe { rm_special_airy_scaled(-1.0, quad.as_mut_ptr(), core::ptr::null_mut()) };
        assert_eq!(status, 1 + 256);
    }

    precision_tests!(
        f64_exports,
        f64,
        rm_special_gamma,
        rm_special_ln_gamma,
        rm_special_gamma_sign,
        rm_special_digamma,
        rm_special_trigamma,
        rm_special_erf,
        rm_special_erfc,
        rm_special_erfcx,
        rm_special_dawson,
        rm_special_erf_inv,
        rm_special_erfc_inv
    );
    precision_tests!(
        f32_exports,
        f32,
        rm_special_gamma_f32,
        rm_special_ln_gamma_f32,
        rm_special_gamma_sign_f32,
        rm_special_digamma_f32,
        rm_special_trigamma_f32,
        rm_special_erf_f32,
        rm_special_erfc_f32,
        rm_special_erfcx_f32,
        rm_special_dawson_f32,
        rm_special_erf_inv_f32,
        rm_special_erfc_inv_f32
    );

    #[test]
    fn error_mapping() {
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &["x"]), 3);
        let error = Error::InvalidInput {
            name: "zz",
            reason: "r",
        };
        assert_eq!(error_code(&error, &["x"]), 1);
        assert_eq!(error_code(&error, &["x", "zz", "out"]), 513);
        assert_eq!(rm_special_error_kind(513), 1);
        assert_eq!(rm_special_error_kind(516), 4);
    }

    #[test]
    fn static_texts_and_version() {
        for (code, expected) in (0..=6)
            .zip([
                c"ok",
                c"invalid_input",
                c"no_value",
                c"no_convergence",
                c"null_pointer",
                c"panic",
                c"unknown_error",
            ])
            .chain([(99, c"unknown"), (355, c"unknown")])
        {
            // SAFETY: the function returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(rm_special_error_kind_name(code)) };
            assert_eq!(actual, expected);
        }
        // SAFETY: the version is a static nul-terminated string.
        let version = unsafe { CStr::from_ptr(rm_special_version()) };
        assert_eq!(version.to_bytes(), ricemath_special::VERSION.as_bytes());
    }
    fn check_text<const N: usize>(text: &[c_char; N], expected: &str) {
        let bytes = text.map(|c| u8::from_ne_bytes(c.to_ne_bytes()));
        let end = bytes.iter().position(|&b| b == 0).unwrap();
        assert_eq!(
            core::str::from_utf8(bytes.get(..end).unwrap()),
            Ok(expected)
        );
        assert!(bytes.iter().skip(end).all(|&b| b == 0));
    }

    fn check_detail(d: &RmSpecialErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!(d.expected_value.to_bits(), 0);
        assert_eq!(d.found_value.to_bits(), 0);
        check_text(&d.field, field);
        check_text(&d.reason, reason);
    }

    fn dirty_detail() -> RmSpecialErrorDetail {
        RmSpecialErrorDetail {
            code: 99,
            set: u32::MAX,
            expected: 99,
            found: 99,
            index: 99,
            expected_value: 99.0,
            found_value: 99.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }

    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmSpecialErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmSpecialErrorDetail, code),
                offset_of!(RmSpecialErrorDetail, set),
                offset_of!(RmSpecialErrorDetail, expected),
                offset_of!(RmSpecialErrorDetail, found),
                offset_of!(RmSpecialErrorDetail, index),
                offset_of!(RmSpecialErrorDetail, expected_value),
                offset_of!(RmSpecialErrorDetail, found_value),
                offset_of!(RmSpecialErrorDetail, field),
                offset_of!(RmSpecialErrorDetail, reason),
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        assert_eq!(
            [
                RM_SPECIAL_DETAIL_EXPECTED,
                RM_SPECIAL_DETAIL_FOUND,
                RM_SPECIAL_DETAIL_INDEX,
                RM_SPECIAL_DETAIL_EXPECTED_VALUE,
                RM_SPECIAL_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }

    macro_rules! detail_calls {
        ($test:ident, $ty:ty, $gamma:ident, $inverse:ident) => {
            #[test]
            fn $test() {
                let gamma: unsafe extern "C" fn($ty, *mut $ty, *mut RmSpecialErrorDetail) -> i32 =
                    $gamma;
                for (f, x, null_out, code, field, reason) in [
                    (gamma, <$ty>::NAN, false, 257, "x", "must be finite"),
                    (
                        $inverse,
                        <$ty>::NAN,
                        false,
                        257,
                        "p",
                        "must be finite and inside the domain of the function",
                    ),
                    (
                        $gamma,
                        -3.0,
                        false,
                        2,
                        "",
                        "the argument is a pole of the function",
                    ),
                    ($gamma, 5.0, true, 516, "out", "the pointer is null"),
                ] {
                    let mut out: $ty = 42.0;
                    let mut detail = dirty_detail();
                    let ptr = if null_out {
                        core::ptr::null_mut()
                    } else {
                        &raw mut out
                    };
                    // SAFETY: pointers are null or writable, aligned and disjoint.
                    assert_eq!(unsafe { f(x, ptr, &raw mut detail) }, code);
                    assert_eq!(out.to_bits(), <$ty>::to_bits(42.0));
                    check_detail(&detail, code, field, reason);
                    // SAFETY: the same output contract holds and null detail is accepted.
                    assert_eq!(unsafe { f(x, ptr, core::ptr::null_mut()) }, code);
                    assert_eq!(out.to_bits(), <$ty>::to_bits(42.0));
                    // SAFETY: out and detail are writable, aligned and disjoint.
                    assert_eq!(unsafe { $gamma(5.0, &raw mut out, &raw mut detail) }, 0);
                    check_detail(&detail, 0, "", "");
                    assert_eq!(
                        out.to_bits(),
                        ricemath_special::gamma::<$ty>(5.0).unwrap().to_bits()
                    );
                }
                let mut out: $ty = 42.0;
                let mut detail = core::mem::MaybeUninit::<RmSpecialErrorDetail>::uninit();
                // SAFETY: out and uninitialized detail are writable, aligned and disjoint.
                assert_eq!(unsafe { $gamma(5.0, &raw mut out, detail.as_mut_ptr()) }, 0);
                // SAFETY: the successful call initialized the entire detail struct.
                let detail = unsafe { detail.assume_init() };
                check_detail(&detail, 0, "", "");
            }
        };
    }
    detail_calls!(f64_details, f64, rm_special_gamma, rm_special_erf_inv);
    detail_calls!(
        f32_details,
        f32,
        rm_special_gamma_f32,
        rm_special_erf_inv_f32
    );

    #[test]
    fn fault_mapping_and_text_boundaries() {
        let invalid = Error::InvalidInput {
            name: "a",
            reason: "must be finite and greater than 0",
        };
        for (error, inputs, code, field, reason) in [
            (
                invalid,
                &["a", "x"][..],
                257,
                "a",
                "must be finite and greater than 0",
            ),
            (
                invalid,
                &["x"][..],
                1,
                "a",
                "must be finite and greater than 0",
            ),
            (Error::NoValue { reason: "r1" }, &[][..], 2, "", "r1"),
            (Error::NoConvergence { reason: "r2" }, &[][..], 3, "", "r2"),
        ] {
            check_detail(&fault_of(&error, inputs).detail(), code, field, reason);
        }
        let a31 = "1234567890123456789012345678901";
        for (text, expected) in [
            (a31, a31),
            ("12345678901234567890123456789012", a31),
            ("1234567890123456789012345678901234567890", a31),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            let d = Fault {
                code: 1,
                field: text,
                reason: text,
            }
            .detail();
            check_detail(&d, 1, expected, text);
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_fills_detail_after_catch() {
        let mut out = 42.0_f64;
        let mut detail = dirty_detail();
        // SAFETY: out is aligned and writable.
        let result = unsafe { call(&raw mut out, &["x"], || panic!("test panic")) };
        // SAFETY: detail is aligned and writable.
        assert_eq!(unsafe { finish(result, &raw mut detail) }, 5);
        check_detail(&detail, 5, "", "the library had an internal error");
        assert_eq!(out, 42.0);
    }

    #[cfg(feature = "std")]
    #[test]
    fn concurrent_details_are_independent() {
        let handles = [0, 1, 2, 3].map(|case| {
            std::thread::spawn(move || {
                let mut out = 42.0;
                let mut detail = dirty_detail();
                let gamma: unsafe extern "C" fn(f64, *mut f64, *mut RmSpecialErrorDetail) -> i32 =
                    rm_special_gamma;
                let inverse: unsafe extern "C" fn(f64, *mut f64, *mut RmSpecialErrorDetail) -> i32 =
                    rm_special_erf_inv;
                let (f, x) = match case {
                    0 => (gamma, f64::NAN),
                    1 => (inverse, f64::NAN),
                    2 => (gamma, -3.0),
                    _ => (gamma, 5.0),
                };
                let ptr = if case == 3 {
                    core::ptr::null_mut()
                } else {
                    &raw mut out
                };
                // SAFETY: each thread owns its disjoint, aligned, writable outputs.
                let code = unsafe { f(x, ptr, &raw mut detail) };
                (code, detail)
            })
        });
        for (handle, (code, field, reason)) in handles.into_iter().zip([
            (257, "x", "must be finite"),
            (
                257,
                "p",
                "must be finite and inside the domain of the function",
            ),
            (2, "", "the argument is a pole of the function"),
            (516, "out", "the pointer is null"),
        ]) {
            let (actual, detail) = handle.join().unwrap();
            assert_eq!(actual, code);
            check_detail(&detail, code, field, reason);
        }
    }
}

#[rustfmt::skip]
f1!("The `erfi` function; see the core module for its domain.", rm_special_erfi, rm_special_erfi_f32, ricemath_special::erfcx::erfi, x);
#[rustfmt::skip]
f1!("The `ln_erfc` function; see the core module for its domain.", rm_special_ln_erfc, rm_special_ln_erfc_f32, ricemath_special::erfcx::ln_erfc, x);
#[rustfmt::skip]
f1!("The `normal_cdf` function; see the core module for its domain.", rm_special_normal_cdf, rm_special_normal_cdf_f32, ricemath_special::erfcx::normal_cdf, x);
#[rustfmt::skip]
f1!("The `ln_normal_cdf` function; see the core module for its domain.", rm_special_ln_normal_cdf, rm_special_ln_normal_cdf_f32, ricemath_special::erfcx::ln_normal_cdf, x);
#[rustfmt::skip]
f1!("The `normal_quantile` function; see the core module for its domain.", rm_special_normal_quantile, rm_special_normal_quantile_f32, ricemath_special::erf_inv::normal_quantile, p);
#[rustfmt::skip]
f1!("The `normal_quantile_upper` function; see the core module for its domain.", rm_special_normal_quantile_upper, rm_special_normal_quantile_upper_f32, ricemath_special::erf_inv::normal_quantile_upper, q);
#[rustfmt::skip]
f1!("The `ln_normal_quantile` function; see the core module for its domain.", rm_special_ln_normal_quantile, rm_special_ln_normal_quantile_f32, ricemath_special::erf_inv::ln_normal_quantile, ln_p);
#[rustfmt::skip]
f2!("The `binomial` function; see the core module for its domain.", rm_special_binomial, rm_special_binomial_f32, ricemath_special::gamma_ratio::binomial, n, k);
#[rustfmt::skip]
f2!("The `ln_binomial` function; see the core module for its domain.", rm_special_ln_binomial, rm_special_ln_binomial_f32, ricemath_special::gamma_ratio::ln_binomial, n, k);
#[rustfmt::skip]
f2!("The `ln_pochhammer` function; see the core module for its domain.", rm_special_ln_pochhammer, rm_special_ln_pochhammer_f32, ricemath_special::gamma_ratio::ln_pochhammer, x, n);

macro_rules! f_order {
    ($doc:literal, $name:ident, $f32:ident, $core:path, n, x) => {
        f_order!(@emit $doc, $name, $core, f64);
        f_order!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for one value.
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(n: u32, x: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call(out, &["n", "x"], || $core(n, x)) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
f3!("The `beta_inc_c` function; see the core module for its domain.", rm_special_beta_inc_c, rm_special_beta_inc_c_f32, ricemath_special::incomplete_beta::beta_inc_c, a, b, x);

#[rustfmt::skip]
f2!("The `student_t_cdf` function; see the core module for its domain.", rm_special_student_t_cdf, rm_special_student_t_cdf_f32, ricemath_special::incomplete_beta::student_t_cdf, df, t);

#[rustfmt::skip]
f3!("The `f_cdf` function; see the core module for its domain.", rm_special_f_cdf, rm_special_f_cdf_f32, ricemath_special::incomplete_beta::f_cdf, d1, d2, x);

#[rustfmt::skip]
f3!("The `f_sf` function; see the core module for its domain.", rm_special_f_sf, rm_special_f_sf_f32, ricemath_special::incomplete_beta::f_sf, d1, d2, x);

#[rustfmt::skip]
f3!("The `binomial_cdf` function; see the core module for its domain.", rm_special_binomial_cdf, rm_special_binomial_cdf_f32, ricemath_special::incomplete_beta::binomial_cdf, k, n, p);

#[rustfmt::skip]
f_order!("The `expint_en` function; see the core module for its domain.", rm_special_expint_en, rm_special_expint_en_f32, ricemath_special::incomplete_gamma::expint_en, n, x);

#[rustfmt::skip]
f1!("The `expint_e1` function; see the core module for its domain.", rm_special_expint_e1, rm_special_expint_e1_f32, ricemath_special::incomplete_gamma::expint_e1, x);

#[rustfmt::skip]
f_order!("The `polygamma` function; see the core module for its domain.", rm_special_polygamma, rm_special_polygamma_f32, ricemath_special::polygamma::polygamma, n, x);

#[rustfmt::skip]
f2!("The `hurwitz_zeta` function; see the core module for its domain.", rm_special_hurwitz_zeta, rm_special_hurwitz_zeta_f32, ricemath_special::polygamma::hurwitz_zeta, s, q);

#[rustfmt::skip]
f1!("The `zeta` function; see the core module for its domain.", rm_special_zeta, rm_special_zeta_f32, ricemath_special::polygamma::zeta, s);

#[rustfmt::skip]
f1!("The `zetac` function; see the core module for its domain.", rm_special_zetac, rm_special_zetac_f32, ricemath_special::polygamma::zetac, s);

#[rustfmt::skip]
f1!("The `dilog` function; see the core module for its domain.", rm_special_dilog, rm_special_dilog_f32, ricemath_special::polygamma::dilog, x);

#[rustfmt::skip]
f1!("The `dirichlet_eta` function; see the core module for its domain.", rm_special_dirichlet_eta, rm_special_dirichlet_eta_f32, ricemath_special::polygamma::dirichlet_eta, s);

#[rustfmt::skip]
f1!("The Struve function `H0`; see the core module for its domain.", rm_special_struve_h0, rm_special_struve_h0_f32, ricemath_special::struve::struve_h0, x);

#[rustfmt::skip]
f1!("The Struve function `H1`; see the core module for its domain.", rm_special_struve_h1, rm_special_struve_h1_f32, ricemath_special::struve::struve_h1, x);

#[rustfmt::skip]
f1!("The Struve function `L0`; see the core module for its domain.", rm_special_struve_l0, rm_special_struve_l0_f32, ricemath_special::struve::struve_l0, x);

#[rustfmt::skip]
f1!("The Struve function `L1`; see the core module for its domain.", rm_special_struve_l1, rm_special_struve_l1_f32, ricemath_special::struve::struve_l1, x);

// SAFETY contract: out is null or aligned and writable for `len` values of T (len is not read when out is null).
unsafe fn call_buffer<T: Copy>(
    out: *mut T,
    len: u64,
    inputs: &[&str],
    out_position: i32,
    f: impl FnOnce(&mut [T]) -> Result<(), Error>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(Fault {
            code: RM_SPECIAL_NULL_POINTER + 256 * (out_position + 1),
            field: "out",
            reason: "the pointer is null",
        });
    }
    let Ok(len) = usize::try_from(len) else {
        return Err(Fault {
            code: RM_SPECIAL_INVALID_INPUT + 256 * (out_position + 2),
            field: "out",
            reason: "the length does not fit",
        });
    };
    // SAFETY: the caller guarantees `len` writable, aligned values at `out`.
    let slice = unsafe { core::slice::from_raw_parts_mut(out, len) };
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| f(slice))) else {
        return Err(Fault {
            code: RM_SPECIAL_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = f(slice);
    result.map_err(|error| fault_of(&error, inputs))
}

macro_rules! f_int {
    ($doc:literal, $name:ident, $f32:ident, $core:path, n, x) => {
        f_int!(@emit $doc, $name, $core, f64);
        f_int!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for one value.
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(n: i32, x: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call(out, &["n", "x"], || $core(n, x)) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! f_fill {
    ($doc:literal, $name:ident, $f32:ident, $core:path, x) => {
        f_fill!(@emit $doc, $name, $core, f64);
        f_fill!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for `len` values.
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(x: $ty, out: *mut $ty, len: u64, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call_buffer(out, len, &["x", "out", "len"], 1, |slice| $core(x, slice)) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! f_zeros {
    ($doc:literal, $name:ident, $f32:ident, $core:path, out) => {
        f_zeros!(@emit $doc, $name, $core, f64);
        f_zeros!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for `len` values.
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(out: *mut $ty, len: u64, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call_buffer(out, len, &["out", "len"], 0, |slice| $core(slice)) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! f_cpair {
    ($doc:literal, $name:ident, $f32:ident, $core:path) => {
        f_cpair!(@emit $doc, $name, $core, f64);
        f_cpair!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for two values (real part, imaginary part).
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(re: $ty, im: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe {
                call_buffer(out, 2, &["re", "im", "out"], 2, |slice| {
                    $core(re, im).map(|(a, b)| slice.copy_from_slice(&[a, b]))
                })
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! f_quad {
    ($doc:literal, $name:ident, $f32:ident, $core:path, x) => {
        f_quad!(@emit $doc, $name, $core, f64);
        f_quad!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for four values.
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(x: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe {
                call_buffer(out, 4, &["x", "out"], 1, |slice| {
                    $core(x).map(|(a, b, c, d)| slice.copy_from_slice(&[a, b, c, d]))
                })
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! f_pair {
    ($doc:literal, $name:ident, $f32:ident, $core:path, x) => {
        f_pair!(@emit $doc, $name, $core, f64);
        f_pair!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out_a` and `out_b` are null or aligned and writable for one value each, and disjoint.
        /// `detail` is null or aligned and writable for one struct, disjoint from both outputs.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(x: $ty, out_a: *mut $ty, out_b: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            let result = if out_a.is_null() || out_b.is_null() {
                Err(Fault {
                    code: RM_SPECIAL_NULL_POINTER + 256 * if out_a.is_null() { 2 } else { 3 },
                    field: if out_a.is_null() { "out_a" } else { "out_b" },
                    reason: "the pointer is null",
                })
            } else {
                #[cfg(feature = "std")]
                let caught = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| $core(x)));
                #[cfg(not(feature = "std"))]
                let caught: Result<_, ()> = Ok($core(x));
                match caught {
                    Ok(Ok((a, b))) => {
                        // SAFETY: both pointers are nonnull; the caller guarantees alignment and writability.
                        unsafe {
                            *out_a = a;
                            *out_b = b;
                        }
                        Ok(())
                    }
                    Ok(Err(error)) => Err(fault_of(&error, &["x", "out_a", "out_b"][..1])),
                    Err(_) => Err(Fault {
                        code: RM_SPECIAL_PANIC,
                        field: "",
                        reason: "the library had an internal error",
                    }),
                }
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! f_nupair {
    ($doc:literal, $name:ident, $f32:ident, $core:path, nu, x) => {
        f_nupair!(@emit $doc, $name, $core, f64);
        f_nupair!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for two values.
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(nu: $ty, x: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe {
                call_buffer(out, 2, &["nu", "x", "out"], 2, |slice| {
                    $core(nu, x).map(|(a, b)| slice.copy_from_slice(&[a, b]))
                })
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! f_nk {
    ($doc:literal, $name:ident, $f32:ident, $core:path, n, k) => {
        f_nk!(@emit $doc, $name, $core, f64);
        f_nk!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for one value.
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(n: u32, k: u32, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call(out, &["n", "k"], || $core(n, k)) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! f_nzeros {
    ($doc:literal, $name:ident, $f32:ident, $core:path, n) => {
        f_nzeros!(@emit $doc, $name, $core, f64);
        f_nzeros!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for `len` values.
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(n: u32, out: *mut $ty, len: u64, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call_buffer(out, len, &["n", "out", "len"], 1, |slice| $core(n, slice)) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
f1!("The Bessel function `J0` of order 0 or 1; see the core module for its domain.", rm_special_bessel_j0, rm_special_bessel_j0_f32, ricemath_special::bessel::bessel_j0, x);
#[rustfmt::skip]
f1!("The Bessel function `J1` of order 0 or 1; see the core module for its domain.", rm_special_bessel_j1, rm_special_bessel_j1_f32, ricemath_special::bessel::bessel_j1, x);
#[rustfmt::skip]
f1!("The Bessel function `Y0` of order 0 or 1; see the core module for its domain.", rm_special_bessel_y0, rm_special_bessel_y0_f32, ricemath_special::bessel::bessel_y0, x);
#[rustfmt::skip]
f1!("The Bessel function `Y1` of order 0 or 1; see the core module for its domain.", rm_special_bessel_y1, rm_special_bessel_y1_f32, ricemath_special::bessel::bessel_y1, x);
#[rustfmt::skip]
f1!("The Bessel function `I0` of order 0 or 1; see the core module for its domain.", rm_special_bessel_i0, rm_special_bessel_i0_f32, ricemath_special::bessel::bessel_i0, x);
#[rustfmt::skip]
f1!("The Bessel function `I1` of order 0 or 1; see the core module for its domain.", rm_special_bessel_i1, rm_special_bessel_i1_f32, ricemath_special::bessel::bessel_i1, x);
#[rustfmt::skip]
f1!("The Bessel function `I0E` of order 0 or 1; see the core module for its domain.", rm_special_bessel_i0e, rm_special_bessel_i0e_f32, ricemath_special::bessel::bessel_i0e, x);
#[rustfmt::skip]
f1!("The Bessel function `I1E` of order 0 or 1; see the core module for its domain.", rm_special_bessel_i1e, rm_special_bessel_i1e_f32, ricemath_special::bessel::bessel_i1e, x);
#[rustfmt::skip]
f1!("The Bessel function `K0` of order 0 or 1; see the core module for its domain.", rm_special_bessel_k0, rm_special_bessel_k0_f32, ricemath_special::bessel::bessel_k0, x);
#[rustfmt::skip]
f1!("The Bessel function `K1` of order 0 or 1; see the core module for its domain.", rm_special_bessel_k1, rm_special_bessel_k1_f32, ricemath_special::bessel::bessel_k1, x);
#[rustfmt::skip]
f1!("The Bessel function `K0E` of order 0 or 1; see the core module for its domain.", rm_special_bessel_k0e, rm_special_bessel_k0e_f32, ricemath_special::bessel::bessel_k0e, x);
#[rustfmt::skip]
f1!("The Bessel function `K1E` of order 0 or 1; see the core module for its domain.", rm_special_bessel_k1e, rm_special_bessel_k1e_f32, ricemath_special::bessel::bessel_k1e, x);
#[rustfmt::skip]
f1!("The Airy function `ai`; see the core module for its domain.", rm_special_airy_ai, rm_special_airy_ai_f32, ricemath_special::airy::airy_ai, x);
#[rustfmt::skip]
f1!("The Airy function `aip`; see the core module for its domain.", rm_special_airy_aip, rm_special_airy_aip_f32, ricemath_special::airy::airy_aip, x);
#[rustfmt::skip]
f1!("The Airy function `bi`; see the core module for its domain.", rm_special_airy_bi, rm_special_airy_bi_f32, ricemath_special::airy::airy_bi, x);
#[rustfmt::skip]
f1!("The Airy function `bip`; see the core module for its domain.", rm_special_airy_bip, rm_special_airy_bip_f32, ricemath_special::airy::airy_bip, x);
#[rustfmt::skip]
f1!("The Airy function `aie`; see the core module for its domain.", rm_special_airy_aie, rm_special_airy_aie_f32, ricemath_special::airy::airy_aie, x);
#[rustfmt::skip]
f1!("The Airy function `aipe`; see the core module for its domain.", rm_special_airy_aipe, rm_special_airy_aipe_f32, ricemath_special::airy::airy_aipe, x);
#[rustfmt::skip]
f1!("The Airy function `bie`; see the core module for its domain.", rm_special_airy_bie, rm_special_airy_bie_f32, ricemath_special::airy::airy_bie, x);
#[rustfmt::skip]
f1!("The Airy function `bipe`; see the core module for its domain.", rm_special_airy_bipe, rm_special_airy_bipe_f32, ricemath_special::airy::airy_bipe, x);
#[rustfmt::skip]
f_int!("The Bessel function `jn` of integer order `n`; see the core module for its domain.", rm_special_bessel_jn, rm_special_bessel_jn_f32, ricemath_special::bessel::bessel_jn, n, x);
#[rustfmt::skip]
f_int!("The Bessel function `yn` of integer order `n`; see the core module for its domain.", rm_special_bessel_yn, rm_special_bessel_yn_f32, ricemath_special::bessel::bessel_yn, n, x);
#[rustfmt::skip]
f_int!("The Bessel function `in` of integer order `n`; see the core module for its domain.", rm_special_bessel_in, rm_special_bessel_in_f32, ricemath_special::bessel::bessel_in, n, x);
#[rustfmt::skip]
f_int!("The Bessel function `ine` of integer order `n`; see the core module for its domain.", rm_special_bessel_ine, rm_special_bessel_ine_f32, ricemath_special::bessel::bessel_ine, n, x);
#[rustfmt::skip]
f_int!("The Bessel function `kn` of integer order `n`; see the core module for its domain.", rm_special_bessel_kn, rm_special_bessel_kn_f32, ricemath_special::bessel::bessel_kn, n, x);
#[rustfmt::skip]
f_int!("The Bessel function `kne` of integer order `n`; see the core module for its domain.", rm_special_bessel_kne, rm_special_bessel_kne_f32, ricemath_special::bessel::bessel_kne, n, x);
#[rustfmt::skip]
f_order!("The spherical Bessel function `j`; see the core module for its domain.", rm_special_spherical_bessel_j, rm_special_spherical_bessel_j_f32, ricemath_special::bessel::spherical_bessel_j, n, x);
#[rustfmt::skip]
f_order!("The spherical Bessel function `y`; see the core module for its domain.", rm_special_spherical_bessel_y, rm_special_spherical_bessel_y_f32, ricemath_special::bessel::spherical_bessel_y, n, x);
#[rustfmt::skip]
f_fill!("Fills `out[0..len]` with the orders 0 to len-1 of the Bessel family `j`; see the core module.", rm_special_bessel_j_fill, rm_special_bessel_j_fill_f32, ricemath_special::bessel::bessel_j_fill, x);
#[rustfmt::skip]
f_fill!("Fills `out[0..len]` with the orders 0 to len-1 of the Bessel family `y`; see the core module.", rm_special_bessel_y_fill, rm_special_bessel_y_fill_f32, ricemath_special::bessel::bessel_y_fill, x);
#[rustfmt::skip]
f_fill!("Fills `out[0..len]` with the orders 0 to len-1 of the Bessel family `i`; see the core module.", rm_special_bessel_i_fill, rm_special_bessel_i_fill_f32, ricemath_special::bessel::bessel_i_fill, x);
#[rustfmt::skip]
f_fill!("Fills `out[0..len]` with the orders 0 to len-1 of the Bessel family `ie`; see the core module.", rm_special_bessel_ie_fill, rm_special_bessel_ie_fill_f32, ricemath_special::bessel::bessel_ie_fill, x);
#[rustfmt::skip]
f_fill!("Fills `out[0..len]` with the orders 0 to len-1 of the Bessel family `k`; see the core module.", rm_special_bessel_k_fill, rm_special_bessel_k_fill_f32, ricemath_special::bessel::bessel_k_fill, x);
#[rustfmt::skip]
f_fill!("Fills `out[0..len]` with the orders 0 to len-1 of the Bessel family `ke`; see the core module.", rm_special_bessel_ke_fill, rm_special_bessel_ke_fill_f32, ricemath_special::bessel::bessel_ke_fill, x);
#[rustfmt::skip]
f_quad!("The Airy values `Ai, Ai', Bi, Bi'` (`airy`) written to four values at `out`; see the core module.", rm_special_airy, rm_special_airy_f32, ricemath_special::airy::airy, x);
#[rustfmt::skip]
f_quad!("The Airy values `Ai, Ai', Bi, Bi'` (`airy_scaled`) written to four values at `out`; see the core module.", rm_special_airy_scaled, rm_special_airy_scaled_f32, ricemath_special::airy::airy_scaled, x);
#[rustfmt::skip]
f_zeros!("Fills `out[0..len]` with the zeros `ai_zeros` nearest to 0 first; see the core module.", rm_special_airy_ai_zeros, rm_special_airy_ai_zeros_f32, ricemath_special::airy::airy_ai_zeros, out);
#[rustfmt::skip]
f_zeros!("Fills `out[0..len]` with the zeros `aip_zeros` nearest to 0 first; see the core module.", rm_special_airy_aip_zeros, rm_special_airy_aip_zeros_f32, ricemath_special::airy::airy_aip_zeros, out);
#[rustfmt::skip]
f_zeros!("Fills `out[0..len]` with the zeros `bi_zeros` nearest to 0 first; see the core module.", rm_special_airy_bi_zeros, rm_special_airy_bi_zeros_f32, ricemath_special::airy::airy_bi_zeros, out);
#[rustfmt::skip]
f_zeros!("Fills `out[0..len]` with the zeros `bip_zeros` nearest to 0 first; see the core module.", rm_special_airy_bip_zeros, rm_special_airy_bip_zeros_f32, ricemath_special::airy::airy_bip_zeros, out);

macro_rules! f4 {
    ($doc:literal, $name:ident, $f32:ident, $core:path, $a:ident, $b:ident, $c:ident, $d:ident) => {
        f3!(@emit $doc, $name, $f32, $core, $a, $b, $c, $d);
    };
}

// Three inputs; the core crate has one function for f64 and one for f32.
macro_rules! fs3 {
    ($doc:literal, $name:ident, $f32:ident, $core:path, $core32:path, $a:ident, $b:ident, $c:ident) => {
        fs3!(@emit $doc, $name, $core, f64, $a, $b, $c);
        fs3!(@emit $doc, $f32, $core32, f32, $a, $b, $c);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty, $a:ident, $b:ident, $c:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value.
        /// `detail` is null, or aligned and valid for a write of one struct,
        /// and it does not overlap `out`. Overlap is not checked.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($a: $ty, $b: $ty, $c: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call(out, &[stringify!($a), stringify!($b), stringify!($c)], || $core($a, $b, $c)) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

// Three inputs, two outputs: the value and the sign (core returns a pair).
macro_rules! fs3_pair {
    ($doc:literal, $name:ident, $f32:ident, $core:path, $core32:path, a, b, x) => {
        fs3_pair!(@emit $doc, $name, $core, f64);
        fs3_pair!(@emit $doc, $f32, $core32, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for two values.
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(a: $ty, b: $ty, x: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe {
                call_buffer(out, 2, &["a", "b", "x", "out"], 3, |slice| {
                    $core(a, b, x).map(|(v, sign)| slice.copy_from_slice(&[v, sign]))
                })
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
fs3!("Kummer's function `M(a, b, x)` (1F1); the guaranteed region is in the core note.", rm_special_hyp1f1, rm_special_hyp1f1_f32, ricemath_special::hyp1f1::hyp1f1, ricemath_special::hyp1f1::hyp1f1_f32, a, b, x);
#[rustfmt::skip]
fs3!("The regularized Kummer function `M(a, b, x) / Gamma(b)`.", rm_special_hyp1f1_regularized, rm_special_hyp1f1_regularized_f32, ricemath_special::hyp1f1::hyp1f1_regularized, ricemath_special::hyp1f1::hyp1f1_regularized_f32, a, b, x);
#[rustfmt::skip]
fs3!("Tricomi's function `U(a, b, x)`.", rm_special_hyperu, rm_special_hyperu_f32, ricemath_special::hyp1f1::hyperu, ricemath_special::hyp1f1::hyperu_f32, a, b, x);
#[rustfmt::skip]
fs3_pair!("The pair `ln |M(a, b, x)|` and the sign of `M(a, b, x)`; out points to two values.", rm_special_ln_hyp1f1, rm_special_ln_hyp1f1_f32, ricemath_special::hyp1f1::ln_hyp1f1, ricemath_special::hyp1f1::ln_hyp1f1_f32, a, b, x);
#[rustfmt::skip]
f4!("The Gauss hypergeometric function `F(a, b; c; x)` (2F1).", rm_special_hyp2f1, rm_special_hyp2f1_f32, ricemath_special::hyp2f1::hyp2f1, a, b, c, x);
#[rustfmt::skip]
f4!("The regularized Gauss function `F(a, b; c; x) / Gamma(c)`.", rm_special_hyp2f1_regularized, rm_special_hyp2f1_regularized_f32, ricemath_special::hyp2f1::hyp2f1_regularized, a, b, c, x);
#[rustfmt::skip]
f2!("The polylogarithm `Li_s(x)` for real order `s` and `x <= 1`.", rm_special_polylog, rm_special_polylog_f32, ricemath_special::polylog::polylog, s, x);
#[rustfmt::skip]
f2!("The Fermi-Dirac integral `F_s(x)` of order `s > -1`, with the factor `1/Gamma(s+1)`.", rm_special_fermi_dirac, rm_special_fermi_dirac_f32, ricemath_special::polylog::fermi_dirac, s, x);
#[rustfmt::skip]
f1!("The Fermi-Dirac integral of order -1/2.", rm_special_fermi_dirac_minus_half, rm_special_fermi_dirac_minus_half_f32, ricemath_special::polylog::fermi_dirac_minus_half, x);
#[rustfmt::skip]
f1!("The Fermi-Dirac integral of order 1/2.", rm_special_fermi_dirac_half, rm_special_fermi_dirac_half_f32, ricemath_special::polylog::fermi_dirac_half, x);
#[rustfmt::skip]
f1!("The Fermi-Dirac integral of order 3/2.", rm_special_fermi_dirac_three_halves, rm_special_fermi_dirac_three_halves_f32, ricemath_special::polylog::fermi_dirac_three_halves, x);
#[rustfmt::skip]
f2!("The Bose-Einstein integral `G_s(x)` for `x < 0` (`x = 0` needs `s > 0`).", rm_special_bose_einstein, rm_special_bose_einstein_f32, ricemath_special::polylog::bose_einstein, s, x);
#[rustfmt::skip]
f1!("The function `lambert_w0`: W0(x), x >= -1/e; see the core module for its domain.", rm_special_lambert_w0, rm_special_lambert_w0_f32, ricemath_special::lambert_w::lambert_w0, x);
#[rustfmt::skip]
f1!("The function `lambert_wm1`: W-1(x), -1/e <= x < 0; see the core module for its domain.", rm_special_lambert_wm1, rm_special_lambert_wm1_f32, ricemath_special::lambert_w::lambert_wm1, x);
#[rustfmt::skip]
f1!("The function `wright_omega`: Wright omega, W0(exp(x)); see the core module for its domain.", rm_special_wright_omega, rm_special_wright_omega_f32, ricemath_special::lambert_w::wright_omega, x);
#[rustfmt::skip]
f1!("The function `lambert_w0_prime`: derivative of W0; see the core module for its domain.", rm_special_lambert_w0_prime, rm_special_lambert_w0_prime_f32, ricemath_special::lambert_w::lambert_w0_prime, x);
#[rustfmt::skip]
f1!("The function `lambert_wm1_prime`: derivative of W-1; see the core module for its domain.", rm_special_lambert_wm1_prime, rm_special_lambert_wm1_prime_f32, ricemath_special::lambert_w::lambert_wm1_prime, x);
#[rustfmt::skip]
f1!("The function `wright_omega_prime`: derivative of the Wright omega; see the core module for its domain.", rm_special_wright_omega_prime, rm_special_wright_omega_prime_f32, ricemath_special::lambert_w::wright_omega_prime, x);
#[rustfmt::skip]
f1!("The function `lambert_w0_branch`: W0(p - 1/e), p >= 0; see the core module for its domain.", rm_special_lambert_w0_branch, rm_special_lambert_w0_branch_f32, ricemath_special::lambert_w::lambert_w0_branch, p);
#[rustfmt::skip]
f1!("The function `lambert_wm1_branch`: W-1(p - 1/e), 0 <= p <= 1/e; see the core module for its domain.", rm_special_lambert_wm1_branch, rm_special_lambert_wm1_branch_f32, ricemath_special::lambert_w::lambert_wm1_branch, p);
#[rustfmt::skip]
f1!("The function `lambert_w0_prime_branch`: derivative of W0 at p - 1/e; see the core module for its domain.", rm_special_lambert_w0_prime_branch, rm_special_lambert_w0_prime_branch_f32, ricemath_special::lambert_w::lambert_w0_prime_branch, p);
#[rustfmt::skip]
f1!("The function `lambert_wm1_prime_branch`: derivative of W-1 at p - 1/e; see the core module for its domain.", rm_special_lambert_wm1_prime_branch, rm_special_lambert_wm1_prime_branch_f32, ricemath_special::lambert_w::lambert_wm1_prime_branch, p);
#[rustfmt::skip]
f_cpair!("The complex function `faddeeva_w`, w(z) = exp(-z^2) erfc(-i z); out holds the real and the imaginary part; see the core module.", rm_special_faddeeva_w, rm_special_faddeeva_w_f32, ricemath_special::faddeeva::faddeeva_w);
#[rustfmt::skip]
f_cpair!("The complex function `erf_complex`, erf(z); out holds the real and the imaginary part; see the core module.", rm_special_erf_complex, rm_special_erf_complex_f32, ricemath_special::faddeeva::erf_complex);
#[rustfmt::skip]
f_cpair!("The complex function `erfc_complex`, erfc(z); out holds the real and the imaginary part; see the core module.", rm_special_erfc_complex, rm_special_erfc_complex_f32, ricemath_special::faddeeva::erfc_complex);
#[rustfmt::skip]
f_cpair!("The complex function `erfi_complex`, erfi(z); out holds the real and the imaginary part; see the core module.", rm_special_erfi_complex, rm_special_erfi_complex_f32, ricemath_special::faddeeva::erfi_complex);
#[rustfmt::skip]
f3!("The function `voigt_profile`, the Voigt profile of unit area; see the core module for its domain.", rm_special_voigt_profile, rm_special_voigt_profile_f32, ricemath_special::faddeeva::voigt_profile, x, sigma, gamma);
#[rustfmt::skip]
f3!("The function `voigt_profile_dx`, its derivative in x; see the core module for its domain.", rm_special_voigt_profile_dx, rm_special_voigt_profile_dx_f32, ricemath_special::faddeeva::voigt_profile_dx, x, sigma, gamma);
#[rustfmt::skip]
f3!("The function `voigt_profile_dsigma`, its derivative in sigma; see the core module for its domain.", rm_special_voigt_profile_dsigma, rm_special_voigt_profile_dsigma_f32, ricemath_special::faddeeva::voigt_profile_dsigma, x, sigma, gamma);
#[rustfmt::skip]
f3!("The function `voigt_profile_dgamma`, its derivative in gamma; see the core module for its domain.", rm_special_voigt_profile_dgamma, rm_special_voigt_profile_dgamma_f32, ricemath_special::faddeeva::voigt_profile_dgamma, x, sigma, gamma);
#[rustfmt::skip]
f2!("The real-order Bessel function `bessel_j_nu`; see the core module for its domain.", rm_special_bessel_j_nu, rm_special_bessel_j_nu_f32, ricemath_special::bessel_real::bessel_j_nu, nu, x);
#[rustfmt::skip]
f2!("The real-order Bessel function `bessel_y_nu`; see the core module for its domain.", rm_special_bessel_y_nu, rm_special_bessel_y_nu_f32, ricemath_special::bessel_real::bessel_y_nu, nu, x);
#[rustfmt::skip]
f2!("The real-order Bessel function `bessel_i_nu`; see the core module for its domain.", rm_special_bessel_i_nu, rm_special_bessel_i_nu_f32, ricemath_special::bessel_real::bessel_i_nu, nu, x);
#[rustfmt::skip]
f2!("The real-order Bessel function `bessel_k_nu`; see the core module for its domain.", rm_special_bessel_k_nu, rm_special_bessel_k_nu_f32, ricemath_special::bessel_real::bessel_k_nu, nu, x);
#[rustfmt::skip]
f2!("The real-order Bessel function `bessel_i_nu_scaled`; see the core module for its domain.", rm_special_bessel_i_nu_scaled, rm_special_bessel_i_nu_scaled_f32, ricemath_special::bessel_real::bessel_i_nu_scaled, nu, x);
#[rustfmt::skip]
f2!("The real-order Bessel function `bessel_k_nu_scaled`; see the core module for its domain.", rm_special_bessel_k_nu_scaled, rm_special_bessel_k_nu_scaled_f32, ricemath_special::bessel_real::bessel_k_nu_scaled, nu, x);
#[rustfmt::skip]
f_nupair!("The real-order Bessel pair `bessel_jy_nu` written to two values at `out`; see the core module.", rm_special_bessel_jy_nu, rm_special_bessel_jy_nu_f32, ricemath_special::bessel_real::bessel_jy_nu, nu, x);
#[rustfmt::skip]
f_nupair!("The real-order Bessel pair `bessel_ik_nu` written to two values at `out`; see the core module.", rm_special_bessel_ik_nu, rm_special_bessel_ik_nu_f32, ricemath_special::bessel_real::bessel_ik_nu, nu, x);
#[rustfmt::skip]
f_nk!("The k-th positive zero `bessel_j_zero` for whole order `n`; see the core module for its domain.", rm_special_bessel_j_zero, rm_special_bessel_j_zero_f32, ricemath_special::bessel_zeros::bessel_j_zero, n, k);
#[rustfmt::skip]
f_nk!("The k-th positive zero `bessel_y_zero` for whole order `n`; see the core module for its domain.", rm_special_bessel_y_zero, rm_special_bessel_y_zero_f32, ricemath_special::bessel_zeros::bessel_y_zero, n, k);
#[rustfmt::skip]
f_nk!("The k-th positive zero `bessel_j_prime_zero` for whole order `n`; see the core module for its domain.", rm_special_bessel_j_prime_zero, rm_special_bessel_j_prime_zero_f32, ricemath_special::bessel_zeros::bessel_j_prime_zero, n, k);
#[rustfmt::skip]
f_nzeros!("Fills `out[0..len]` with the first zeros of `J_n`; see the core module.", rm_special_bessel_j_zeros, rm_special_bessel_j_zeros_f32, ricemath_special::bessel_zeros::bessel_j_zeros, n);
#[rustfmt::skip]
f1!("The `fresnel_c` function; see the core module for its domain.", rm_special_fresnel_c, rm_special_fresnel_c_f32, ricemath_special::fresnel::fresnel_c, x);

#[rustfmt::skip]
f1!("The `fresnel_s` function; see the core module for its domain.", rm_special_fresnel_s, rm_special_fresnel_s_f32, ricemath_special::fresnel::fresnel_s, x);

#[rustfmt::skip]
f1!("The `fresnel_f` function; see the core module for its domain.", rm_special_fresnel_f, rm_special_fresnel_f_f32, ricemath_special::fresnel::fresnel_f, x);

#[rustfmt::skip]
f1!("The `fresnel_g` function; see the core module for its domain.", rm_special_fresnel_g, rm_special_fresnel_g_f32, ricemath_special::fresnel::fresnel_g, x);

#[rustfmt::skip]
f1!("The `sin_integral` function; see the core module for its domain.", rm_special_sin_integral, rm_special_sin_integral_f32, ricemath_special::trig_integrals::sin_integral, x);

#[rustfmt::skip]
f1!("The `sin_integral_si` function; see the core module for its domain.", rm_special_sin_integral_si, rm_special_sin_integral_si_f32, ricemath_special::trig_integrals::sin_integral_si, x);

#[rustfmt::skip]
f1!("The `cos_integral` function; see the core module for its domain.", rm_special_cos_integral, rm_special_cos_integral_f32, ricemath_special::trig_integrals::cos_integral, x);

#[rustfmt::skip]
f1!("The `cos_integral_cin` function; see the core module for its domain.", rm_special_cos_integral_cin, rm_special_cos_integral_cin_f32, ricemath_special::trig_integrals::cos_integral_cin, x);

#[rustfmt::skip]
f1!("The `sinh_integral` function; see the core module for its domain.", rm_special_sinh_integral, rm_special_sinh_integral_f32, ricemath_special::trig_integrals::sinh_integral, x);

#[rustfmt::skip]
f1!("The `cosh_integral` function; see the core module for its domain.", rm_special_cosh_integral, rm_special_cosh_integral_f32, ricemath_special::trig_integrals::cosh_integral, x);

#[rustfmt::skip]
f1!("The `trig_integral_f` function; see the core module for its domain.", rm_special_trig_integral_f, rm_special_trig_integral_f_f32, ricemath_special::trig_integrals::trig_integral_f, x);

#[rustfmt::skip]
f1!("The `trig_integral_g` function; see the core module for its domain.", rm_special_trig_integral_g, rm_special_trig_integral_g_f32, ricemath_special::trig_integrals::trig_integral_g, x);

#[rustfmt::skip]
f1!("The `expint_ein` function; see the core module for its domain.", rm_special_expint_ein, rm_special_expint_ein_f32, ricemath_special::expint_ei::expint_ein, x);

#[rustfmt::skip]
f1!("The `expint_ei` function; see the core module for its domain.", rm_special_expint_ei, rm_special_expint_ei_f32, ricemath_special::expint_ei::expint_ei, x);

#[rustfmt::skip]
f1!("The `expint_ei_scaled` function; see the core module for its domain.", rm_special_expint_ei_scaled, rm_special_expint_ei_scaled_f32, ricemath_special::expint_ei::expint_ei_scaled, x);

#[rustfmt::skip]
f1!("The `log_integral` function; see the core module for its domain.", rm_special_log_integral, rm_special_log_integral_f32, ricemath_special::expint_ei::log_integral, x);

#[rustfmt::skip]
f1!("The `log_integral_offset` function; see the core module for its domain.", rm_special_log_integral_offset, rm_special_log_integral_offset_f32, ricemath_special::expint_ei::log_integral_offset, x);

#[rustfmt::skip]
f_pair!("The pair `(S, C)` of the Fresnel integrals written to `out_a` and `out_b`; see the core module.", rm_special_fresnel, rm_special_fresnel_f32, ricemath_special::fresnel::fresnel, x);

#[rustfmt::skip]
f_pair!("The pair `(Si, Ci)` written to `out_a` and `out_b`; see the core module.", rm_special_sin_cos_integral, rm_special_sin_cos_integral_f32, ricemath_special::trig_integrals::sin_cos_integral, x);

#[rustfmt::skip]
f_cpair!("The complex `zeta` function of `re + i im`; the output holds the real and the imaginary part.", rm_special_zeta_complex, rm_special_zeta_complex_f32, ricemath_special::zeta_complex::zeta_complex);

macro_rules! f_cpair_a {
    ($doc:literal, $name:ident, $f32:ident, $core:path) => {
        f_cpair_a!(@emit $doc, $name, $core, f64);
        f_cpair_a!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for two values (real part, imaginary part).
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(re: $ty, im: $ty, a: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe {
                call_buffer(out, 2, &["re", "im", "a", "out"], 3, |slice| {
                    $core(re, im, a).map(|(x, y)| slice.copy_from_slice(&[x, y]))
                })
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
f_cpair_a!("The complex Hurwitz `zeta` function of `re + i im` with shift `a`; the output holds the real and the imaginary part.", rm_special_hurwitz_zeta_complex, rm_special_hurwitz_zeta_complex_f32, ricemath_special::zeta_complex::hurwitz_zeta_complex);

#[rustfmt::skip]
f1!("The Riemann-Siegel theta function; see the core module for its domain.", rm_special_riemann_siegel_theta, rm_special_riemann_siegel_theta_f32, ricemath_special::zeta_complex::riemann_siegel_theta, t);

#[rustfmt::skip]
f1!("The Hardy Z function; see the core module for its domain.", rm_special_hardy_z, rm_special_hardy_z_f32, ricemath_special::zeta_complex::hardy_z, t);

macro_rules! f_idx {
    ($doc:literal, $name:ident, $f32:ident, $core:path, $argty:ty, $arg:ident) => {
        f_idx!(@emit $doc, $name, $core, $argty, $arg, f64);
        f_idx!(@emit $doc, $f32, $core, $argty, $arg, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $argty:ty, $arg:ident, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for one value.
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($arg: $argty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call(out, &[stringify!($arg)], || { let r: Result<$ty, Error> = $core($arg); r }) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
f_idx!("The Gram point of index `n` (the index may be negative).", rm_special_gram_point, rm_special_gram_point_f32, ricemath_special::zeta_complex::gram_point, i32, n);

#[rustfmt::skip]
f_idx!("The imaginary part of the zero number `n` (one-based) of the Riemann zeta function.", rm_special_zeta_zero, rm_special_zeta_zero_f32, ricemath_special::zeta_complex::zeta_zero, u32, n);

#[rustfmt::skip]
f_idx!("The Stieltjes constant of index `k`.", rm_special_stieltjes_gamma, rm_special_stieltjes_gamma_f32, ricemath_special::zeta_complex::stieltjes_gamma, u32, k);

macro_rules! f_dirichlet {
    ($doc:literal, $name:ident, $f32:ident) => {
        f_dirichlet!(@emit $doc, $name, f64);
        f_dirichlet!(@emit $doc, $f32, f32);
    };
    (@emit $doc:literal, $name:ident, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for two values (real part, imaginary part).
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(re: $ty, im: $ty, q: u32, n: u32, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe {
                call_buffer(out, 2, &["re", "im", "q", "n", "out"], 4, |slice| {
                    ricemath_special::zeta_complex::DirichletCharacter::new(q, n)
                        .and_then(|chi| ricemath_special::zeta_complex::dirichlet_l(re, im, &chi))
                        .map(|(x, y)| slice.copy_from_slice(&[x, y]))
                })
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
f_dirichlet!("The Dirichlet L-function of `re + i im` for the character with Conrey label `q`, `n`.", rm_special_dirichlet_l, rm_special_dirichlet_l_f32);

macro_rules! f_dchar {
    ($doc:literal, $name:ident, $f32:ident) => {
        f_dchar!(@emit $doc, $name, f64);
        f_dchar!(@emit $doc, $f32, f32);
    };
    (@emit $doc:literal, $name:ident, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for two values (real part, imaginary part).
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(q: u32, n: u32, m: u32, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe {
                call_buffer(out, 2, &["q", "n", "m", "out"], 3, |slice| {
                    ricemath_special::zeta_complex::DirichletCharacter::new(q, n).map(|chi| {
                        let (x, y) = chi.value::<$ty>(m);
                        slice.copy_from_slice(&[x, y]);
                    })
                })
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
f_dchar!("The value `chi(m)` of the Dirichlet character with Conrey label `q`, `n`.", rm_special_dirichlet_character_value, rm_special_dirichlet_character_value_f32);

/// The properties of the Dirichlet character with Conrey label `q`, `n`: `props[0]` is 1 for a
/// principal character, `props[1]` is 1 for an even one, `props[2]` is the order, `props[3]` the conductor.
///
/// # Safety
/// `props` is null or aligned and writable for four `u32` values.
/// `detail` is null or aligned and writable for one struct, disjoint from `props`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_special_dirichlet_character_info(
    q: u32,
    n: u32,
    props: *mut u32,
    detail: *mut RmSpecialErrorDetail,
) -> i32 {
    // SAFETY: the caller guarantees the output pointer contract.
    let result = unsafe {
        call_buffer(props, 4, &["q", "n", "props"], 2, |slice| {
            ricemath_special::zeta_complex::DirichletCharacter::new(q, n).map(|chi| {
                slice.copy_from_slice(&[
                    u32::from(chi.is_principal()),
                    u32::from(chi.is_even()),
                    chi.order(),
                    chi.conductor(),
                ]);
            })
        })
    };
    // SAFETY: the caller guarantees the detail pointer contract.
    unsafe { finish(result, detail) }
}

macro_rules! f_pair_nu {
    ($doc:literal, $name:ident, $f32:ident, $core:path, nu, x) => {
        f_pair_nu!(@emit $doc, $name, $core, f64);
        f_pair_nu!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out_a` and `out_b` are null or aligned and writable for one value each, and disjoint.
        /// `detail` is null or aligned and writable for one struct, disjoint from both outputs.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(nu: $ty, x: $ty, out_a: *mut $ty, out_b: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            let result = if out_a.is_null() || out_b.is_null() {
                Err(Fault {
                    code: RM_SPECIAL_NULL_POINTER + 256 * if out_a.is_null() { 3 } else { 4 },
                    field: if out_a.is_null() { "out_a" } else { "out_b" },
                    reason: "the pointer is null",
                })
            } else {
                #[cfg(feature = "std")]
                let caught = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| $core(nu, x)));
                #[cfg(not(feature = "std"))]
                let caught: Result<_, ()> = Ok($core(nu, x));
                match caught {
                    Ok(Ok((a, b))) => {
                        // SAFETY: both pointers are nonnull; the caller guarantees alignment and writability.
                        unsafe {
                            *out_a = a;
                            *out_b = b;
                        }
                        Ok(())
                    }
                    Ok(Err(error)) => Err(fault_of(&error, &["nu", "x"])),
                    Err(_) => Err(Fault {
                        code: RM_SPECIAL_PANIC,
                        field: "",
                        reason: "the library had an internal error",
                    }),
                }
            };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! f_zero_nk {
    ($doc:literal, $name:ident, $f32:ident, $core:path, n, k) => {
        f_zero_nk!(@emit $doc, $name, $core, f64);
        f_zero_nk!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for one value.
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(n: u32, k: u32, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call(out, &["n", "k"], || $core(n, k)) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! f_zeros_n {
    ($doc:literal, $name:ident, $f32:ident, $core:path, n) => {
        f_zeros_n!(@emit $doc, $name, $core, f64);
        f_zeros_n!(@emit $doc, $f32, $core, f32);
    };
    (@emit $doc:literal, $name:ident, $core:path, $ty:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or aligned and writable for `len` values.
        /// `detail` is null or aligned and writable for one struct, disjoint from `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(n: u32, out: *mut $ty, len: u64, detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            let result = unsafe { call_buffer(out, len, &["n", "out", "len"], 1, |slice| $core(n, slice)) };
            // SAFETY: the caller guarantees the detail pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
f2!("The Bessel function `J_nu(x)` of real order; see the core module for its domain.", rm_special_bessel_j_nu, rm_special_bessel_j_nu_f32, ricemath_special::bessel_real::bessel_j_nu, nu, x);
#[rustfmt::skip]
f2!("The Bessel function `Y_nu(x)` of real order; see the core module for its domain.", rm_special_bessel_y_nu, rm_special_bessel_y_nu_f32, ricemath_special::bessel_real::bessel_y_nu, nu, x);
#[rustfmt::skip]
f2!("The modified Bessel function `I_nu(x)` of real order; see the core module for its domain.", rm_special_bessel_i_nu, rm_special_bessel_i_nu_f32, ricemath_special::bessel_real::bessel_i_nu, nu, x);
#[rustfmt::skip]
f2!("The modified Bessel function `K_nu(x)` of real order; see the core module for its domain.", rm_special_bessel_k_nu, rm_special_bessel_k_nu_f32, ricemath_special::bessel_real::bessel_k_nu, nu, x);
#[rustfmt::skip]
f2!("The scaled function `exp(-x) I_nu(x)`; see the core module for its domain.", rm_special_bessel_i_nu_scaled, rm_special_bessel_i_nu_scaled_f32, ricemath_special::bessel_real::bessel_i_nu_scaled, nu, x);
#[rustfmt::skip]
f2!("The scaled function `exp(x) K_nu(x)`; see the core module for its domain.", rm_special_bessel_k_nu_scaled, rm_special_bessel_k_nu_scaled_f32, ricemath_special::bessel_real::bessel_k_nu_scaled, nu, x);
#[rustfmt::skip]
f_pair_nu!("The pair `(J_nu, Y_nu)` written to `out_a` and `out_b`; see the core module.", rm_special_bessel_jy_nu, rm_special_bessel_jy_nu_f32, ricemath_special::bessel_real::bessel_jy_nu, nu, x);
#[rustfmt::skip]
f_pair_nu!("The pair `(I_nu, K_nu)` written to `out_a` and `out_b`; see the core module.", rm_special_bessel_ik_nu, rm_special_bessel_ik_nu_f32, ricemath_special::bessel_real::bessel_ik_nu, nu, x);
#[rustfmt::skip]
f_zero_nk!("The k-th positive zero of `J_n`; see the core module for its domain.", rm_special_bessel_j_zero, rm_special_bessel_j_zero_f32, ricemath_special::bessel_zeros::bessel_j_zero, n, k);
#[rustfmt::skip]
f_zero_nk!("The k-th positive zero of `Y_n`; see the core module for its domain.", rm_special_bessel_y_zero, rm_special_bessel_y_zero_f32, ricemath_special::bessel_zeros::bessel_y_zero, n, k);
#[rustfmt::skip]
f_zero_nk!("The k-th positive zero of `J_n'`; see the core module for its domain.", rm_special_bessel_j_prime_zero, rm_special_bessel_j_prime_zero_f32, ricemath_special::bessel_zeros::bessel_j_prime_zero, n, k);
#[rustfmt::skip]
f_zeros_n!("Fills `out[0..len]` with the first `len` positive zeros of `J_n`; see the core module.", rm_special_bessel_j_zeros, rm_special_bessel_j_zeros_f32, ricemath_special::bessel_zeros::bessel_j_zeros, n);
