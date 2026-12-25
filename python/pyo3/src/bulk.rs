// Copyright (c) 2026 Kevin J. Rice
//! The bulk call for objects with the buffer protocol: one call into the library for the whole
//! array, with the interpreter lock released during the call.

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// Checks one buffer: C-contiguous, and writable when `write` is set. Returns its length.
fn check<T: pyo3::buffer::Element>(buffer: &PyBuffer<T>, write: bool) -> PyResult<usize> {
    if !buffer.is_c_contiguous() {
        return Err(PyValueError::new_err("a buffer is not C-contiguous"));
    }
    if write && buffer.readonly() {
        return Err(PyValueError::new_err("an output buffer is read-only"));
    }
    Ok(buffer.item_count())
}

/// Calls table function `function` (an id) for every row. Returns the C code: 0 when the call
/// ran (each row has its own status), or a nonzero code for an error in the call itself, found
/// before any value is written.
#[pyfunction]
#[pyo3(name = "bulk_call_batch")]
pub(crate) fn bulk_call_batch(
    py: Python<'_>,
    function: i32,
    inputs: &Bound<'_, PyAny>,
    outputs: &Bound<'_, PyAny>,
    row_status: &Bound<'_, PyAny>,
) -> PyResult<i32> {
    let inputs = inputs.try_iter()?.collect::<PyResult<Vec<_>>>()?;
    let outputs = outputs.try_iter()?.collect::<PyResult<Vec<_>>>()?;
    let status = PyBuffer::<i32>::get(row_status)?;
    let rows = check(&status, true)?;
    let mut input_addresses = Vec::with_capacity(inputs.len());
    let mut input_buffers = Vec::with_capacity(inputs.len());
    for object in &inputs {
        let buffer = PyBuffer::<f64>::get(object)?;
        if check(&buffer, false)? != rows {
            return Err(PyValueError::new_err("an input has the wrong length"));
        }
        input_addresses.push(buffer.buf_ptr() as usize);
        input_buffers.push(buffer);
    }
    let mut output_addresses = Vec::with_capacity(outputs.len());
    let mut output_buffers = Vec::with_capacity(outputs.len());
    for object in &outputs {
        let buffer = PyBuffer::<f64>::get(object)?;
        if check(&buffer, true)? != rows {
            return Err(PyValueError::new_err("an output has the wrong length"));
        }
        output_addresses.push(buffer.buf_ptr() as usize);
        output_buffers.push(buffer);
    }
    let status_address = status.buf_ptr() as usize;
    // The buffers stay alive (held in the vectors) while the lock is released.
    let code = py.detach(move || {
        let ins: Vec<*const f64> = input_addresses.iter().map(|&a| a as *const f64).collect();
        let outs: Vec<*mut f64> = output_addresses.iter().map(|&a| a as *mut f64).collect();
        // SAFETY: each pointer is from a checked C-contiguous buffer of `rows` values (f64 or
        // i32); the output buffers are writable and the output and status buffers are not
        // the same objects as inputs unless the caller passes the same buffer twice.
        let code = unsafe {
            ricemath_special_capi::rm_special_call_batch(
                function,
                rows,
                ins.len(),
                ins.as_ptr(),
                outs.len(),
                outs.as_ptr(),
                status_address as *mut i32,
            )
        };
        drop((input_buffers, output_buffers));
        code
    });
    drop(status);
    Ok(code)
}
