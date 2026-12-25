//! The C exports of the stable helpers replay the reference files of tests/data with the tolerance of tests/stable.rs.
//! Each row of tests/data/stable.dat (f64) and stable_f32.dat (f32) is read in place.

#![allow(
    trivial_numeric_casts,
    clippy::useless_conversion,
    clippy::unnecessary_cast,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    clippy::borrow_as_ptr,
    clippy::ptr_as_ptr,
    clippy::unwrap_used,
    clippy::panic,
    clippy::undocumented_unsafe_blocks,
    clippy::multiple_unsafe_ops_per_block,
    clippy::std_instead_of_core,
    clippy::doc_markdown,
    reason = "test file: calls the C exports directly and panics on a failed check"
)]

use ricemath_special_capi as c;
use std::ptr::null_mut;

fn call_f64(name: &str, a: &[f64]) -> (i32, f64) {
    let mut out: f64 = 0.0;
    let code = unsafe {
        match name {
            "log1pexp" => c::rm_special_log1pexp(a[0] as f64, &mut out, null_mut()),
            "log1mexp" => c::rm_special_log1mexp(a[0] as f64, &mut out, null_mut()),
            "logit" => c::rm_special_logit(a[0] as f64, &mut out, null_mut()),
            "expit" => c::rm_special_expit(a[0] as f64, &mut out, null_mut()),
            "log_expit" => c::rm_special_log_expit(a[0] as f64, &mut out, null_mut()),
            "entr" => c::rm_special_entr(a[0] as f64, &mut out, null_mut()),
            "sinc" => c::rm_special_sinc(a[0] as f64, &mut out, null_mut()),
            "sinc_pi" => c::rm_special_sinc_pi(a[0] as f64, &mut out, null_mut()),
            "cosm1" => c::rm_special_cosm1(a[0] as f64, &mut out, null_mut()),
            "exprel" => c::rm_special_exprel(a[0] as f64, &mut out, null_mut()),
            "sqrt1pm1" => c::rm_special_sqrt1pm1(a[0] as f64, &mut out, null_mut()),
            "log1pmx" => c::rm_special_log1pmx(a[0] as f64, &mut out, null_mut()),
            "logaddexp" => c::rm_special_logaddexp(a[0] as f64, a[1] as f64, &mut out, null_mut()),
            "logsubexp" => c::rm_special_logsubexp(a[0] as f64, a[1] as f64, &mut out, null_mut()),
            "xlogy" => c::rm_special_xlogy(a[0] as f64, a[1] as f64, &mut out, null_mut()),
            "xlog1py" => c::rm_special_xlog1py(a[0] as f64, a[1] as f64, &mut out, null_mut()),
            "rel_entr" => c::rm_special_rel_entr(a[0] as f64, a[1] as f64, &mut out, null_mut()),
            "powm1" => c::rm_special_powm1(a[0] as f64, a[1] as f64, &mut out, null_mut()),
            "hypot3" => {
                c::rm_special_hypot3(a[0] as f64, a[1] as f64, a[2] as f64, &mut out, null_mut())
            }
            "logsumexp" => {
                let xs: Vec<f64> = a.iter().map(|&v| v as f64).collect();
                c::rm_special_logsumexp(xs.as_ptr(), xs.len() as u64, &mut out, null_mut())
            }
            _ => panic!("unknown function {name}"),
        }
    };
    (code, f64::from(out))
}

fn call_f32(name: &str, a: &[f64]) -> (i32, f64) {
    let mut out: f32 = 0.0;
    let code = unsafe {
        match name {
            "log1pexp" => c::rm_special_log1pexp_f32(a[0] as f32, &mut out, null_mut()),
            "log1mexp" => c::rm_special_log1mexp_f32(a[0] as f32, &mut out, null_mut()),
            "logit" => c::rm_special_logit_f32(a[0] as f32, &mut out, null_mut()),
            "expit" => c::rm_special_expit_f32(a[0] as f32, &mut out, null_mut()),
            "log_expit" => c::rm_special_log_expit_f32(a[0] as f32, &mut out, null_mut()),
            "entr" => c::rm_special_entr_f32(a[0] as f32, &mut out, null_mut()),
            "sinc" => c::rm_special_sinc_f32(a[0] as f32, &mut out, null_mut()),
            "sinc_pi" => c::rm_special_sinc_pi_f32(a[0] as f32, &mut out, null_mut()),
            "cosm1" => c::rm_special_cosm1_f32(a[0] as f32, &mut out, null_mut()),
            "exprel" => c::rm_special_exprel_f32(a[0] as f32, &mut out, null_mut()),
            "sqrt1pm1" => c::rm_special_sqrt1pm1_f32(a[0] as f32, &mut out, null_mut()),
            "log1pmx" => c::rm_special_log1pmx_f32(a[0] as f32, &mut out, null_mut()),
            "logaddexp" => {
                c::rm_special_logaddexp_f32(a[0] as f32, a[1] as f32, &mut out, null_mut())
            }
            "logsubexp" => {
                c::rm_special_logsubexp_f32(a[0] as f32, a[1] as f32, &mut out, null_mut())
            }
            "xlogy" => c::rm_special_xlogy_f32(a[0] as f32, a[1] as f32, &mut out, null_mut()),
            "xlog1py" => c::rm_special_xlog1py_f32(a[0] as f32, a[1] as f32, &mut out, null_mut()),
            "rel_entr" => {
                c::rm_special_rel_entr_f32(a[0] as f32, a[1] as f32, &mut out, null_mut())
            }
            "powm1" => c::rm_special_powm1_f32(a[0] as f32, a[1] as f32, &mut out, null_mut()),
            "hypot3" => c::rm_special_hypot3_f32(
                a[0] as f32,
                a[1] as f32,
                a[2] as f32,
                &mut out,
                null_mut(),
            ),
            "logsumexp" => {
                let xs: Vec<f32> = a.iter().map(|&v| v as f32).collect();
                c::rm_special_logsumexp_f32(xs.as_ptr(), xs.len() as u64, &mut out, null_mut())
            }
            _ => panic!("unknown function {name}"),
        }
    };
    (code, f64::from(out))
}

