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

mod bulk;
mod keep;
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

/// Like `function!`, for a core function with a leading `u32` order `n` and one real argument.
macro_rules! function_int {
    ($name:ident, $name_f32:ident, $core:path, n, $arg:ident) => {
        #[doc = concat!("Call the Rust function `", stringify!($name), "` in f64.")]
        #[pyfunction]
        #[pyo3(signature = (n, $arg))]
        fn $name(py: Python<'_>, n: u32, $arg: f64) -> PyResult<f64> {
            run(py, &["n", stringify!($arg)], move || $core(n, $arg))
        }

        #[doc = concat!("Call the Rust function `", stringify!($name), "` in f32.")]
        #[pyfunction]
        #[pyo3(signature = (n, $arg))]
        fn $name_f32(py: Python<'_>, n: u32, $arg: f32) -> PyResult<f32> {
            run(py, &["n", stringify!($arg)], move || $core(n, $arg))
        }
    };
}

/// Like `function!`, for a core crate that has one function for f64 and one for f32.
macro_rules! function_split {
    ($name:ident, $name_f32:ident, $core:path, $core32:path, $($arg:ident),+) => {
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
            run(py, &[$(stringify!($arg)),+], move || $core32($($arg),+))
        }
    };
}

/// Like `function_split!`, for a core function that gives a pair (value, sign).
macro_rules! function_pair3 {
    ($name:ident, $name_f32:ident, $core:path, $core32:path) => {
        #[doc = concat!("Call the Rust function `", stringify!($name), "` in f64: (ln|M|, sign).")]
        #[pyfunction]
        #[pyo3(signature = (a, b, x))]
        fn $name(py: Python<'_>, a: f64, b: f64, x: f64) -> PyResult<(f64, f64)> {
            run(py, &["a", "b", "x"], move || $core(a, b, x))
        }

        #[doc = concat!("Call the Rust function `", stringify!($name), "` in f32: (ln|M|, sign).")]
        #[pyfunction]
        #[pyo3(signature = (a, b, x))]
        fn $name_f32(py: Python<'_>, a: f32, b: f32, x: f32) -> PyResult<(f32, f32)> {
            run(py, &["a", "b", "x"], move || $core32(a, b, x))
        }
    };
}

/// Like `function!`, for a core function with one real argument and a pair result.
macro_rules! function_pair {
    ($name:ident, $name_f32:ident, $core:path, $arg:ident) => {
        #[doc = concat!("Call the Rust function `", stringify!($name), "` in f64; the result is a pair.")]
        #[pyfunction]
        #[pyo3(signature = ($arg))]
        fn $name(py: Python<'_>, $arg: f64) -> PyResult<(f64, f64)> {
            run(py, &[stringify!($arg)], move || $core($arg))
        }

        #[doc = concat!("Call the Rust function `", stringify!($name), "` in f32; the result is a pair.")]
        #[pyfunction]
        #[pyo3(signature = ($arg))]
        fn $name_f32(py: Python<'_>, $arg: f32) -> PyResult<(f32, f32)> {
            run(py, &[stringify!($arg)], move || $core($arg))
        }
    };
}

/// The public functions, grouped by the source module of the core crate.
mod functions {
    use super::{PyResult, Python, pyfunction, run};

    function_split!(
        hyp1f1,
        hyp1f1_f32,
        ricemath_special::hyp1f1::hyp1f1,
        ricemath_special::hyp1f1::hyp1f1_f32,
        a,
        b,
        x
    );
    function_split!(
        hyp1f1_regularized,
        hyp1f1_regularized_f32,
        ricemath_special::hyp1f1::hyp1f1_regularized,
        ricemath_special::hyp1f1::hyp1f1_regularized_f32,
        a,
        b,
        x
    );
    function_split!(
        hyperu,
        hyperu_f32,
        ricemath_special::hyp1f1::hyperu,
        ricemath_special::hyp1f1::hyperu_f32,
        a,
        b,
        x
    );
    function_pair3!(
        ln_hyp1f1,
        ln_hyp1f1_f32,
        ricemath_special::hyp1f1::ln_hyp1f1,
        ricemath_special::hyp1f1::ln_hyp1f1_f32
    );
    function!(
        hyp2f1,
        hyp2f1_f32,
        ricemath_special::hyp2f1::hyp2f1,
        a,
        b,
        c,
        x
    );
    function!(
        hyp2f1_regularized,
        hyp2f1_regularized_f32,
        ricemath_special::hyp2f1::hyp2f1_regularized,
        a,
        b,
        c,
        x
    );
    function!(
        polylog,
        polylog_f32,
        ricemath_special::polylog::polylog,
        s,
        x
    );
    function!(
        fermi_dirac,
        fermi_dirac_f32,
        ricemath_special::polylog::fermi_dirac,
        s,
        x
    );
    function!(
        fermi_dirac_minus_half,
        fermi_dirac_minus_half_f32,
        ricemath_special::polylog::fermi_dirac_minus_half,
        x
    );
    function!(
        fermi_dirac_half,
        fermi_dirac_half_f32,
        ricemath_special::polylog::fermi_dirac_half,
        x
    );
    function!(
        fermi_dirac_three_halves,
        fermi_dirac_three_halves_f32,
        ricemath_special::polylog::fermi_dirac_three_halves,
        x
    );
    function!(
        bose_einstein,
        bose_einstein_f32,
        ricemath_special::polylog::bose_einstein,
        s,
        x
    );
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

