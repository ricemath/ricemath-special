//! Replay both value fixtures through the C boundary and compare with the Rust core.

use core::ptr;
use ricemath_special::{Error, Float};
use ricemath_special_capi::{self as capi, RmSpecialErrorDetail, error_code, fault_of};
use std::{collections::BTreeMap, io::Write, time::Instant};

type TestResult = Result<(), Box<dyn core::error::Error>>;

trait Bits: Float {
    fn bits(self) -> u64;
}

impl Bits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}

impl Bits for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}

fn detail(value: i32) -> RmSpecialErrorDetail {
    RmSpecialErrorDetail {
        code: value,
        set: u32::try_from(value).unwrap_or_default(),
        expected: u64::try_from(value).unwrap_or_default(),
        found: u64::try_from(value).unwrap_or_default(),
        index: u64::try_from(value).unwrap_or_default(),
        expected_value: f64::from(value),
        found_value: f64::from(value),
        field: [core::ffi::c_char::try_from(value).unwrap_or_default(); 32],
        reason: [core::ffi::c_char::try_from(value).unwrap_or_default(); 128],
    }
}

fn compare<T: Bits>(
    result: Result<T, Error>,
    names: &[&str],
    fixture_error: &str,
    mut call: impl FnMut(*mut T, *mut RmSpecialErrorDetail) -> i32,
) -> (i32, Vec<String>) {
    let marker = T::from_f64(42.0);
    let mut out = marker;
    let mut got_detail = detail(7);
    let code = call(&raw mut out, &raw mut got_detail);
    let mut failures = Vec::new();
    let (expected_code, expected_out, expected_detail) = match result {
        Ok(value) => (0, value, detail(0)),
        Err(ref error) => (
            error_code(error, names),
            marker,
            fault_of(error, names).detail(),
        ),
    };
    if code != expected_code {
        failures.push(format!("status {code}, core {expected_code}"));
    }
    if out.bits() != expected_out.bits() {
        failures.push(format!(
            "output bits {:x}, expected {:x}",
            out.bits(),
            expected_out.bits()
        ));
    }
    if got_detail != expected_detail
        || got_detail.expected_value.to_bits() != expected_detail.expected_value.to_bits()
        || got_detail.found_value.to_bits() != expected_detail.found_value.to_bits()
    {
        failures.push(format!(
            "detail {got_detail:?}, expected {expected_detail:?}"
        ));
    }
    let fixture_matches = match fixture_error {
        "-" => code == 0,
        "NoValue" => code == 2,
        other => other.strip_prefix("InvalidInput:").is_some_and(|name| {
            code & 255 == 1
                && names
                    .iter()
                    .position(|input| *input == name)
                    .and_then(|position| i32::try_from(position).ok())
                    == Some((code >> 8) - 1)
        }),
    };
    if !fixture_matches {
        failures.push(format!("fixture error {fixture_error}, status {code}"));
    }
    if result.is_err() {
        out = marker;
        let null_code = call(&raw mut out, ptr::null_mut());
        if null_code != expected_code || out.bits() != marker.bits() {
            failures.push(format!(
                "null detail: status {null_code}, output bits {:x}",
                out.bits()
            ));
        }
    }
    (expected_code, failures)
}

macro_rules! dispatch {
    ($name:ident, $ty:ty, $( $core:ident => $export:ident ($($arg:ident),+) );+ $(;)?) => {
        fn $name(function: &str, args: &[$ty], error: &str) -> (i32, Vec<String>) {
            match (function, args) {
                $((stringify!($core), [$($arg),+]) => compare(
                    ricemath_special::$core($(*$arg),+),
                    &[$(stringify!($arg)),+],
                    error,
                    |out, detail| {
                        // SAFETY: compare supplies disjoint, aligned, writable outputs or null detail.
                        unsafe { capi::$export($(*$arg,)+ out, detail) }
                    },
                ),)+
                _ => (-1, vec![format!("unknown function or arity: {function}({args:?})")]),
            }
        }
    };
}

macro_rules! functions {
    ($( $core:ident => $f64:ident, $f32:ident ($($arg:ident),+) );+ $(;)?) => {
        const FUNCTIONS: &[&str] = &[$(stringify!($core)),+];
        dispatch!(dispatch_f64, f64, $($core => $f64($($arg),+));+);
        dispatch!(dispatch_f32, f32, $($core => $f32($($arg),+));+);
        input_checks!(inputs_f64, f64, $($core => $f64($($arg),+));+);
        input_checks!(inputs_f32, f32, $($core => $f32($($arg),+));+);
    };
}

