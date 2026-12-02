//! Stateless C interface to `ricemath-special`.
//! Outputs are written only on status 0. Returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_special::Error;

// The core functions return errors and do not panic. A static library is the last
// Rust artifact of a firmware image, so it must hold the handler; firmware links
// one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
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

// SAFETY contract: out must be null or aligned and writable for one T.
unsafe fn call<T: Copy>(out: *mut T, inputs: &[&str], f: impl FnOnce() -> Result<T, Error>) -> i32 {
    if out.is_null() {
        return RM_SPECIAL_NULL_POINTER + 256 * (i32::try_from(inputs.len()).unwrap_or(0) + 1);
    }
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) {
        Ok(result) => result,
        Err(_) => return RM_SPECIAL_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(value) => {
            // SAFETY: out is nonnull and the caller guarantees alignment and writability.
            unsafe {
                *out = value;
            }
            RM_SPECIAL_OK
        }
        Err(error) => error_code(&error, inputs),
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: f64,)+ out: *mut f64) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            unsafe { call(out, &[$(stringify!($arg)),+], || $core($($arg),+)) }
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32($($arg: f32,)+ out: *mut f32) -> i32 {
            // SAFETY: the caller guarantees the output pointer contract.
            unsafe { call(out, &[$(stringify!($arg)),+], || $core($($arg),+)) }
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

f1!(
    "The gamma function `Gamma(x)`.",
    rm_special_gamma,
    rm_special_gamma_f32,
    ricemath_special::gamma,
    x
);
f1!(
    "The natural logarithm of the absolute value of the gamma function, `ln |Gamma(x)|`.",
    rm_special_ln_gamma,
    rm_special_ln_gamma_f32,
    ricemath_special::ln_gamma,
    x
);
f1!(
    "The sign of the gamma function: `1` or `-1`.",
    rm_special_gamma_sign,
    rm_special_gamma_sign_f32,
    ricemath_special::gamma_sign,
    x
);
f1!(
    "The digamma function `psi(x) = d ln Gamma(x) / dx`.",
    rm_special_digamma,
    rm_special_digamma_f32,
    ricemath_special::digamma,
    x
);
f1!(
    "The trigamma function `psi'(x)`, the derivative of `digamma`.",
    rm_special_trigamma,
    rm_special_trigamma_f32,
    ricemath_special::trigamma,
    x
);
f1!(
    "The error function `erf(x)`.",
    rm_special_erf,
    rm_special_erf_f32,
    ricemath_special::erf,
    x
);
f1!(
    "The complementary error function `erfc(x) = 1 - erf(x)`.",
    rm_special_erfc,
    rm_special_erfc_f32,
    ricemath_special::erfc,
    x
);
f1!(
    "The scaled complementary error function `erfcx(x) = exp(x^2) erfc(x)`.",
    rm_special_erfcx,
    rm_special_erfcx_f32,
    ricemath_special::erfcx,
    x
);
f1!(
    "The Dawson function `F(x) = exp(-x^2) * integral from 0 to x of exp(t^2) dt`.",
    rm_special_dawson,
    rm_special_dawson_f32,
    ricemath_special::dawson,
    x
);
f1!(
    "The inverse error function `erf_inv(p)`, the `x` with `erf(x) = p`.",
    rm_special_erf_inv,
    rm_special_erf_inv_f32,
    ricemath_special::erf_inv,
    p
);
f1!(
    "The inverse complementary error function `erfc_inv(q)`, the `x` with `erfc(x) = q`.",
    rm_special_erfc_inv,
    rm_special_erfc_inv_f32,
    ricemath_special::erfc_inv,
    q
);

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! compare {
        ($ty:ty, $export:ident, $core:ident, $arg:literal, $points:expr) => {{
            for x in $points {
                let mut out: $ty = 42.0;
                // SAFETY: out is aligned and writable for one value.
                let status = unsafe { $export(x, &raw mut out) };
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
            assert_eq!(unsafe { $export(0.5, core::ptr::null_mut()) }, 516);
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
                compare!($ty, $erf_inv, erf_inv, "p", [0.125, 0.5, 0.875]);
                compare!($ty, $erfc_inv, erfc_inv, "q", [0.25, 1.0, 1.75]);
                let gamma: unsafe extern "C" fn($ty, *mut $ty) -> i32 = $gamma;
                for (function, x, expected) in [
                    (gamma, <$ty>::NAN, 257),
                    ($erf_inv, <$ty>::NAN, 257),
                    ($gamma, -3.0, 2),
                    ($erf_inv, -1.0, 2),
                ] {
                    let mut out: $ty = 42.0;
                    // SAFETY: out is aligned and writable for one value.
                    assert_eq!(unsafe { function(x, &raw mut out) }, expected);
                    assert_eq!(out.to_bits(), <$ty>::to_bits(42.0));
                    assert_eq!(rm_special_error_kind(expected), expected & 255);
                }
            }
        };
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
            assert_eq!(
                unsafe { CStr::from_ptr(rm_special_error_kind_name(code)) },
                expected
            );
        }
        // SAFETY: the version is a static nul-terminated string.
        let version = unsafe { CStr::from_ptr(rm_special_version()) };
        assert_eq!(version.to_bytes(), ricemath_special::VERSION.as_bytes());
    }
}
