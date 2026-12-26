<<<<<<< HEAD
//! Replay the real-order Bessel and zero reference files through the C boundary.

// SAFETY of every unsafe call below: each output pointer is a live local, and detail is null or a live local struct.
use core::ptr;
use ricemath_special_capi as capi;
use std::{fs, path::PathBuf};

fn rows(name: &str) -> Vec<Vec<String>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/data")
        .join(name);
    let text = fs::read_to_string(path).unwrap_or_default();
    assert!(!text.is_empty(), "reference file is missing");
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

fn close(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-13 * want.abs() + 1e-14
}

#[test]
fn real_order_jy_ik_replay() {
    let mut checked = 0;
    for row in rows("bessel_real/jy.tsv") {
        let nu: f64 = row[1].parse().unwrap();
        let x: f64 = row[2].parse().unwrap();
        let (Ok(j), Ok(y)) = (row[3].parse::<f64>(), row[4].parse::<f64>()) else {
            continue;
        };
        let mut pair = [0.0_f64; 2];
        // SAFETY: output pointers are live locals; detail is null or a live local.
        let code =
            unsafe { capi::rm_special_bessel_jy_nu(nu, x, pair.as_mut_ptr(), ptr::null_mut()) };
        if code != 0 {
            assert_eq!(code & 255, 2, "only not supported may refuse: {nu} {x}");
            continue;
        }
        assert!(
            close(pair[0], j) && close(pair[1], y),
            "{nu} {x}: {pair:?} vs {j} {y}"
        );
        checked += 1;
    }
    assert!(checked > 100);
    let mut checked = 0;
    for row in rows("bessel_real/ik.tsv") {
        let nu: f64 = row[1].parse().unwrap();
        let x: f64 = row[2].parse().unwrap();
        let (Ok(i), Ok(k)) = (row[3].parse::<f64>(), row[4].parse::<f64>()) else {
            continue;
        };
        let mut pair = [0.0_f64; 2];
        // SAFETY: output pointers are live locals; detail is null or a live local.
        let code =
            unsafe { capi::rm_special_bessel_ik_nu(nu, x, pair.as_mut_ptr(), ptr::null_mut()) };
        if code != 0 {
            continue;
        }
        let tol = |g: f64, w: f64| (g - w).abs() <= 1e-13 * w.abs();
        assert!(
            tol(pair[0], i) && tol(pair[1], k),
            "{nu} {x}: {pair:?} vs {i} {k}"
        );
        let mut one = 0.0_f64;
        // SAFETY: output pointers are live locals; detail is null or a live local.
        let c1 = unsafe { capi::rm_special_bessel_i_nu(nu, x, &raw mut one, ptr::null_mut()) };
        assert_eq!(c1, 0);
        assert_eq!(one.to_bits(), pair[0].to_bits());
        checked += 1;
    }
    assert!(checked > 100);
}

#[test]
fn zeros_replay() {
    let mut checked = 0;
    for row in rows("bessel_zeros/zeros.tsv") {
        let n: u32 = row[1].parse().unwrap();
        let k: u32 = row[2].parse().unwrap();
        let want: f64 = row[3].parse().unwrap();
        let mut out = 0.0_f64;
        let function = match row[0].as_str() {
            "bessel_j_zero" => capi::rm_special_bessel_j_zero,
            "bessel_y_zero" => capi::rm_special_bessel_y_zero,
            "bessel_j_prime_zero" => capi::rm_special_bessel_j_prime_zero,
            _ => continue,
        };
        // SAFETY: output pointers are live locals; detail is null or a live local.
        let code = unsafe { function(n, k, &raw mut out, ptr::null_mut()) };
        assert_eq!(code, 0);
        assert!((out - want).abs() <= 8.9e-16 * want.abs(), "{row:?}: {out}");
        checked += 1;
    }
    assert!(checked > 100);
    let mut fill = [0.0_f64; 3];
    // SAFETY: output pointers are live locals; detail is null or a live local.
    let code = unsafe { capi::rm_special_bessel_j_zeros(0, fill.as_mut_ptr(), 3, ptr::null_mut()) };
    assert_eq!(code, 0);
    assert!(close(fill[0], 2.404_825_557_695_773));
}

