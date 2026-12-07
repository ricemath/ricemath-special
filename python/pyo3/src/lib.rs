// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmspecial._native_pyo3`.
//!
//! This part holds the exception classes of the package and the mapping from a core
//! [`Error`] to them. The classes have the names, bases and fields of the classes in
//! `python/pyrmspecial/_errors.py`, and a core error raises the class that the ctypes layer
//! raises for the C status that `capi/` returns for the same error.

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_special::Error;

/// The import path of this module, written into `__module__` of each class.
const MODULE: &str = "pyrmspecial._native_pyo3";

/// C status kinds, as `capi/src/lib.rs` defines them (low byte of a status).
const INVALID_INPUT: i32 = 1;
const NO_VALUE: i32 = 2;
const NO_CONVERGENCE: i32 = 3;
const UNKNOWN_ERROR: i32 = 6;

/// The exception classes, made once per interpreter.
struct Classes {
    special: Py<PyType>,
    invalid_input: Py<PyType>,
    no_value: Py<PyType>,
    no_convergence: Py<PyType>,
}

static CLASSES: PyOnceLock<Classes> = PyOnceLock::new();

/// Makes one class with `type(name, bases, namespace)`, so it can have two bases.
fn make_class(
    py: Python<'_>,
    name: &str,
    doc: &str,
    bases: &Bound<'_, PyTuple>,
) -> PyResult<Py<PyType>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__module__", MODULE)?;
    let class = py.get_type::<PyType>().call1((name, bases, namespace))?;
    Ok(class.cast_into::<PyType>()?.unbind())
}

/// Returns the classes, made on first use.
fn classes(py: Python<'_>) -> PyResult<&'static Classes> {
    CLASSES.get_or_try_init(py, || {
        let special = make_class(
            py,
            "SpecialError",
            "A C error code and the detail of the failed call.",
            &PyTuple::new(py, [py.get_type::<PyException>()])?,
        )?;
        let child = |name: &str, doc: &str, other: Bound<'_, PyType>| {
            let bases = PyTuple::new(py, [special.bind(py).clone(), other])?;
            make_class(py, name, doc, &bases)
        };
        Ok::<_, PyErr>(Classes {
            invalid_input: child(
                "InvalidInputError",
                "An argument is nonfinite or outside the domain.",
                py.get_type::<PyValueError>(),
            )?,
            no_value: child(
                "NoValueError",
                "The function has no finite value.",
                py.get_type::<PyArithmeticError>(),
            )?,
            no_convergence: child(
                "NoConvergenceError",
                "The method exhausted its iteration limit.",
                py.get_type::<PyArithmeticError>(),
            )?,
            special,
        })
    })
}

/// The name of a status kind, as `rm_special_error_kind_name` gives it.
fn kind_name(kind: i32) -> &'static str {
    match kind {
        0 => "ok",
        INVALID_INPUT => "invalid_input",
        NO_VALUE => "no_value",
        NO_CONVERGENCE => "no_convergence",
        4 => "null_pointer",
        5 => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The C status of a core error, as `error_code` of `capi/` computes it: the kind in the low
/// byte, and for an invalid input the 1-based position of the argument times 256.
fn status(e: &Error, inputs: &[&str]) -> i32 {
    let kind = match e {
        Error::InvalidInput { .. } => INVALID_INPUT,
        Error::NoValue { .. } => NO_VALUE,
        Error::NoConvergence { .. } => NO_CONVERGENCE,
        _ => UNKNOWN_ERROR,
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

/// Builds the exception for a C status, as `check` of `pyrmspecial._errors` does: the class
/// comes from the kind, with `SpecialError` as the fallback for every other kind.
fn build_status_error(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyResult<PyErr> {
    let all = classes(py)?;
    let kind = code & 255;
    let class = match kind {
        INVALID_INPUT => &all.invalid_input,
        NO_VALUE => &all.no_value,
        NO_CONVERGENCE => &all.no_convergence,
        _ => &all.special,
    };
    let name = kind_name(kind);
    let error = class
        .bind(py)
        .call1((format!("{name}: {field}: {reason}"),))?;
    error.setattr("code", code)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", name)?;
    error.setattr("position", (code >> 8) - 1)?;
    error.setattr("name", field)?;
    error.setattr("reason", reason)?;
    Ok(PyErr::from_value(error))
}

/// The exception for a C status with its field and reason.
fn status_error(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyErr {
    build_status_error(py, code, field, reason).unwrap_or_else(|failure| failure)
}

/// The exception for a core error of a function with the argument names `inputs`.
fn to_pyerr(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    status_error(py, status(e, inputs), field, reason)
}

/// Raises the exception for a C status (test hook of the status mapping).
#[pyfunction]
#[pyo3(name = "_raise_status")]
fn py_raise_status(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyResult<()> {
    Err(status_error(py, code, field, reason))
}

/// Raises the exception for one core error (test hook of the error mapping).
///
/// `kind` is `invalid_input`, `no_value` or `no_convergence`; the error is made for a
/// function with the arguments `a` and `x`, and an invalid input names `x`.
#[pyfunction]
#[pyo3(name = "_raise_error")]
fn py_raise_error(py: Python<'_>, kind: &str) -> PyResult<()> {
    let error = match kind {
        "invalid_input" => Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        },
        "no_value" => Error::NoValue {
            reason: "pole of the function",
        },
        "no_convergence" => Error::NoConvergence {
            reason: "series step limit",
        },
        _ => return Err(PyValueError::new_err(format!("unknown kind {kind}"))),
    };
    Err(to_pyerr(py, &error, &["a", "x"]))
}

/// Calls the core `gamma` and maps its error (test hook of the error mapping on a real call).
#[pyfunction]
#[pyo3(name = "_gamma")]
fn py_gamma(py: Python<'_>, x: f64) -> PyResult<f64> {
    ricemath_special::gamma::gamma(x).map_err(|e| to_pyerr(py, &e, &["x"]))
}

/// The module `pyrmspecial._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let all = classes(py)?;
    module.add("SpecialError", all.special.bind(py))?;
    module.add("InvalidInputError", all.invalid_input.bind(py))?;
    module.add("NoValueError", all.no_value.bind(py))?;
    module.add("NoConvergenceError", all.no_convergence.bind(py))?;
    module.add_function(wrap_pyfunction!(py_raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(py_raise_error, module)?)?;
    module.add_function(wrap_pyfunction!(py_gamma, module)?)?;
    Ok(())
}
