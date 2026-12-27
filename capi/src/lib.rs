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
f1!("The natural logarithm of the absolute value of the gamma function, `ln |Gamma(x)|`.", rm_special_ln_gamma, r
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 87194 bytes)