    // Added functions
    function!(
        beta_inc_c,
        beta_inc_c_f32,
        ricemath_special::incomplete_beta::beta_inc_c,
        a,
        b,
        x
    );
    function!(
        binomial,
        binomial_f32,
        ricemath_special::gamma_ratio::binomial,
        n,
        k
    );
    function!(
        binomial_cdf,
        binomial_cdf_f32,
        ricemath_special::incomplete_beta::binomial_cdf,
        k,
        n,
        p
    );
    function!(dilog, dilog_f32, ricemath_special::polygamma::dilog, x);
    function!(
        dirichlet_eta,
        dirichlet_eta_f32,
        ricemath_special::polygamma::dirichlet_eta,
        s
    );
    function!(
        expint_e1,
        expint_e1_f32,
        ricemath_special::incomplete_gamma::expint_e1,
        x
    );
    function_int!(
        expint_en,
        expint_en_f32,
        ricemath_special::incomplete_gamma::expint_en,
        n,
        x
    );
    function!(
        f_cdf,
        f_cdf_f32,
        ricemath_special::incomplete_beta::f_cdf,
        d1,
        d2,
        x
    );
    function!(
        f_sf,
        f_sf_f32,
        ricemath_special::incomplete_beta::f_sf,
        d1,
        d2,
        x
    );
    function!(
        hurwitz_zeta,
        hurwitz_zeta_f32,
        ricemath_special::polygamma::hurwitz_zeta,
        s,
        q
    );
    function!(
        ln_binomial,
        ln_binomial_f32,
        ricemath_special::gamma_ratio::ln_binomial,
        n,
        k
    );
    function!(ln_erfc, ln_erfc_f32, ricemath_special::erfcx::ln_erfc, x);
    function!(
        ln_normal_cdf,
        ln_normal_cdf_f32,
        ricemath_special::erfcx::ln_normal_cdf,
        x
    );
    function!(
        ln_normal_quantile,
        ln_normal_quantile_f32,
        ricemath_special::erf_inv::ln_normal_quantile,
        ln_p
    );
    function!(
        ln_pochhammer,
        ln_pochhammer_f32,
        ricemath_special::gamma_ratio::ln_pochhammer,
        x,
        n
    );
    function!(
        normal_cdf,
        normal_cdf_f32,
        ricemath_special::erfcx::normal_cdf,
        x
    );
    function!(
        normal_quantile,
        normal_quantile_f32,
        ricemath_special::erf_inv::normal_quantile,
        p
    );
    function!(
        normal_quantile_upper,
        normal_quantile_upper_f32,
        ricemath_special::erf_inv::normal_quantile_upper,
        q
    );
    function_int!(
        polygamma,
        polygamma_f32,
        ricemath_special::polygamma::polygamma,
        n,
        x
    );
    function!(
        student_t_cdf,
        student_t_cdf_f32,
        ricemath_special::incomplete_beta::student_t_cdf,
        df,
        t
    );
    function!(zeta, zeta_f32, ricemath_special::polygamma::zeta, s);
    function!(zetac, zetac_f32, ricemath_special::polygamma::zetac, s);

