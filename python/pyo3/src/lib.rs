// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmathspecial._native_pyo3`.
//!
//! This part holds the exception classes of the package and the mapping from a core
//! [`Error`] to them. The classes have the names, bases and fields of the classes in
//! `python/pyrmathspecial/_errors.py`, and a core error raises the class that the ctypes layer
//! raises for the C status that `capi/` returns for the same error.

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_special::Error;

/// The import path of this module, written into `__module__` of each class.
const MODULE: &str = "pyrmathspecial._native_pyo3";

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

/// Builds the exception for a C status, as `check` of `pyrmathspecial._errors` does: the class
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

/// Runs one core call with the GIL released and maps its outcome as `capi/` does.
///
/// A panic becomes the C `panic` status with the reason of `call` in `capi/src/lib.rs`, and a
/// core error becomes the class of its C status; `inputs` are the argument names in order.
fn run<T: Send>(
    py: Python<'_>,
    inputs: &[&str],
    f: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<T> {
    let outcome = py.detach(|| std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)));
    match outcome {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(e)) => Err(to_pyerr(py, &e, inputs)),
        Err(_) => Err(status_error(
            py,
            PANIC,
            "",
            "the library had an internal error",
        )),
    }
}

/// C status kind of a caught panic (`capi/src/lib.rs`).
const PANIC: i32 = 5;

/// Defines the f64 and f32 forms of one function of the ctypes table in
/// `python/pyrmathspecial/_functions.py`, with the same Python names and parameter names.
macro_rules! function {
    ($name:ident, $name_f32:ident, $core:path, $($arg:ident),+) => {
        #[doc = concat!("Call the Rust function `", stringify!($name), "` in f64.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        fn $name(py: Python<'_>, $($arg: f64),+) -> PyResult<f64> {
            run(py, &[$(stringify!($arg)),+], move || $core($($arg),+))
        }

        #[doc = concat!("Call the Rust function `", stringify!($name), "` in f32.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        fn $name_f32(py: Python<'_>, $($arg: f32),+) -> PyResult<f32> {
            run(py, &[$(stringify!($arg)),+], move || $core($($arg),+))
        }
    };
}

/// The public functions, grouped by the source module of the core crate.
mod functions {
    use super::{PyResult, Python, pyfunction, run};

    // gamma, ln_gamma, digamma
    function!(gamma, gamma_f32, ricemath_special::gamma, x);
    function!(ln_gamma, ln_gamma_f32, ricemath_special::ln_gamma, x);
    function!(gamma_sign, gamma_sign_f32, ricemath_special::gamma_sign, x);
    function!(digamma, digamma_f32, ricemath_special::digamma, x);
    function!(trigamma, trigamma_f32, ricemath_special::trigamma, x);
    // erf, erfcx, erf_inv
    function!(erf, erf_f32, ricemath_special::erf, x);
    function!(erfc, erfc_f32, ricemath_special::erfc, x);
    function!(erfcx, erfcx_f32, ricemath_special::erfcx, x);
    function!(dawson, dawson_f32, ricemath_special::dawson, x);
    function!(erf_inv, erf_inv_f32, ricemath_special::erf_inv, p);
    function!(erfc_inv, erfc_inv_f32, ricemath_special::erfc_inv, q);
    // beta, gamma_ratio
    function!(beta, beta_f32, ricemath_special::beta, a, b);
    function!(ln_beta, ln_beta_f32, ricemath_special::ln_beta, a, b);
    function!(
        gamma_ratio,
        gamma_ratio_f32,
        ricemath_special::gamma_ratio,
        a,
        b
    );
    function!(
        pochhammer,
        pochhammer_f32,
        ricemath_special::pochhammer,
        x,
        n
    );
    // incomplete gamma
    function!(gamma_p, gamma_p_f32, ricemath_special::gamma_p, a, x);
    function!(gamma_q, gamma_q_f32, ricemath_special::gamma_q, a, x);
    function!(
        gamma_p_inv,
        gamma_p_inv_f32,
        ricemath_special::gamma_p_inv,
        a,
        p
    );
    function!(
        gamma_q_inv,
        gamma_q_inv_f32,
        ricemath_special::gamma_q_inv,
        a,
        q
    );
    // incomplete beta
    function!(beta_inc, beta_inc_f32, ricemath_special::beta_inc, a, b, x);
    function!(
        beta_inc_inv,
        beta_inc_inv_f32,
        ricemath_special::beta_inc_inv,
        a,
        b,
        p
    );

    // Struve functions
    function!(
        struve_h0,
        struve_h0_f32,
        ricemath_special::struve::struve_h0,
        x
    );
    function!(
        struve_h1,
        struve_h1_f32,
        ricemath_special::struve::struve_h1,
        x
    );
    function!(
        struve_l0,
        struve_l0_f32,
        ricemath_special::struve::struve_l0,
        x
    );
    function!(
        struve_l1,
        struve_l1_f32,
        ricemath_special::struve::struve_l1,
        x
    );

    /// Adds every function to the module, in the order of the ctypes table.
    pub(super) fn add(module: &pyo3::Bound<'_, pyo3::types::PyModule>) -> PyResult<()> {
        use pyo3::types::PyModuleMethods;
        macro_rules! add {
            ($($f:ident),+) => {
                $(module.add_function(pyo3::wrap_pyfunction!($f, module)?)?;)+
            };
        }
        add!(
            gamma,
            gamma_f32,
            ln_gamma,
            ln_gamma_f32,
            gamma_sign,
            gamma_sign_f32,
            digamma,
            digamma_f32,
            trigamma,
            trigamma_f32,
            erf,
            erf_f32,
            erfc,
            erfc_f32,
            erfcx,
            erfcx_f32,
            dawson,
            dawson_f32,
            erf_inv,
            erf_inv_f32,
            erfc_inv,
            erfc_inv_f32,
            beta,
            beta_f32,
            ln_beta,
            ln_beta_f32,
            gamma_ratio,
            gamma_ratio_f32,
            pochhammer,
            pochhammer_f32,
            gamma_p,
            gamma_p_f32,
            gamma_q,
            gamma_q_f32,
            gamma_p_inv,
            gamma_p_inv_f32,
            gamma_q_inv,
            gamma_q_inv_f32,
            beta_inc,
            beta_inc_f32,
            beta_inc_inv,
            beta_inc_inv_f32,
            struve_h0,
            struve_h0_f32,
            struve_h1,
            struve_h1_f32,
            struve_l0,
            struve_l0_f32,
            struve_l1,
            struve_l1_f32
        );
        Ok(())
    }
}

/// The module `pyrmathspecial._native_pyo3`.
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
    functions::add(module)?;
    Ok(())
}