fn valid_input(function: &str, argument: &str) -> f64 {
    match argument {
        "a" => 2.5,
        "b" => 3.5,
        "n" => 2.0,
        "p" | "q" if function.ends_with("_inv") && function.starts_with("gamma_") => 0.25,
        "p" if function == "beta_inc_inv" => 0.25,
        "p" | "q" => 0.5,
        "x" if function == "beta_inc" => 0.5,
        _ => 1.5,
    }
}

fn check_error_call<T: Bits>(
    context: &str,
    expected: RmSpecialErrorDetail,
    null_out: bool,
    call: impl Fn(*mut T, *mut RmSpecialErrorDetail) -> i32,
) -> usize {
    let marker = T::from_f64(42.0);
    for with_detail in [true, false] {
        let mut out = marker;
        let mut got = detail(7);
        let output = if null_out {
            ptr::null_mut()
        } else {
            &raw mut out
        };
        let pointer = if with_detail {
            &raw mut got
        } else {
            ptr::null_mut()
        };
        assert_eq!(call(output, pointer), expected.code, "{context}");
        assert_eq!(out.bits(), marker.bits(), "{context}: output changed");
        if with_detail {
            assert_eq!(got, expected, "{context}: detail");
            assert_eq!(got.expected_value.to_bits(), 0, "{context}");
            assert_eq!(got.found_value.to_bits(), 0, "{context}");
        }
    }
    2
}

fn check_inputs<T: Bits, const N: usize>(
    function: &str,
    names: [&str; N],
    valid: [T; N],
    evaluate: impl Fn([T; N]) -> Result<T, Error>,
    call: impl Fn([T; N], *mut T, *mut RmSpecialErrorDetail) -> i32,
) -> Result<usize, Box<dyn core::error::Error>> {
    assert!(evaluate(valid).is_ok(), "{function}: valid starting point");
    let mut calls = 0;
    for (k, name) in names.iter().enumerate() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut args = valid;
            *args.get_mut(k).ok_or("missing argument")? = T::from_f64(bad);
            let error = evaluate(args)
                .err()
                .ok_or("nonfinite core input accepted")?;
            assert!(
                matches!(error, Error::InvalidInput { name: field, .. } if field == *name),
                "{function}: argument {k}: {error:?}"
            );
            let expected = fault_of(&error, &names).detail();
            if bad.is_nan() {
                assert_eq!(
                    expected.code,
                    1 + 256 * (i32::try_from(k)? + 1),
                    "{function}: NaN argument {k}"
                );
            }
            calls += check_error_call(
                &format!("{function}: {name}={bad}"),
                expected,
                false,
                |out, detail| call(args, out, detail),
            );
        }
    }
    let mut expected = detail(0);
    expected.code = 4 + 256 * (i32::try_from(N)? + 1);
    for (slot, byte) in expected.field.iter_mut().zip(b"out") {
        *slot = core::ffi::c_char::from_ne_bytes([*byte]);
    }
    for (slot, byte) in expected.reason.iter_mut().zip(b"the pointer is null") {
        *slot = core::ffi::c_char::from_ne_bytes([*byte]);
    }
    calls += check_error_call(
        &format!("{function}: null out"),
        expected,
        true,
        |out, detail| call(valid, out, detail),
    );
    Ok(calls)
}

macro_rules! input_checks {
    ($name:ident, $ty:ty, $( $core:ident => $export:ident ($($arg:ident),+) );+ $(;)?) => {
        fn $name() -> Result<usize, Box<dyn core::error::Error>> {
            let mut calls = 0;
            $(calls += check_inputs(
                stringify!($core),
                [$(stringify!($arg)),+],
                [$(<$ty as Float>::from_f64(valid_input(stringify!($core), stringify!($arg)))),+],
                |[$($arg),+]| ricemath_special::$core($($arg),+),
                |[$($arg),+], out, detail| {
                    // SAFETY: check_inputs supplies disjoint writable outputs or null pointers.
                    unsafe { capi::$export($($arg,)+ out, detail) }
                },
            )?;)+
            Ok(calls)
        }
    };
}

#[test]
fn input_checks_cover_every_argument_and_null_output() -> TestResult {
    let start = Instant::now();
    let calls = inputs_f64()? + inputs_f32()?;
    assert_eq!(calls, 480);
    writeln!(
        std::io::stdout(),
        "Input checks: {calls} calls, {:.3} seconds",
        start.elapsed().as_secs_f64()
    )?;
    Ok(())
}

