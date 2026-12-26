//! Replay the hypergeometric and polylogarithm fixtures through the C exports.

use core::ptr;
use ricemath_special_capi::*;

type TestResult = Result<(), Box<dyn core::error::Error>>;

const HYP1F1: &str = include_str!("../../tests/data/hyp1f1/hyp1f1.tsv");
const HYPERU: &str = include_str!("../../tests/data/hyperu/hyperu.tsv");
const HYP2F1: &str = include_str!("../../tests/data/hyp2f1/hyp2f1_core.tsv");
const POLYLOG: &str = include_str!("../../tests/data/polylog/polylog.tsv");

type F3 = unsafe extern "C" fn(f64, f64, f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type F4 = unsafe extern "C" fn(f64, f64, f64, f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type F2 = unsafe extern "C" fn(f64, f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type F1 = unsafe extern "C" fn(f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;

fn close(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol * want.abs().max(f64::MIN_POSITIVE)
}

fn rows(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.starts_with('#'))
}

fn call1(f: F1, a: f64) -> (i32, f64) {
    let mut out = 0.0;
    // SAFETY: out is a writable local; the detail pointer is null, which the export accepts.
    let status = unsafe { f(a, &raw mut out, ptr::null_mut()) };
    (status, out)
}

fn call2(f: F2, a: f64, b: f64) -> (i32, f64) {
    let mut out = 0.0;
    // SAFETY: out is a writable local; the detail pointer is null, which the export accepts.
    let status = unsafe { f(a, b, &raw mut out, ptr::null_mut()) };
    (status, out)
}

fn call3(f: F3, a: f64, b: f64, x: f64) -> (i32, f64) {
    let mut out = 0.0;
    // SAFETY: out is a writable local; the detail pointer is null, which the export accepts.
    let status = unsafe { f(a, b, x, &raw mut out, ptr::null_mut()) };
    (status, out)
}

fn call4(f: F4, a: f64, b: f64, c: f64, x: f64) -> (i32, f64) {
    let mut out = 0.0;
    // SAFETY: out is a writable local; the detail pointer is null, which the export accepts.
    let status = unsafe { f(a, b, c, x, &raw mut out, ptr::null_mut()) };
    (status, out)
}

fn field<T: core::str::FromStr>(items: &[&str], i: usize) -> Result<T, Box<dyn core::error::Error>>
where
    T::Err: core::error::Error + 'static,
{
    Ok(items.get(i).ok_or("short row")?.parse::<T>()?)
}

fn replay_points(kind: &str, f: F3) -> Result<usize, Box<dyn core::error::Error>> {
    let mut checked = 0;
    for line in rows(HYP1F1).chain(rows(HYPERU)) {
        let Some((k, rest)) = line.split_once('\t') else {
            continue;
        };
        if k != kind {
            continue;
        }
        for p in rest.split(';') {
            let parts: Vec<&str> = p.split(',').collect();
            if parts.len() > 4 && field::<f64>(&parts, 4)?.abs() > 0.0 {
                continue;
            }
            let (a, b, x, want) = (
                field::<f64>(&parts, 0)?,
                field::<f64>(&parts, 1)?,
                field::<f64>(&parts, 2)?,
                field::<f64>(&parts, 3)?,
            );
            let (status, got) = call3(f, a, b, x);
            if status == 0 {
                assert!(close(got, want, 1e-12), "{kind} {p} gave {got}");
                checked += 1;
            } else {
                assert_eq!(rm_special_error_kind(status), 2, "{kind} {p}");
            }
        }
    }
    Ok(checked)
}

#[test]
fn kummer_and_tricomi_replay() -> TestResult {
    assert!(replay_points("hyp1f1", rm_special_hyp1f1)? > 1000);
    assert!(replay_points("hyp1f1_regularized", rm_special_hyp1f1_regularized)? > 100);
    assert!(replay_points("hyperu", rm_special_hyperu)? > 1000);
    Ok(())
}

#[test]
fn gauss_replay() -> TestResult {
    let mut checked = 0;
    for line in rows(HYP2F1).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let f: F4 = match c.first().copied() {
            Some("hyp2f1") => rm_special_hyp2f1,
            _ => rm_special_hyp2f1_regularized,
        };
        let (status, out) = call4(
            f,
            field(&c, 1)?,
            field(&c, 2)?,
            field(&c, 3)?,
            field(&c, 4)?,
        );
        if status == 0 {
            assert!(close(out, field(&c, 5)?, 1e-12), "{line} gave {out}");
            checked += 1;
        } else {
            assert_eq!(rm_special_error_kind(status), 2, "{line}");
        }
    }
    assert!(checked > 1000);
    Ok(())
}

#[test]
fn polylog_replay() -> TestResult {
    let mut checked = 0;
    for line in rows(POLYLOG).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 6 || c.get(3).copied() != Some("-") {
            continue;
        }
        let f: F2 = match c.first().copied() {
            Some("polylog") => rm_special_polylog,
            Some("fermi_dirac") => rm_special_fermi_dirac,
            Some("bose_einstein") => rm_special_bose_einstein,
            _ => continue,
        };
        let (status, out) = call2(f, field(&c, 1)?, field(&c, 2)?);
        if status == 0 {
            assert!(
                close(out, field(&c, 4)?, field(&c, 5)?),
                "{line} gave {out}"
            );
            checked += 1;
        } else {
            assert_eq!(rm_special_error_kind(status), 2, "{line}");
        }
    }
    assert!(checked > 500);
    Ok(())
}

#[test]
fn named_orders_and_ln_pair() {
    let fs: [(F1, f64); 3] = [
        (rm_special_fermi_dirac_minus_half, -0.5),
        (rm_special_fermi_dirac_half, 0.5),
        (rm_special_fermi_dirac_three_halves, 1.5),
    ];
    for (f, order) in fs {
        let (sa, a) = call1(f, 0.7);
        let (sb, b) = call2(rm_special_fermi_dirac, order, 0.7);
        assert_eq!((sa, sb), (0, 0));
        assert!(close(a, b, 1e-13));
    }
    let mut pair = [0.0_f64; 2];
    // SAFETY: pair holds two values; detail is null.
    let status = unsafe { rm_special_ln_hyp1f1(1.0, 2.0, 3.0, pair.as_mut_ptr(), ptr::null_mut()) };
    assert_eq!(status, 0);
    let (_, m) = call3(rm_special_hyp1f1, 1.0, 2.0, 3.0);
    assert!(close(pair[0], m.abs().ln(), 1e-13));
    assert!((pair[1] - 1.0).abs() < 1e-15);
}

#[test]
fn invalid_input_and_not_supported_reach_the_caller() {
    let mut detail = core::mem::MaybeUninit::<RmSpecialErrorDetail>::zeroed();
    let mut out = 0.0;
    // SAFETY: out and detail are writable locals.
    let status =
        unsafe { rm_special_hyp1f1(f64::NAN, 1.0, 1.0, &raw mut out, detail.as_mut_ptr()) };
    assert_eq!(rm_special_error_kind(status), 1);
    // SAFETY: the Rust core wrote the struct.
    let written = unsafe { detail.assume_init() };
    assert_ne!(written.field.first().copied(), Some(0));
    // 1F1 outside the region (|x| > 700).
    assert_eq!(
        rm_special_error_kind(call3(rm_special_hyp1f1, 1.0, 2.0, 800.0).0),
        1
    );
    // polylog at a point the note lists as "not supported".
    let (status, _) = call2(rm_special_polylog, -1.5, -5.0);
    assert_eq!(rm_special_error_kind(status), 2);
    // A null out is refused, not dereferenced.
    // SAFETY: a null out is the case under test.
    let status = unsafe { rm_special_hyp2f1(1.0, 1.0, 2.0, 0.5, ptr::null_mut(), ptr::null_mut()) };
    assert_eq!(rm_special_error_kind(status), 4);
    // x > 1 is invalid for the real polylog.
    let (status, _) = call2(rm_special_polylog, 2.0, 2.0);
    assert_eq!(rm_special_error_kind(status), 1);
}