#[test]
fn invalid_input_reports_not_supported() {
    let mut out = 7.0_f64;
    let mut detail = capi::RmSpecialErrorDetail {
=======
//! Replay the Bessel real-order and Bessel zero reference files through the C functions.

use ricemath_special::bessel_real as core_real;
use ricemath_special_capi::{self as c, RmSpecialErrorDetail};

type F2 = unsafe extern "C" fn(f64, f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type P2 = unsafe extern "C" fn(f64, f64, *mut f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type Z = unsafe extern "C" fn(u32, u32, *mut f64, *mut RmSpecialErrorDetail) -> i32;

fn blank() -> RmSpecialErrorDetail {
    RmSpecialErrorDetail {
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
<<<<<<< HEAD
    };
    // SAFETY: output pointers are live locals; detail is null or a live local.
    let code = unsafe { capi::rm_special_bessel_j_zero(101, 1, &raw mut out, &raw mut detail) };
    assert_eq!(code & 255, 1);
    assert_eq!(out, 7.0);
    assert_ne!(detail.code, 0);
    // SAFETY: output pointers are live locals; detail is null or a live local.
    let code =
        unsafe { capi::rm_special_bessel_j_nu(f64::NAN, 1.0, &raw mut out, ptr::null_mut()) };
    assert_eq!(code & 255, 1);
=======
    }
}

fn text(detail: &RmSpecialErrorDetail) -> String {
    detail
        .reason
        .iter()
        .take_while(|&&b| b != 0)
        .map(|&b| char::from(u8::try_from(b).unwrap_or(b'?')))
        .collect()
}

fn single(name: &str) -> Option<F2> {
    Some(match name {
        "bessel_j_nu" => c::rm_special_bessel_j_nu,
        "bessel_y_nu" => c::rm_special_bessel_y_nu,
        "bessel_i_nu" => c::rm_special_bessel_i_nu,
        "bessel_k_nu" => c::rm_special_bessel_k_nu,
        "bessel_i_nu_scaled" => c::rm_special_bessel_i_nu_scaled,
        "bessel_k_nu_scaled" => c::rm_special_bessel_k_nu_scaled,
        _ => return None,
    })
}

fn eval(f: F2, nu: f64, x: f64) -> (i32, f64) {
    let mut out = 42.0;
    let mut detail = blank();
    // SAFETY: out and detail are writable, aligned and disjoint.
    let code = unsafe { f(nu, x, &raw mut out, &raw mut detail) };
    (code, out)
}

fn pair(f: P2, nu: f64, x: f64) -> (i32, f64, f64) {
    let (mut a, mut b) = (42.0, 42.0);
    // SAFETY: outputs are writable, aligned and disjoint; detail is null.
    let code = unsafe { f(nu, x, &raw mut a, &raw mut b, core::ptr::null_mut()) };
    (code, a, b)
}

fn bound(nu: f64, x: f64) -> f64 {
    let a = nu.abs();
    if (nu - nu.round()).abs() < 1e-12 {
        1e-14
    } else if a >= 1.0 && x >= 0.5 * a && x <= 2.0 * a {
        1e-13
    } else {
        2.2e-15
    }
}

fn near(got: f64, want: f64, b: f64) -> bool {
    ((got - want) / want).abs() <= b || (got - want).abs() <= 1e-15
}

fn rows(data: &'static str) -> Vec<Vec<&'static str>> {
    data.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| l.split('\t').collect())
        .collect()
}

#[test]
fn ik_rows_match_reference_and_core() {
    let mut answered = 0;
    for f in rows(include_str!("../../tests/data/bessel_real/ik.tsv")) {
        let (nu, x): (f64, f64) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        let columns = [f[3], f[4], f[5], f[6]];
        if f[0] == "bessel_ik_nu" {
            let (code, i, k) = pair(c::rm_special_bessel_ik_nu, nu, x);
            match core_real::bessel_ik_nu(nu, x) {
                Ok((ci, ck)) => {
                    assert_eq!(code, 0, "{f:?}");
                    assert_eq!((i.to_bits(), k.to_bits()), (ci.to_bits(), ck.to_bits()));
                }
                Err(_) => assert_ne!(code, 0, "{f:?}"),
            }
            continue;
        }
        let Some(func) = single(f[0]) else {
            panic!("unknown function {}", f[0]);
        };
        let (code, got) = eval(func, nu, x);
        let col = if f[0].ends_with("scaled") { 2 } else { 0 };
        let col = col + usize::from(f[0].contains("bessel_k"));
        if let Ok(want) = columns[col].parse::<f64>() {
            assert_eq!(code, 0, "{f:?}");
            assert!(
                near(got, want, 5e-15) || near(got, want, 1e-13),
                "{f:?}: {got:e}"
            );
            answered += 1;
        }
    }
    assert!(answered >= 800, "{answered} values");
}

#[test]
fn jy_rows_match_reference_and_refusals_are_errors() {
    let (mut answered, mut refused) = (0, 0);
    for f in rows(include_str!("../../tests/data/bessel_real/jy.tsv")) {
        let (nu, x): (f64, f64) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        let b = bound(nu, x);
        let name = f[0];
        if name == "bessel_jy_nu" {
            let (code, j, y) = pair(c::rm_special_bessel_jy_nu, nu, x);
            if let Ok((cj, cy)) = core_real::bessel_jy_nu(nu, x) {
                assert_eq!(code, 0, "{f:?}");
                assert_eq!((j.to_bits(), y.to_bits()), (cj.to_bits(), cy.to_bits()));
            } else {
                assert_ne!(code, 0, "{f:?}");
                assert_eq!((j, y), (42.0, 42.0), "no write on error");
            }
            continue;
        }
        let Some(func) = single(name) else {
            panic!("unknown function {name}");
        };
        let (code, got) = eval(func, nu, x);
        let want = f[if name == "bessel_j_nu" { 3 } else { 4 }]
            .parse::<f64>()
            .ok();
        if code == 0 {
            if let Some(want) = want {
                assert!(near(got, want, b), "{f:?}: {got:e}");
                answered += 1;
            }
        } else {
            assert_eq!(got, 42.0, "no write on error");
            assert!(matches!(code & 255, 1 | 2), "{f:?} code {code}");
            refused += 1;
        }
    }
    assert!(answered >= 450, "{answered}");
    assert!(refused >= 100, "{refused}");
}

#[test]
fn not_supported_reaches_the_caller_as_a_status_with_text() {
    // J at x = 0 with a negative non-whole order has no limit: "not supported".
    let mut out = 42.0;
    let mut detail = blank();
    // SAFETY: out and detail are writable, aligned and disjoint.
    let code = unsafe { c::rm_special_bessel_j_nu(-0.5, 0.0, &raw mut out, &raw mut detail) };
    assert_eq!(code & 255, 2, "no_value");
    assert_eq!(out, 42.0);
    assert!(text(&detail).contains("not supported"), "{}", text(&detail));
}

#[test]
fn invalid_input_and_null_outputs() {
    for (nu, x) in [
        (f64::NAN, 1.0),
        (0.5, f64::NAN),
        (201.0, 1.0),
        (0.5, -1.0),
        (0.5, 2e5),
    ] {
        let (code, out) = eval(c::rm_special_bessel_j_nu, nu, x);
        assert_eq!((code & 255, out), (1, 42.0), "{nu} {x}");
    }
    // SAFETY: the null output is the case under test; detail is null.
    let code = unsafe {
        c::rm_special_bessel_k_nu(0.5, 1.0, core::ptr::null_mut(), core::ptr::null_mut())
    };
    assert_eq!(code & 255, 4);
    let (code, a, b) = pair(c::rm_special_bessel_ik_nu, 0.5, f64::NAN);
    assert_eq!((code & 255, a, b), (1, 42.0, 42.0));
    let mut a = 1.0;
    // SAFETY: the null second output is the case under test.
    let code = unsafe {
        c::rm_special_bessel_jy_nu(
            0.5,
            1.0,
            &raw mut a,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!((code & 255, a), (4, 1.0));
}

#[test]
fn f32_calls_agree_with_f64_to_single_precision() {
    let mut out = 0.0_f32;
    // SAFETY: out is writable and aligned; detail is null.
    let code =
        unsafe { c::rm_special_bessel_i_nu_f32(0.5, 2.0, &raw mut out, core::ptr::null_mut()) };
    let want = core_real::bessel_i_nu(0.5_f64, 2.0).unwrap();
    assert_eq!(code, 0);
    assert!((f64::from(out) - want).abs() <= 1e-6 * want);
    let (mut a, mut b) = (0.0_f32, 0.0_f32);
    // SAFETY: outputs are writable and aligned; detail is null.
    let code = unsafe {
        c::rm_special_bessel_ik_nu_f32(0.5, 2.0, &raw mut a, &raw mut b, core::ptr::null_mut())
    };
    assert_eq!(code, 0);
    assert!(a > 0.0 && b > 0.0);
}

fn zero_fn(name: &str) -> Z {
    match name {
        "bessel_y_zero" => c::rm_special_bessel_y_zero,
        "bessel_j_prime_zero" => c::rm_special_bessel_j_prime_zero,
        _ => c::rm_special_bessel_j_zero,
    }
}

#[test]
fn zero_rows_match_reference_within_four_ulp() {
    let mut count = 0;
    for f in rows(include_str!("../../tests/data/bessel_zeros/zeros.tsv")) {
        let (n, k): (u32, u32) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        let want: f64 = f[3].parse().unwrap();
        let mut out = 0.0;
        // SAFETY: out is writable and aligned; detail is null.
        let code = unsafe { zero_fn(f[0])(n, k, &raw mut out, core::ptr::null_mut()) };
        assert_eq!(code, 0, "{f:?}");
        assert!(
            (out - want).abs() <= 4.0 * f64::EPSILON * want,
            "{f:?}: {out}"
        );
        count += 1;
    }
    assert!(count >= 3000, "{count}");
}

#[test]
fn fill_matches_single_zero_calls() {
    let mut z = [0.0_f64; 20];
    // SAFETY: z has 20 writable values; detail is null.
    let code =
        unsafe { c::rm_special_bessel_j_zeros(3, z.as_mut_ptr(), 20, core::ptr::null_mut()) };
    assert_eq!(code, 0);
    for (i, got) in z.iter().enumerate() {
        let mut one = 0.0;
        // SAFETY: one is writable and aligned; detail is null.
        let code = unsafe {
            c::rm_special_bessel_j_zero(
                3,
                u32::try_from(i + 1).unwrap(),
                &raw mut one,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert_eq!(got.to_bits(), one.to_bits());
    }
    let mut z32 = [0.0_f32; 3];
    // SAFETY: z32 has 3 writable values; detail is null.
    let code =
        unsafe { c::rm_special_bessel_j_zeros_f32(0, z32.as_mut_ptr(), 3, core::ptr::null_mut()) };
    assert_eq!(code, 0);
    assert!((f64::from(z32[0]) - 2.404_825_557_695_773).abs() < 1e-6);
}

#[test]
fn zeros_refuse_unsupported_and_null_outputs() {
    let mut detail = blank();
    let mut out = 42.0;
    // SAFETY: out and detail are writable, aligned and disjoint.
    let code = unsafe { c::rm_special_bessel_j_zero(101, 1, &raw mut out, &raw mut detail) };
    assert_eq!((code & 255, out), (1, 42.0));
    assert!(text(&detail).contains("not supported"), "{}", text(&detail));
    for (n, k) in [(0, 0), (0, 1001)] {
        // SAFETY: out is writable and aligned; detail is null.
        let code =
            unsafe { c::rm_special_bessel_y_zero(n, k, &raw mut out, core::ptr::null_mut()) };
        assert_eq!(code & 255, 1);
    }
    // SAFETY: the null output is the case under test.
    let code =
        unsafe { c::rm_special_bessel_j_zeros(0, core::ptr::null_mut(), 4, core::ptr::null_mut()) };
    assert_eq!(code & 255, 4);
    let mut big = [0.0_f64; 1001];
    // SAFETY: big has 1001 writable values.
    let code =
        unsafe { c::rm_special_bessel_j_zeros(0, big.as_mut_ptr(), 1001, core::ptr::null_mut()) };
    assert_ne!(code, 0);
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
}
