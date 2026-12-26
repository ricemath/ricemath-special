// Copyright (c) 2026 Kevin J. Rice
//! The bulk call for objects with the buffer protocol: one call into the library for the whole
//! array, with the interpreter lock released during the call.

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// The C code for an error in the call itself (`RM_SPECIAL_INVALID_INPUT`).
const INVALID_INPUT: i32 = 1;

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
    let targets_len = outputs.len();
    let mut columns: Vec<Vec<f64>> = Vec::with_capacity(inputs.len());
    for object in &inputs {
        let buffer = PyBuffer::<f64>::get(object)?;
        if check(&buffer, false)? != rows {
            return Err(PyValueError::new_err("an input has the wrong length"));
        }
        columns.push(buffer.to_vec(py)?);
    }
    let mut targets = Vec::with_capacity(outputs.len());
    for object in &outputs {
        let buffer = PyBuffer::<f64>::get(object)?;
        if check(&buffer, true)? != rows {
            return Err(PyValueError::new_err("an output has the wrong length"));
        }
        targets.push(buffer);
    }
    let Ok(function) = usize::try_from(function) else {
        return Ok(INVALID_INPUT);
    };
    // The copies are plain Rust vectors, so the interpreter lock is released during the call.
    let (code, results, codes) = py.detach(move || {
        let mut results = vec![vec![f64::NAN; rows]; targets_len];
        let mut codes = vec![0_i32; rows];
        let ins: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
        let code = {
            let mut outs: Vec<&mut [f64]> = results.iter_mut().map(Vec::as_mut_slice).collect();
            match ricemath_special::bulk::call_batch(function, &ins, &mut outs, &mut codes) {
                Ok(()) => 0,
                Err(_) => INVALID_INPUT,
            }
        };
        (code, results, codes)
    });
    if code == 0 {
        for (target, values) in targets.iter().zip(&results) {
            target.copy_from_slice(py, values)?;
        }
        status.copy_from_slice(py, &codes)?;
    }
    Ok(code)
}