    // Fresnel, trigonometric and exponential integrals, Ei and li
    function!(
        fresnel_c,
        fresnel_c_f32,
        ricemath_special::fresnel::fresnel_c,
        x
    );
    function!(
        fresnel_s,
        fresnel_s_f32,
        ricemath_special::fresnel::fresnel_s,
        x
    );
    function!(
        fresnel_f,
        fresnel_f_f32,
        ricemath_special::fresnel::fresnel_f,
        x
    );
    function!(
        fresnel_g,
        fresnel_g_f32,
        ricemath_special::fresnel::fresnel_g,
        x
    );
    function!(
        sin_integral,
        sin_integral_f32,
        ricemath_special::trig_integrals::sin_integral,
        x
    );
    function!(
        sin_integral_si,
        sin_integral_si_f32,
        ricemath_special::trig_integrals::sin_integral_si,
        x
    );
    function!(
        cos_integral,
        cos_integral_f32,
        ricemath_special::trig_integrals::cos_integral,
        x
    );
    function!(
        cos_integral_cin,
        cos_integral_cin_f32,
        ricemath_special::trig_integrals::cos_integral_cin,
        x
    );
    function!(
        sinh_integral,
        sinh_integral_f32,
        ricemath_special::trig_integrals::sinh_integral,
        x
    );
    function!(
        cosh_integral,
        cosh_integral_f32,
        ricemath_special::trig_integrals::cosh_integral,
        x
    );
    function!(
        trig_integral_f,
        trig_integral_f_f32,
        ricemath_special::trig_integrals::trig_integral_f,
        x
    );
    function!(
        trig_integral_g,
        trig_integral_g_f32,
        ricemath_special::trig_integrals::trig_integral_g,
        x
    );
    function!(
        expint_ein,
        expint_ein_f32,
        ricemath_special::expint_ei::expint_ein,
        x
    );
    function!(
        expint_ei,
        expint_ei_f32,
        ricemath_special::expint_ei::expint_ei,
        x
    );
    function!(
        expint_ei_scaled,
        expint_ei_scaled_f32,
        ricemath_special::expint_ei::expint_ei_scaled,
        x
    );
    function!(
        log_integral,
        log_integral_f32,
        ricemath_special::expint_ei::log_integral,
        x
    );
    function!(
        log_integral_offset,
        log_integral_offset_f32,
        ricemath_special::expint_ei::log_integral_offset,
        x
    );
    function!(
        chi2_cdf,
        chi2_cdf_f32,
        ricemath_special::distributions::chi2_cdf,
        x,
        k
    );
    function!(
        chi2_sf,
        chi2_sf_f32,
        ricemath_special::distributions::chi2_sf,
        x,
        k
    );
    function!(
        chi_square_quantile,
        chi_square_quantile_f32,
        ricemath_special::distributions::chi_square_quantile,
        p,
        k
    );
    function!(
        chi_square_quantile_upper,
        chi_square_quantile_upper_f32,
        ricemath_special::distributions::chi_square_quantile_upper,
        q,
        k
    );
    function!(
        poisson_cdf,
        poisson_cdf_f32,
        ricemath_special::distributions::poisson_cdf,
        k,
        mean
    );
    function!(
        poisson_sf,
        poisson_sf_f32,
        ricemath_special::distributions::poisson_sf,
        k,
        mean
    );
    function!(
        student_t_sf,
        student_t_sf_f32,
        ricemath_special::distributions::student_t_sf,
        t,
        df
    );
    function!(
        student_t_ppf,
        student_t_ppf_f32,
        ricemath_special::distributions::student_t_ppf,
        p,
        df
    );
    function!(
        student_t_two_sided_quantile,
        student_t_two_sided_quantile_f32,
        ricemath_special::distributions::student_t_two_sided_quantile,
        confidence,
        df
    );
    function!(
        gamma_dist_cdf,
        gamma_dist_cdf_f32,
        ricemath_special::distributions::gamma_dist_cdf,
        x,
        shape,
        scale
    );
    function!(
        gamma_dist_sf,
        gamma_dist_sf_f32,
        ricemath_special::distributions::gamma_dist_sf,
        x,
        shape,
        scale
    );
    function!(
        gamma_dist_quantile,
        gamma_dist_quantile_f32,
        ricemath_special::distributions::gamma_dist_quantile,
        p,
        shape,
        scale
    );
    function!(
        f_quantile,
        f_quantile_f32,
        ricemath_special::distributions::f_quantile,
        p,
        d1,
        d2
    );
    function!(
        f_quantile_upper,
        f_quantile_upper_f32,
        ricemath_special::distributions::f_quantile_upper,
        q,
        d1,
        d2
    );
    function!(
        binomial_sf,
        binomial_sf_f32,
        ricemath_special::distributions::binomial_sf,
        k,
        n,
        p
    );
    function!(
        neg_binomial_cdf,
        neg_binomial_cdf_f32,
        ricemath_special::distributions::neg_binomial_cdf,
        k,
        r,
        p
    );
    function_pair!(fresnel, fresnel_f32, ricemath_special::fresnel::fresnel, x);
    function_pair!(
        sin_cos_integral,
        sin_cos_integral_f32,
        ricemath_special::trig_integrals::sin_cos_integral,
        x
    );

    /// Adds every function to the module, in the order of the ctypes table.
    pub(super) fn add(module: &pyo3::Bound<'_, pyo3::types::PyModule>) -> PyResult<()> {
        add_first(module)?;
        add_second(module)?;
        add_third(module)
    }

    macro_rules! add {
        ($module:ident; $($f:ident),+) => {
            $($module.add_function(pyo3::wrap_pyfunction!($f, $module)?)?;)+
        };
    }

