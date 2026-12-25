//! Replay the hypergeometric and polylogarithm fixtures through the C exports.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::multiple_unsafe_ops_per_block,
    clippy::undocumented_unsafe_blocks,
    clippy::float_cmp,
    reason = "test code: fixture rows are parsed and indexed directly; each C call has a local out value"
)]

use core::ptr;
use ricemath_special_capi::*;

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

// SAFETY (all calls below): out is a local, detail is null.
fn call3(f: F3, a: f64, b: f64, x: f64) -> (i32, f64) {
    let mut out = 0.0;
    (unsafe { f(a, b, x, &raw mut out, ptr::null_mut()) }, out)
}

fn replay_points(kind: &str, f: F3) -> usize {
    let mut checked = 0;
    for line in rows(HYP1F1).chain(rows(HYPERU)) {
        let Some((k, rest)) = line.split_once('\t') else {
            continue;
        };
        if k != kind {
            continue;
        }
        for p in rest.split(';') {
            let v: Vec<f64> = p.split(',').map(|s| s.parse().unwrap()).collect();
            if v.len() > 4 && v[4] != 0.0 {
                continue;
            }
            let (status, got) = call3(f, v[0], v[1], v[2]);
            if status == 0 {
                assert!(close(got, v[3], 1e-12), "{kind} {v:?} gave {got}");
                checked += 1;
            } else {
                assert_eq!(rm_special_error_kind(status), 2, "{kind} {v:?}");
            }
        }
    }
    checked
}

#[test]
fn kummer_and_tricomi_replay() {
    assert!(replay_points("hyp1f1", rm_special_hyp1f1) > 1000);
    assert!(replay_points("hyp1f1_regularized", rm_special_hyp1f1_regularized) > 100);
    assert!(replay_points("hyperu", rm_special_hyperu) > 1000);
}

#[test]
fn gauss_replay() {
    let mut checked = 0;
    for line in rows(HYP2F1).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let n: Vec<f64> = c[1..6].iter().map(|s| s.parse().unwrap()).collect();
        let f: F4 = match c[0] {
            "hyp2f1" => rm_special_hyp2f1,
            _ => rm_special_hyp2f1_regularized,
        };
        let mut out = 0.0;
        // SAFETY: out is a local, detail is null.
        let status = unsafe { f(n[0], n[1], n[2], n[3], &raw mut out, ptr::null_mut()) };
        if status == 0 {
            assert!(close(out, n[4], 1e-12), "{line} gave {out}");
            checked += 1;
        } else {
            assert_eq!(rm_special_error_kind(status), 2, "{line}");
        }
    }
    assert!(checked > 1000);
}

#[test]
fn polylog_replay() {
    let mut checked = 0;
    for line in rows(POLYLOG).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 6 || c[3] != "-" {
            continue;
        }
        let (s, x, want, tol): (f64, f64, f64, f64) = (
            c[1].parse().unwrap(),
            c[2].parse().unwrap(),
            c[4].parse().unwrap(),
            c[5].parse().unwrap(),
        );
        let mut out = 0.0;
        // SAFETY: out is a local, detail is null.
        let status = unsafe {
            match c[0] {
                "polylog" => rm_special_polylog(s, x, &raw mut out, ptr::null_mut()),
                "fermi_dirac" => rm_special_fermi_dirac(s, x, &raw mut out, ptr::null_mut()),
                "bose_einstein" => rm_special_bose_einstein(s, x, &raw mut out, ptr::null_mut()),
                _ => continue,
            }
        };
        if status == 0 {
            assert!(close(out, want, tol), "{line} gave {out}");
            checked += 1;
        } else {
            assert_eq!(rm_special_error_kind(status), 2, "{line}");
        }
    }
    assert!(checked > 500);
}

#[test]
fn named_orders_and_ln_pair() {
    let fs: [(F1, f64); 3] = [
        (rm_special_fermi_dirac_minus_half, -0.5),
        (rm_special_fermi_dirac_half, 0.5),
        (rm_special_fermi_dirac_three_halves, 1.5),
    ];
    for (f, order) in fs {
        let mut a = 0.0;
        let mut b = 0.0;
        // SAFETY: locals; detail null.
        unsafe {
            assert_eq!(f(0.7, &raw mut a, ptr::null_mut()), 0);
            assert_eq!(
                rm_special_fermi_dirac(order, 0.7, &raw mut b, ptr::null_mut()),
                0
            );
        }
        assert!(close(a, b, 1e-13));
    }
    let mut pair = [0.0_f64; 2];
    // SAFETY: pair holds two values; detail null.
    let status = unsafe { rm_special_ln_hyp1f1(1.0, 2.0, 3.0, pair.as_mut_ptr(), ptr::null_mut()) };
    assert_eq!(status, 0);
    let (_, m) = call3(rm_special_hyp1f1, 1.0, 2.0, 3.0);
    assert!(close(pair[0], m.abs().ln(), 1e-13) && pair[1] == 1.0);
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
    assert_ne!(unsafe { detail.assume_init() }.field[0], 0);
    // 1F1 outside the region (|x| > 700).
    assert_eq!(
        rm_special_error_kind(call3(rm_special_hyp1f1, 1.0, 2.0, 800.0).0),
        1
    );
    // polylog at a point the note lists as "not supported".
    // SAFETY: out is a writable local; detail null.
    let status = unsafe { rm_special_polylog(-1.5, -5.0, &raw mut out, ptr::null_mut()) };
    assert_eq!(rm_special_error_kind(status), 2);
    // A null out is refused, not dereferenced.
    // SAFETY: a null out is the case under test.
    let status = unsafe { rm_special_hyp2f1(1.0, 1.0, 2.0, 0.5, ptr::null_mut(), ptr::null_mut()) };
    assert_eq!(rm_special_error_kind(status), 4);
    let f2: F2 = rm_special_polylog;
    // SAFETY: out is writable; x > 1 is invalid.
    let status = unsafe { f2(2.0, 2.0, &raw mut out, ptr::null_mut()) };
    assert_eq!(rm_special_error_kind(status), 1);
}
