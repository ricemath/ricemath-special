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
                for (function, x, expected) in [
                    ($gamma as unsafe extern "C" fn($ty, *mut $ty) -> i32, <$ty>::NAN, 257),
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

    precision_tests!(f64_exports, f64, rm_special_gamma, rm_special_ln_gamma,
        rm_special_gamma_sign, rm_special_digamma, rm_special_trigamma,
        rm_special_erf, rm_special_erfc, rm_special_erfcx, rm_special_dawson,
        rm_special_erf_inv, rm_special_erfc_inv);
    precision_tests!(f32_exports, f32, rm_special_gamma_f32, rm_special_ln_gamma_f32,
        rm_special_gamma_sign_f32, rm_special_digamma_f32, rm_special_trigamma_f32,
        rm_special_erf_f32, rm_special_erfc_f32, rm_special_erfcx_f32, rm_special_dawson_f32,
        rm_special_erf_inv_f32, rm_special_erfc_inv_f32);

    #[test]
    fn error_mapping() {
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &["x"]), 3);
        let error = Error::InvalidInput { name: "zz", reason: "r" };
        assert_eq!(error_code(&error, &["x"]), 1);
        assert_eq!(error_code(&error, &["x", "zz", "out"]), 513);
        assert_eq!(rm_special_error_kind(513), 1);
        assert_eq!(rm_special_error_kind(516), 4);
    }

    #[test]
    fn static_texts_and_version() {
        for (code, expected) in (0..=6).zip([
            c"ok", c"invalid_input", c"no_value", c"no_convergence",
            c"null_pointer", c"panic", c"unknown_error",
        ]).chain([(99, c"unknown"), (355, c"unknown")]) {
            // SAFETY: the function returns a static nul-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_special_error_kind_name(code)) }, expected);
        }
        // SAFETY: the version is a static nul-terminated string.
        let version = unsafe { CStr::from_ptr(rm_special_version()) };
        assert_eq!(version.to_bytes(), ricemath_special::VERSION.as_bytes());
    }
}
