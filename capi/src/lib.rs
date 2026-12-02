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

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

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
            assert_eq!(
                unsafe { $export(0.5, core::ptr::null_mut(), core::ptr::null_mut()) },
                516
            );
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
                let gamma: unsafe extern "C" fn($ty, *mut $ty, *mut RmSpecialErrorDetail) -> i32 =
                    $gamma;
                for (function, x, expected) in [
                    (gamma, <$ty>::NAN, 257),
                    ($erf_inv, <$ty>::NAN, 257),
                    ($gamma, -3.0, 2),
                    ($erf_inv, -1.0, 2),
                ] {
                    let mut out: $ty = 42.0;
                    // SAFETY: out is aligned and writable for one value.
                    assert_eq!(
                        unsafe { function(x, &raw mut out, core::ptr::null_mut()) },
                        expected
                    );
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
        const A31: &str = "1234567890123456789012345678901";
        for (text, expected) in [
            (A31, A31),
            ("12345678901234567890123456789012", A31),
            ("1234567890123456789012345678901234567890", A31),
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
        const R127: &str = concat!(
            "1234567890123456789012345678901234567890",
            "1234567890123456789012345678901234567890",
            "1234567890123456789012345678901234567890",
            "1234567"
        );
        check_text(
            &Fault {
                code: 1,
                field: "",
                reason: concat!(
                    "1234567890123456789012345678901234567890",
                    "1234567890123456789012345678901234567890",
                    "1234567890123456789012345678901234567890",
                    "12345678"
                ),
            }
            .detail()
            .reason,
            R127,
        );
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
                // SAFETY: each thread owns its disjoint, aligned, writable outputs.
                let code = unsafe {
                    match case {
                        0 => rm_special_gamma(f64::NAN, &raw mut out, &raw mut detail),
                        1 => rm_special_erf_inv(f64::NAN, &raw mut out, &raw mut detail),
                        2 => rm_special_gamma(-3.0, &raw mut out, &raw mut detail),
                        _ => rm_special_gamma(5.0, core::ptr::null_mut(), &raw mut detail),
                    }
                };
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
