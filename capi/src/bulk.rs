//! C calls for a whole array: one call for every row of a table function.

#[cfg(feature = "std")]
use crate::RM_SPECIAL_PANIC;
use crate::{RM_SPECIAL_INVALID_INPUT, RM_SPECIAL_NULL_POINTER, RM_SPECIAL_OK};
use core::ffi::{c_char, c_int};
use ricemath_special::bulk;

/// Finds the id of a table function from its name (a NUL-terminated string).
///
/// Returns 0 and writes `*id` when the name is in the table. An unknown name, or a name that is
/// not UTF-8, returns 1 (invalid input) and writes nothing. A null pointer returns 4.
///
/// # Safety
/// `name` is null or points to a NUL-terminated string. `id` is null or aligned and writable
/// for one `i32`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_special_function_id(name: *const c_char, id: *mut i32) -> i32 {
    if name.is_null() || id.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    // SAFETY: name is nonnull and the caller guarantees a NUL-terminated string.
    let bytes = unsafe { core::ffi::CStr::from_ptr(name) }.to_bytes();
    let found = core::str::from_utf8(bytes)
        .ok()
        .and_then(bulk::function_id)
        .and_then(|k| i32::try_from(k).ok());
    match found {
        Some(k) => {
            // SAFETY: id is nonnull and the caller guarantees alignment and writability.
            unsafe { id.write(k) };
            RM_SPECIAL_OK
        }
        None => RM_SPECIAL_INVALID_INPUT,
    }
}

/// The number of functions in the table.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_function_count() -> i32 {
    i32::try_from(bulk::FUNCTION_COUNT).unwrap_or(i32::MAX)
}

/// The number of inputs of a table function, or -1 for an unknown id.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_function_arity(function: i32) -> i32 {
    usize::try_from(function)
        .ok()
        .and_then(bulk::function_info)
        .and_then(|f| i32::try_from(f.inputs.len()).ok())
        .unwrap_or(-1)
}

/// Copies the NUL-terminated name of a table function into `buffer` (`capacity` bytes).
///
/// Returns 0 on success, 1 for an unknown id or a buffer that is too small (nothing is
/// written), 4 for a null buffer.
///
/// # Safety
/// `buffer` is null or writable for `capacity` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_special_function_name(
    function: i32,
    buffer: *mut c_char,
    capacity: usize,
) -> i32 {
    if buffer.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    let Some(info) = usize::try_from(function).ok().and_then(bulk::function_info) else {
        return RM_SPECIAL_INVALID_INPUT;
    };
    let name = info.name.as_bytes();
    if name.len() >= capacity {
        return RM_SPECIAL_INVALID_INPUT;
    }
    // SAFETY: buffer is nonnull and the caller guarantees `capacity` writable bytes.
    let out = unsafe { core::slice::from_raw_parts_mut(buffer.cast::<u8>(), capacity) };
    for (slot, byte) in out.iter_mut().zip(name.iter().chain(core::iter::once(&0))) {
        *slot = *byte;
    }
    RM_SPECIAL_OK
}

fn run(function: usize, inputs: &[&[f64]], out: &mut [f64], status: &mut [i32]) -> i32 {
    #[cfg(feature = "std")]
    let mut call = || bulk::call_batch(function, inputs, &mut [&mut *out], status);
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)) else {
        return RM_SPECIAL_PANIC;
    };
    #[cfg(not(feature = "std"))]
    let result = bulk::call_batch(function, inputs, &mut [&mut *out], status);
    match result {
        Ok(()) => RM_SPECIAL_OK,
        Err(_) => RM_SPECIAL_INVALID_INPUT,
    }
}

/// Calls table function `function` for `rows` rows, in `f64`.
///
/// `inputs` is an array of `n_inputs` pointers, each to `rows` values. `outputs` is an array of
/// `n_outputs` (1) pointers, each to `rows` writable values. `row_status` has `rows` entries.
/// A bad row gets NaN and a status that is not 0 (1, 2 or 3, as `rm_special_error_kind`). An
/// error in the call itself returns 1 (unknown id, wrong column count) or 4 (null pointer)
/// before any value or status is written. Each value has the bits of the plain call.
///
/// # Safety
/// Every pointer in `inputs` is null-checked, and points to `rows` readable values. Every
/// pointer in `outputs` points to `rows` writable values, and `row_status` to `rows` writable
/// `i32`. The output and status ranges do not overlap the inputs or each other.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_special_call_batch(
    function: c_int,
    rows: usize,
    n_inputs: usize,
    inputs: *const *const f64,
    n_outputs: usize,
    outputs: *const *mut f64,
    row_status: *mut i32,
) -> i32 {
    let Some(info) = usize::try_from(function).ok().and_then(bulk::function_info) else {
        return RM_SPECIAL_INVALID_INPUT;
    };
    if n_inputs != info.inputs.len() || n_outputs != info.outputs.len() || n_outputs != 1 {
        return RM_SPECIAL_INVALID_INPUT;
    }
    if rows == 0 {
        return RM_SPECIAL_OK;
    }
    if inputs.is_null() || outputs.is_null() || row_status.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    // SAFETY: the pointer array is nonnull and the caller guarantees n_inputs entries.
    let input_ptrs = unsafe { core::slice::from_raw_parts(inputs, n_inputs) };
    // SAFETY: the pointer array is nonnull and the caller guarantees n_outputs entries.
    let output_ptrs = unsafe { core::slice::from_raw_parts(outputs, n_outputs) };
    let (Some(&out_ptr), Some(&first)) = (output_ptrs.first(), input_ptrs.first()) else {
        return RM_SPECIAL_INVALID_INPUT;
    };
    let second = input_ptrs.get(1).copied().unwrap_or(first);
    if out_ptr.is_null() || first.is_null() || second.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    // SAFETY: nonnull, and the caller guarantees `rows` readable values.
    let a = unsafe { core::slice::from_raw_parts(first, rows) };
    // SAFETY: nonnull, and the caller guarantees `rows` readable values.
    let b = unsafe { core::slice::from_raw_parts(second, rows) };
    // SAFETY: nonnull, and the caller guarantees `rows` writable values with no overlap.
    let out = unsafe { core::slice::from_raw_parts_mut(out_ptr, rows) };
    // SAFETY: nonnull, and the caller guarantees `rows` writable entries with no overlap.
    let status = unsafe { core::slice::from_raw_parts_mut(row_status, rows) };
    if n_inputs == 1 {
        run(info.id, &[a], out, status)
    } else {
        run(info.id, &[a, b], out, status)
    }
}
