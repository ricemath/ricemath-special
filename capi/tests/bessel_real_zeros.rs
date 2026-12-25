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
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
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
}