fn replay(data: &str, eps: f64, min_positive: f64, single: bool) -> usize {
    let mut rows = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let args: Vec<f64> = f[1].split(',').map(|s| s.parse().unwrap()).collect();
        let (code, y) = if single {
            call_f32(f[0], &args)
        } else {
            call_f64(f[0], &args)
        };
        rows += 1;
        if f[2] == "ERR" {
            assert_eq!(
                c::rm_special_error_kind(code),
                c::RM_SPECIAL_INVALID_INPUT,
                "want error: {line}"
            );
            continue;
        }
        assert_eq!(code, 0, "{line}");
        let want: f64 = f[2].parse().unwrap();
        if want.is_nan() {
            assert!(y.is_nan(), "{line}");
        } else if !want.is_finite() || y.is_infinite() {
            assert_eq!(y, want, "{line}");
        } else {
            let scale = match f[0] {
                "logsumexp" | "logaddexp" | "logsubexp" => {
                    args.iter().map(|v| v.abs()).fold(0.0, f64::max)
                }
                _ => 0.0,
            };
            // f32 rows hold the inputs already rounded to f32 in the file; the same tolerance as tests/stable.rs.
            let bound = 2.0 * eps * want.abs() + min_positive * eps + eps * scale;
            assert!((y - want).abs() <= bound, "{line}: got {y:e}");
        }
    }
    rows
}

#[test]
fn c_exports_replay_f64_reference_file() {
    assert!(
        replay(
            include_str!("../../tests/data/stable.dat"),
            f64::EPSILON,
            f64::MIN_POSITIVE,
            false
        ) >= 3000
    );
}

#[test]
fn c_exports_replay_f32_reference_file() {
    let eps = f64::from(f32::EPSILON);
    assert!(
        replay(
            include_str!("../../tests/data/stable_f32.dat"),
            eps,
            f64::from(f32::MIN_POSITIVE),
            true
        ) >= 2000
    );
}

#[test]
fn invalid_input_gives_code_and_detail_and_leaves_out_alone() {
    let mut out = 7.0_f64;
    let mut detail = unsafe { std::mem::zeroed::<c::RmSpecialErrorDetail>() };
    let code = unsafe { c::rm_special_logit(2.0, &mut out, &mut detail) };
    assert_eq!(c::rm_special_error_kind(code), c::RM_SPECIAL_INVALID_INPUT);
    assert_eq!(detail.code, code);
    assert_eq!(out, 7.0);
    let code = unsafe { c::rm_special_logit(0.5, null_mut(), null_mut()) };
    assert_eq!(c::rm_special_error_kind(code), c::RM_SPECIAL_NULL_POINTER);
}

#[test]
fn logsumexp_takes_pointer_and_length_and_weighted_gives_sign() {
    let xs = [0.0_f64, 0.0];
    let mut out = 0.0;
    assert_eq!(
        unsafe { c::rm_special_logsumexp(xs.as_ptr(), 2, &mut out, null_mut()) },
        0
    );
    assert!((out - std::f64::consts::LN_2).abs() < 1e-15);
    let w = [1.0_f64, -3.0];
    let mut sign = 0.0;
    assert_eq!(
        unsafe {
            c::rm_special_logsumexp_weighted(
                xs.as_ptr(),
                w.as_ptr(),
                2,
                &mut out,
                &mut sign,
                null_mut(),
            )
        },
        0
    );
    assert!((out - 2.0_f64.ln()).abs() < 1e-15);
    assert_eq!(sign, -1.0);
    let code = unsafe { c::rm_special_logsumexp(std::ptr::null(), 3, &mut out, null_mut()) };
    assert_ne!(code, 0);
}
