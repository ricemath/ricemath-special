//! The C exports of the stable helpers replay the reference files of tests/data with the tolerance of tests/stable.rs.
//! Each row of tests/data/stable.dat (f64) and `stable_f32.dat` (f32) is read in place.

use core::ptr::{null, null_mut};
use ricemath_special_capi as c;

type TestResult = Result<(), Box<dyn core::error::Error>>;

/// Calls one export with a writable output and no detail record; gives the code and the output.
macro_rules! run {
    ($t:ty, |$o:ident| $call:expr) => {{
        let mut out: $t = 0.0;
        let $o = &raw mut out;
        // SAFETY: `out` is a live writable output and the detail pointer is null.
        let code = unsafe { $call };
        (code, f64::from(out))
    }};
}

fn call_f64(name: &str, a: &[f64]) -> Result<(i32, f64), String> {
    let len = u64::try_from(a.len()).unwrap_or(0);
    let x0 = a.first().copied().unwrap_or_default();
    let x1 = a.get(1).copied().unwrap_or_default();
    let x2 = a.get(2).copied().unwrap_or_default();
    Ok(match name {
        "log1pexp" => run!(f64, |o| c::rm_special_log1pexp(x0, o, null_mut())),
        "log1mexp" => run!(f64, |o| c::rm_special_log1mexp(x0, o, null_mut())),
        "logit" => run!(f64, |o| c::rm_special_logit(x0, o, null_mut())),
        "expit" => run!(f64, |o| c::rm_special_expit(x0, o, null_mut())),
        "log_expit" => run!(f64, |o| c::rm_special_log_expit(x0, o, null_mut())),
        "entr" => run!(f64, |o| c::rm_special_entr(x0, o, null_mut())),
        "sinc" => run!(f64, |o| c::rm_special_sinc(x0, o, null_mut())),
        "sinc_pi" => run!(f64, |o| c::rm_special_sinc_pi(x0, o, null_mut())),
        "cosm1" => run!(f64, |o| c::rm_special_cosm1(x0, o, null_mut())),
        "exprel" => run!(f64, |o| c::rm_special_exprel(x0, o, null_mut())),
        "sqrt1pm1" => run!(f64, |o| c::rm_special_sqrt1pm1(x0, o, null_mut())),
        "log1pmx" => run!(f64, |o| c::rm_special_log1pmx(x0, o, null_mut())),
        "logaddexp" => run!(f64, |o| c::rm_special_logaddexp(x0, x1, o, null_mut())),
        "logsubexp" => run!(f64, |o| c::rm_special_logsubexp(x0, x1, o, null_mut())),
        "xlogy" => run!(f64, |o| c::rm_special_xlogy(x0, x1, o, null_mut())),
        "xlog1py" => run!(f64, |o| c::rm_special_xlog1py(x0, x1, o, null_mut())),
        "rel_entr" => run!(f64, |o| c::rm_special_rel_entr(x0, x1, o, null_mut())),
        "powm1" => run!(f64, |o| c::rm_special_powm1(x0, x1, o, null_mut())),
        "hypot3" => run!(f64, |o| c::rm_special_hypot3(x0, x1, x2, o, null_mut())),
        "logsumexp" => run!(f64, |o| c::rm_special_logsumexp(
            a.as_ptr(),
            len,
            o,
            null_mut()
        )),
        _ => return Err(format!("unknown function {name}")),
    })
}

fn call_f32(name: &str, a: &[f32]) -> Result<(i32, f64), String> {
    let len = u64::try_from(a.len()).unwrap_or(0);
    let x0 = a.first().copied().unwrap_or_default();
    let x1 = a.get(1).copied().unwrap_or_default();
    let x2 = a.get(2).copied().unwrap_or_default();
    Ok(match name {
        "log1pexp" => run!(f32, |o| c::rm_special_log1pexp_f32(x0, o, null_mut())),
        "log1mexp" => run!(f32, |o| c::rm_special_log1mexp_f32(x0, o, null_mut())),
        "logit" => run!(f32, |o| c::rm_special_logit_f32(x0, o, null_mut())),
        "expit" => run!(f32, |o| c::rm_special_expit_f32(x0, o, null_mut())),
        "log_expit" => run!(f32, |o| c::rm_special_log_expit_f32(x0, o, null_mut())),
        "entr" => run!(f32, |o| c::rm_special_entr_f32(x0, o, null_mut())),
        "sinc" => run!(f32, |o| c::rm_special_sinc_f32(x0, o, null_mut())),
        "sinc_pi" => run!(f32, |o| c::rm_special_sinc_pi_f32(x0, o, null_mut())),
        "cosm1" => run!(f32, |o| c::rm_special_cosm1_f32(x0, o, null_mut())),
        "exprel" => run!(f32, |o| c::rm_special_exprel_f32(x0, o, null_mut())),
        "sqrt1pm1" => run!(f32, |o| c::rm_special_sqrt1pm1_f32(x0, o, null_mut())),
        "log1pmx" => run!(f32, |o| c::rm_special_log1pmx_f32(x0, o, null_mut())),
        "logaddexp" => run!(f32, |o| c::rm_special_logaddexp_f32(x0, x1, o, null_mut())),
        "logsubexp" => run!(f32, |o| c::rm_special_logsubexp_f32(x0, x1, o, null_mut())),
        "xlogy" => run!(f32, |o| c::rm_special_xlogy_f32(x0, x1, o, null_mut())),
        "xlog1py" => run!(f32, |o| c::rm_special_xlog1py_f32(x0, x1, o, null_mut())),
        "rel_entr" => run!(f32, |o| c::rm_special_rel_entr_f32(x0, x1, o, null_mut())),
        "powm1" => run!(f32, |o| c::rm_special_powm1_f32(x0, x1, o, null_mut())),
        "hypot3" => run!(f32, |o| c::rm_special_hypot3_f32(x0, x1, x2, o, null_mut())),
        "logsumexp" => run!(f32, |o| c::rm_special_logsumexp_f32(
            a.as_ptr(),
            len,
            o,
            null_mut()
        )),
        _ => return Err(format!("unknown function {name}")),
    })
}