    /// The Fresnel, trigonometric and exponential integral functions.
    fn add_third(module: &pyo3::Bound<'_, pyo3::types::PyModule>) -> PyResult<()> {
        use pyo3::types::PyModuleMethods;
        add!(
            module;
            fresnel_c,fresnel_c_f32,
            fresnel_s,fresnel_s_f32,
            fresnel_f,fresnel_f_f32,
            fresnel_g,fresnel_g_f32,
            sin_integral,sin_integral_f32,
            sin_integral_si,sin_integral_si_f32,
            cos_integral,cos_integral_f32,
            cos_integral_cin,cos_integral_cin_f32,
            sinh_integral,sinh_integral_f32,
            cosh_integral,cosh_integral_f32,
            trig_integral_f,trig_integral_f_f32,
            trig_integral_g,trig_integral_g_f32,
            expint_ein,expint_ein_f32,
            expint_ei,expint_ei_f32,
            expint_ei_scaled,expint_ei_scaled_f32,
            log_integral,log_integral_f32,
            log_integral_offset,log_integral_offset_f32,
            chi2_cdf,chi2_cdf_f32,
            chi2_sf,chi2_sf_f32,
            chi_square_quantile,chi_square_quantile_f32,
            chi_square_quantile_upper,chi_square_quantile_upper_f32,
            poisson_cdf,poisson_cdf_f32,
            poisson_sf,poisson_sf_f32,
            student_t_sf,student_t_sf_f32,
            student_t_ppf,student_t_ppf_f32,
            student_t_two_sided_quantile,student_t_two_sided_quantile_f32,
            gamma_dist_cdf,gamma_dist_cdf_f32,
            gamma_dist_sf,gamma_dist_sf_f32,
            gamma_dist_quantile,gamma_dist_quantile_f32,
            f_quantile,f_quantile_f32,
            f_quantile_upper,f_quantile_upper_f32,
            binomial_sf,binomial_sf_f32,
            neg_binomial_cdf,neg_binomial_cdf_f32,
            fresnel,fresnel_f32,
            sin_cos_integral,sin_cos_integral_f32
        );
        Ok(())
    }

    /// The first group of functions.
    fn add_first(module: &pyo3::Bound<'_, pyo3::types::PyModule>) -> PyResult<()> {
        use pyo3::types::PyModuleMethods;
        add!(
            module;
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

    /// The second group of functions.
    fn add_second(module: &pyo3::Bound<'_, pyo3::types::PyModule>) -> PyResult<()> {
        use pyo3::types::PyModuleMethods;
        add!(
            module;
            beta_inc_c,
            beta_inc_c_f32,
            binomial,
            binomial_f32,
            binomial_cdf,
            binomial_cdf_f32,
            dilog,
            dilog_f32,
            dirichlet_eta,
            dirichlet_eta_f32,
            expint_e1,
            expint_e1_f32,
            expint_en,
            expint_en_f32,
            f_cdf,
            f_cdf_f32,
            f_sf,
            f_sf_f32,
            hurwitz_zeta,
            hurwitz_zeta_f32,
            ln_binomial,
            ln_binomial_f32,
            ln_erfc,
            ln_erfc_f32,
            ln_normal_cdf,
            ln_normal_cdf_f32,
            ln_normal_quantile,
            ln_normal_quantile_f32,
            ln_pochhammer,
            ln_pochhammer_f32,
            normal_cdf,
            normal_cdf_f32,
            normal_quantile,
            normal_quantile_f32,
            normal_quantile_upper,
            normal_quantile_upper_f32,
            polygamma,
            polygamma_f32,
            student_t_cdf,
            student_t_cdf_f32,
            zeta,
            zeta_f32,
            zetac,
            zetac_f32,
            hyp1f1,
            hyp1f1_f32,
            hyp1f1_regularized,
            hyp1f1_regularized_f32,
            hyperu,
            hyperu_f32,
            ln_hyp1f1,
            ln_hyp1f1_f32,
            hyp2f1,
            hyp2f1_f32,
            hyp2f1_regularized,
            hyp2f1_regularized_f32,
            polylog,
            polylog_f32,
            fermi_dirac,
            fermi_dirac_f32,
            fermi_dirac_minus_half,
            fermi_dirac_minus_half_f32,
            fermi_dirac_half,
            fermi_dirac_half_f32,
            fermi_dirac_three_halves,
            fermi_dirac_three_halves_f32,
            bose_einstein,
            bose_einstein_f32
        );
        Ok(())
    }
}

/// The module `pyrmathspecial._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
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
    module.add_function(wrap_pyfunction!(bulk::bulk_call_batch, module)?)?;
    functions::add(module)?;
    Ok(())
}