functions! {
    gamma => rm_special_gamma, rm_special_gamma_f32(x);
    ln_gamma => rm_special_ln_gamma, rm_special_ln_gamma_f32(x);
    gamma_sign => rm_special_gamma_sign, rm_special_gamma_sign_f32(x);
    digamma => rm_special_digamma, rm_special_digamma_f32(x);
    trigamma => rm_special_trigamma, rm_special_trigamma_f32(x);
    beta => rm_special_beta, rm_special_beta_f32(a, b);
    ln_beta => rm_special_ln_beta, rm_special_ln_beta_f32(a, b);
    gamma_ratio => rm_special_gamma_ratio, rm_special_gamma_ratio_f32(a, b);
    pochhammer => rm_special_pochhammer, rm_special_pochhammer_f32(x, n);
    erf => rm_special_erf, rm_special_erf_f32(x);
    erfc => rm_special_erfc, rm_special_erfc_f32(x);
    erfcx => rm_special_erfcx, rm_special_erfcx_f32(x);
    erf_inv => rm_special_erf_inv, rm_special_erf_inv_f32(p);
    erfc_inv => rm_special_erfc_inv, rm_special_erfc_inv_f32(q);
    dawson => rm_special_dawson, rm_special_dawson_f32(x);
    gamma_p => rm_special_gamma_p, rm_special_gamma_p_f32(a, x);
    gamma_q => rm_special_gamma_q, rm_special_gamma_q_f32(a, x);
    gamma_p_inv => rm_special_gamma_p_inv, rm_special_gamma_p_inv_f32(a, p);
    gamma_q_inv => rm_special_gamma_q_inv, rm_special_gamma_q_inv_f32(a, q);
    beta_inc => rm_special_beta_inc, rm_special_beta_inc_f32(a, b, x);
    beta_inc_inv => rm_special_beta_inc_inv, rm_special_beta_inc_inv_f32(a, b, p);
}

fn replay<T: Float>(
    file: &str,
    text: &str,
    dispatch: impl Fn(&str, &[T], &str) -> (i32, Vec<String>),
    expected: (usize, usize, usize),
    failures: &mut Vec<String>,
) -> TestResult {
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    let columns: Vec<_> = lines.next().ok_or("missing header")?.split('\t').collect();
    let column = |name| {
        columns
            .iter()
            .position(|&c| c == name)
            .ok_or("missing column")
    };
    let function = column("function")?;
    let error = column("error")?;
    let arguments = [column("a1")?, column("a2")?, column("a3")?];
    let mut counts = BTreeMap::new();
    let (mut rows, mut no_value, mut invalid) = (0, 0, 0);
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), columns.len(), "{file}: malformed row");
        let function = *fields.get(function).ok_or("missing function")?;
        let error = *fields.get(error).ok_or("missing error")?;
        let mut args = Vec::new();
        for index in arguments {
            let field = *fields.get(index).ok_or("missing argument")?;
            if field != "-" {
                args.push(T::from_f64(field.parse::<f64>()?));
            }
        }
        let (code, differences) = dispatch(function, &args, error);
        for difference in differences {
            failures.push(format!("{file} {function}({args:?}): {difference}"));
        }
        rows += 1;
        *counts.entry(function).or_insert(0) += 1;
        no_value += usize::from(code & 255 == 2);
        invalid += usize::from(code & 255 == 1);
    }
    writeln!(
        std::io::stdout(),
        "{file}: {rows} rows, {} errors (NoValue {no_value}, InvalidInput {invalid})",
        no_value + invalid
    )?;
    assert_eq!((rows, no_value, invalid), expected, "{file}: counts");
    assert_eq!(FUNCTIONS.len(), 21);
    assert_eq!(counts.len(), FUNCTIONS.len(), "{file}: function count");
    for function in FUNCTIONS {
        assert!(
            counts.get(function).is_some_and(|&count| count > 0),
            "{file}: missing {function}"
        );
    }
    Ok(())
}

#[test]
fn all_fixture_rows_match_core_bits_codes_and_details() -> TestResult {
    let start = Instant::now();
    let mut failures = Vec::new();
    replay(
        "values.tsv",
        include_str!("../../tests/fixtures/values.tsv"),
        dispatch_f64,
        (4057, 166, 153),
        &mut failures,
    )?;
    replay(
        "values_f32.tsv",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        dispatch_f32,
        (3139, 197, 153),
        &mut failures,
    )?;
    writeln!(
        std::io::stdout(),
        "Replay elapsed: {:.3} seconds",
        start.elapsed().as_secs_f64()
    )?;
    assert!(
        failures.is_empty(),
        "{} differences (first 20):\n{}",
        failures.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    Ok(())
}