fn check_row(line: &str, eps: f64, min_positive: f64, single: bool) -> TestResult {
    let f: Vec<&str> = line.split('\t').collect();
    let name = f.first().copied().ok_or("no name")?;
    let arg_text = f.get(1).copied().ok_or("no args")?;
    let want_text = f.get(2).copied().ok_or("no result")?;
    let args: Vec<f64> = arg_text
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let (code, y) = if single {
        let a32: Vec<f32> = arg_text
            .split(',')
            .map(str::parse)
            .collect::<Result<_, _>>()?;
        call_f32(name, &a32)?
    } else {
        call_f64(name, &args)?
    };
    if want_text == "ERR" {
        assert_eq!(
            c::rm_special_error_kind(code),
            c::RM_SPECIAL_INVALID_INPUT,
            "want error: {line}"
        );
        return Ok(());
    }
    assert_eq!(code, 0, "{line}");
    let want: f64 = want_text.parse()?;
    if want.is_nan() {
        assert!(y.is_nan(), "{line}");
    } else if !want.is_finite() || y.is_infinite() {
        assert!(y.to_bits() == want.to_bits(), "{line}");
    } else {
        let scale = match name {
            "logsumexp" | "logaddexp" | "logsubexp" => {
                args.iter().map(|v| v.abs()).fold(0.0, f64::max)
            }
            _ => 0.0,
        };
        // f32 rows hold the inputs already rounded to f32 in the file; the same tolerance as tests/stable.rs.
        let bound = 2.0 * eps * want.abs() + min_positive * eps + eps * scale;
        assert!((y - want).abs() <= bound, "{line}: got {y:e}");
    }
    Ok(())
}

fn replay(
    data: &str,
    eps: f64,
    min_positive: f64,
    single: bool,
) -> Result<usize, Box<dyn core::error::Error>> {
    let mut rows = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        check_row(line, eps, min_positive, single)?;
        rows += 1;
    }
    Ok(rows)
}

#[test]
fn c_exports_replay_f64_reference_file() -> TestResult {
    let rows = replay(
        include_str!("../../tests/data/stable.dat"),
        f64::EPSILON,
        f64::MIN_POSITIVE,
        false,
    )?;
    assert!(rows >= 3000);
    Ok(())
}

#[test]
fn c_exports_replay_f32_reference_file() -> TestResult {
    let eps = f64::from(f32::EPSILON);
    let rows = replay(
        include_str!("../../tests/data/stable_f32.dat"),
        eps,
        f64::from(f32::MIN_POSITIVE),
        true,
    )?;
    assert!(rows >= 2000);
    Ok(())
}

#[test]
fn invalid_input_gives_code_and_detail_and_leaves_out_alone() {
    let mut out = 7.0_f64;
    // SAFETY: the record holds plain integers and floats; all-zero bytes are a valid value.
    let mut detail: c::RmSpecialErrorDetail = unsafe { core::mem::zeroed() };
    // SAFETY: `out` and `detail` are live writable values.
    let code = unsafe { c::rm_special_logit(2.0, &raw mut out, &raw mut detail) };
    assert_eq!(c::rm_special_error_kind(code), c::RM_SPECIAL_INVALID_INPUT);
    assert_eq!(detail.code, code);
    assert_eq!(out.to_bits(), 7.0_f64.to_bits());
    // SAFETY: a null output is the case under test; the export must return a code.
    let code = unsafe { c::rm_special_logit(0.5, null_mut(), null_mut()) };
    assert_eq!(c::rm_special_error_kind(code), c::RM_SPECIAL_NULL_POINTER);
}

#[test]
fn logsumexp_takes_pointer_and_length_and_weighted_gives_sign() {
    let xs = [0.0_f64, 0.0];
    let w = [1.0_f64, -3.0];
    let mut out = 0.0_f64;
    let mut sign = 0.0_f64;
    // SAFETY: `xs` holds 2 values and `out` is writable.
    let code = unsafe { c::rm_special_logsumexp(xs.as_ptr(), 2, &raw mut out, null_mut()) };
    assert_eq!(code, 0);
    assert!((out - core::f64::consts::LN_2).abs() < 1e-15);
    // SAFETY: `xs` and `w` hold 2 values each; `out` and `sign` are writable.
    let code = unsafe {
        c::rm_special_logsumexp_weighted(
            xs.as_ptr(),
            w.as_ptr(),
            2,
            &raw mut out,
            &raw mut sign,
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert!((out - 2.0_f64.ln()).abs() < 1e-15);
    assert_eq!(sign.to_bits(), (-1.0_f64).to_bits());
    // SAFETY: a null input pointer is the case under test; the export must return a code.
    let code = unsafe { c::rm_special_logsumexp(null(), 3, &raw mut out, null_mut()) };
    assert_ne!(code, 0);
}
