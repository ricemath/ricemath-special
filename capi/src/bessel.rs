//! C exports for real-order Bessel functions and whole-order zeros.
//! The generated declarations are in `ricemath_special_bessel.h`.
use super::measured::{measure, run_u};
use super::uncertain::{RmMeasured, RmMeasuredOut, fault_u};
use super::{RmSpecialErrorDetail, call, call_buffer, finish};
use ricemath_special::{bessel_real, bessel_zeros};

macro_rules! scalar {
    ($name:ident, $single:ident, $core:path, $a:ident, $b:ident, $kind:ident) => {
        scalar!(@emit $name, $core, $a, $b, $kind, f64);
        scalar!(@emit $single, $core, $a, $b, $kind, f32);
    };
    (@emit $name:ident, $core:path, $a:ident, $b:ident, real, $ty:ty) => {
        scalar!(@fn $name, $core, $a, $b, $ty, $ty);
    };
    (@emit $name:ident, $core:path, $a:ident, $b:ident, zero, $ty:ty) => {
        scalar!(@fn $name, $core, $a, $b, u32, $ty);
    };
    (@fn $name:ident, $core:path, $a:ident, $b:ident, $input:ty, $ty:ty) => {
        /// Computes the named Bessel function, with status and caller-owned detail.
        ///
        /// # Safety
        /// `out` is null or writable for one value. `detail` is null or writable
        /// for one struct, aligned and disjoint from the output.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($a: $input, $b: $input, out: *mut $ty,
            detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: the caller guarantees writable, aligned output storage.
            let result = unsafe { call(out, &[stringify!($a), stringify!($b)], || $core($a, $b)) };
            // SAFETY: detail meets the caller-owned pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! pair {
    ($name:ident, $single:ident, $core:path) => {
        pair!(@emit $name, $core, f64);
        pair!(@emit $single, $core, f32);
    };
    (@emit $name:ident, $core:path, $ty:ty) => {
        /// Computes the pair in the function name, in that order.
        ///
        /// # Safety
        /// `out` is null or writable for two values. `detail` is null or writable
        /// for one struct, aligned and disjoint from the output.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(nu: $ty, x: $ty, out: *mut $ty,
            detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: out holds two values, or is null for a checked error.
            let result = unsafe { call_buffer(out, 2, &["nu", "x", "out"], 2, |slice| {
                $core(nu, x).map(|(a, b)| slice.copy_from_slice(&[a, b]))
            }) };
            // SAFETY: detail meets the caller-owned pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! zeros {
    ($name:ident, $single:ident) => {
        zeros!(@emit $name, f64);
        zeros!(@emit $single, f32);
    };
    (@emit $name:ident, $ty:ty) => {
        /// Fills `len` positive zeros of `J_n`, excluding zero itself.
        ///
        /// # Safety
        /// `out` is null or writable for `len` values. `detail` is null or writable
        /// for one struct, aligned and disjoint from the output.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(n: u32, out: *mut $ty, len: u64,
            detail: *mut RmSpecialErrorDetail) -> i32 {
            // SAFETY: out meets the caller-owned buffer contract.
            let result = unsafe { call_buffer(out, len, &["n", "out", "len"], 1, |slice| {
                bessel_zeros::bessel_j_zeros::<$ty>(n, &mut [])?;
                let mut scratch = [0.0; 1000];
                let pending = scratch.get_mut(..slice.len()).ok_or(
                    ricemath_special::Error::InvalidInput {
                        name: "len", reason: "not supported: at most 1000 zeros",
                    })?;
                bessel_zeros::bessel_j_zeros(n, pending)?;
                slice.copy_from_slice(pending);
                Ok(())
            }) };
            // SAFETY: detail meets the caller-owned pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! measured {
    ($name:ident, $single:ident, $core:path) => {
        measured!(@emit $name, $core, f64);
        measured!(@emit $single, $core, f32);
    };
    (@emit $name:ident, $core:path, $ty:ty) => {
        /// Propagates uncertainty in x, with exact order nu.
        ///
        /// # Safety
        /// `out` is null or writable for one measured result. `detail` is null
        /// or writable for one struct, aligned and disjoint from the output.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(nu: $ty, x: RmMeasured<$ty>,
            out: *mut RmMeasuredOut<$ty>, detail: *mut RmSpecialErrorDetail) -> i32 {
            const NAMES: [&str; 2] = ["nu", "x"];
            // SAFETY: output meets the caller-owned pointer contract.
            let result = unsafe { run_u(&NAMES, out, || {
                let x = measure(&NAMES, "x", x)?;
                $core(nu, x).map_err(|error| fault_u(&error, &NAMES))
            }) };
            // SAFETY: detail meets the caller-owned pointer contract.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
scalar!(rm_special_bessel_j_nu, rm_special_bessel_j_nu_f32, bessel_real::bessel_j_nu, nu, x, real);
#[rustfmt::skip]
scalar!(rm_special_bessel_y_nu, rm_special_bessel_y_nu_f32, bessel_real::bessel_y_nu, nu, x, real);
#[rustfmt::skip]
scalar!(rm_special_bessel_i_nu, rm_special_bessel_i_nu_f32, bessel_real::bessel_i_nu, nu, x, real);
#[rustfmt::skip]
scalar!(rm_special_bessel_k_nu, rm_special_bessel_k_nu_f32, bessel_real::bessel_k_nu, nu, x, real);
#[rustfmt::skip]
scalar!(rm_special_bessel_i_nu_scaled, rm_special_bessel_i_nu_scaled_f32, bessel_real::bessel_i_nu_scaled, nu, x, real);
#[rustfmt::skip]
scalar!(rm_special_bessel_k_nu_scaled, rm_special_bessel_k_nu_scaled_f32, bessel_real::bessel_k_nu_scaled, nu, x, real);
#[rustfmt::skip]
scalar!(rm_special_bessel_j_zero, rm_special_bessel_j_zero_f32, bessel_zeros::bessel_j_zero, n, k, zero);
#[rustfmt::skip]
scalar!(rm_special_bessel_y_zero, rm_special_bessel_y_zero_f32, bessel_zeros::bessel_y_zero, n, k, zero);
#[rustfmt::skip]
scalar!(rm_special_bessel_j_prime_zero, rm_special_bessel_j_prime_zero_f32, bessel_zeros::bessel_j_prime_zero, n, k, zero);
#[rustfmt::skip]
pair!(rm_special_bessel_jy_nu, rm_special_bessel_jy_nu_f32, bessel_real::bessel_jy_nu);
#[rustfmt::skip]
pair!(rm_special_bessel_ik_nu, rm_special_bessel_ik_nu_f32, bessel_real::bessel_ik_nu);
zeros!(rm_special_bessel_j_zeros, rm_special_bessel_j_zeros_f32);
#[rustfmt::skip]
measured!(rm_special_bessel_j_nu_u, rm_special_bessel_j_nu_u_f32, bessel_real::bessel_j_nu_u);
#[rustfmt::skip]
measured!(rm_special_bessel_y_nu_u, rm_special_bessel_y_nu_u_f32, bessel_real::bessel_y_nu_u);
#[rustfmt::skip]
measured!(rm_special_bessel_i_nu_u, rm_special_bessel_i_nu_u_f32, bessel_real::bessel_i_nu_u);
#[rustfmt::skip]
measured!(rm_special_bessel_k_nu_u, rm_special_bessel_k_nu_u_f32, bessel_real::bessel_k_nu_u);
#[rustfmt::skip]
measured!(rm_special_bessel_i_nu_scaled_u, rm_special_bessel_i_nu_scaled_u_f32, bessel_real::bessel_i_nu_scaled_u);
#[rustfmt::skip]
measured!(rm_special_bessel_k_nu_scaled_u, rm_special_bessel_k_nu_scaled_u_f32, bessel_real::bessel_k_nu_scaled_u);
