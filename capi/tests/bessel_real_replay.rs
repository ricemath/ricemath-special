//! Replay the Bessel real-order and Bessel zero reference files through the C functions.

use ricemath_special::bessel_real as core_real;
use ricemath_special_capi::{self as c, RmSpecialErrorDetail};

type F2 = unsafe extern "C" fn(f64, f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type P2 = unsafe extern "C" fn(f64, f64, *mut f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type Z = unsafe extern "C" fn(u32, u32, *mut f64, *mut RmSpecialErrorDetail) -> i32;

fn blank() -> RmSpecialErrorDetail {
    RmSpecialErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

<<<<<<< HEAD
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
=======
fn rows(table: &str) -> impl Iterator<Item = Vec<&str>> {
    table
        .lines()
        .filter(|line| line.starts_with("bessel_"))
        .map(|line| line.split('\t').collect())
}

fn scalar_functions() -> [(Scalar, Scalar32); 6] {
    [
        (c::rm_special_bessel_j_nu, c::rm_special_bessel_j_nu_f32),
        (c::rm_special_bessel_y_nu, c::rm_special_bessel_y_nu_f32),
        (c::rm_special_bessel_i_nu, c::rm_special_bessel_i_nu_f32),
        (c::rm_special_bessel_k_nu, c::rm_special_bessel_k_nu_f32),
        (
            c::rm_special_bessel_i_nu_scaled,
            c::rm_special_bessel_i_nu_scaled_f32,
        ),
        (
            c::rm_special_bessel_k_nu_scaled,
            c::rm_special_bessel_k_nu_scaled_f32,
        ),
    ]
}

#[test]
fn given_reference_tables_when_scalars_called_then_rust_tolerances_hold() {
    let functions = scalar_functions();
    let mut answered = [0; 6];
    for (table, offset, count) in [(JY, 0, 2), (IK, 2, 4)] {
        for row in rows(table) {
            let nu: f64 = row[1].parse().unwrap();
            let x: f64 = row[2].parse().unwrap();
            let transition = nu.abs() >= 1.0 && x >= 0.5 * nu.abs() && x <= 2.0 * nu.abs();
            let whole = (nu - nu.round()).abs() < 1e-12;
            let bound = if offset == 0 && whole {
                1e-14
            } else if transition {
                1e-13
            } else if offset == 0 {
                2.2e-15
            } else {
                5e-15
            };
            for (index, (f, f32)) in functions.iter().enumerate().skip(offset).take(count) {
                let Ok(expected) = row[3 + index - offset].parse::<f64>() else {
                    continue;
                };
                let mut output = 42.0;
                let mut error = detail();
                // SAFETY: output and detail are writable and disjoint.
                let code = unsafe { f(nu, x, &raw mut output, &raw mut error) };
                if code == 0 {
                    answered[index] += 1;
                    let difference = (output - expected).abs();
                    assert!(
                        difference <= bound * expected.abs()
                            || (offset == 0 && difference <= 1e-15),
                        "{index} {nu} {x}: {output} {expected}"
                    );
                    assert_eq!(error.code, 0);
                } else {
                    assert_eq!(offset, 0);
                    assert_eq!(code, c::RM_SPECIAL_NO_VALUE);
                    assert!(
                        !(whole
                            || ((nu - nu.round()).abs() >= 0.25
                                && x <= 1.5 * (nu.abs() + 1.0).sqrt()))
                    );
                    // SAFETY: detail text is terminated by the C boundary.
                    let reason = unsafe { core::ffi::CStr::from_ptr(error.reason.as_ptr()) };
                    assert!(reason.to_str().unwrap().starts_with("not supported"));
                    assert_eq!(output, 42.0);
                }
                let nu32: f32 = row[1].parse().unwrap();
                let x32: f32 = row[2].parse().unwrap();
                if offset == 2
                    && f64::from(nu32).to_bits() == nu.to_bits()
                    && f64::from(x32).to_bits() == x.to_bits()
                    && expected.abs() >= 1e-30
                    && expected.abs() <= 1e37
                {
                    let mut small = 42.0;
                    // SAFETY: small is writable and detail may be null.
                    assert_eq!(
                        // SAFETY: outputs are writable and disjoint; null pointers are checked by the C API.
                        unsafe { f32(nu32, x32, &raw mut small, core::ptr::null_mut()) },
                        0
                    );
                    assert!((f64::from(small) - expected).abs() <= 1e-6 * expected.abs());
                }
            }
        }
    }
    assert!(answered.iter().all(|count| *count > 300), "{answered:?}");
}

#[test]
fn given_pairs_when_called_then_values_match_scalars_and_fail_atomically() {
    let pairs: [Pair; 2] = [c::rm_special_bessel_jy_nu, c::rm_special_bessel_ik_nu];
    for (family, pair) in pairs.into_iter().enumerate() {
        for row in rows(if family == 0 { JY } else { IK }).step_by(13) {
            let nu = row[1].parse().unwrap();
            let x = row[2].parse().unwrap();
            let (mut a, mut b) = (42.0, 43.0);
            // SAFETY: outputs are writable and disjoint; detail may be null.
            let code = unsafe { pair(nu, x, &raw mut a, &raw mut b, core::ptr::null_mut()) };
            if code == 0 {
                for (actual, index) in [(a, family * 2), (b, family * 2 + 1)] {
                    let mut expected = 0.0;
                    // SAFETY: expected is writable and detail may be null.
                    assert_eq!(
                        // SAFETY: outputs are writable and disjoint; null pointers are checked by the C API.
                        unsafe {
                            scalar_functions()[index].0(
                                nu,
                                x,
                                &raw mut expected,
                                core::ptr::null_mut(),
                            )
                        },
                        0
                    );
                    assert_eq!(actual.to_bits(), expected.to_bits());
                }
            } else {
                assert_eq!((a, b), (42.0, 43.0));
            }
        }
        let mut a = 42.0;
        let mut error = detail();
        // SAFETY: null second output is rejected before input validation.
        let code = unsafe {
            pair(
                f64::NAN,
                1.0,
                &raw mut a,
                core::ptr::null_mut(),
                &raw mut error,
            )
        };
        assert_eq!(code, c::RM_SPECIAL_NULL_POINTER + 4 * 256);
        assert_eq!(a, 42.0);
        assert_eq!(error.code, code);
    }
}

#[test]
fn given_zero_reference_when_called_then_four_ulp_and_float_rounding_hold() {
    let functions: [(Zero, Zero32); 3] = [
        (c::rm_special_bessel_j_zero, c::rm_special_bessel_j_zero_f32),
        (c::rm_special_bessel_y_zero, c::rm_special_bessel_y_zero_f32),
        (
            c::rm_special_bessel_j_prime_zero,
            c::rm_special_bessel_j_prime_zero_f32,
        ),
    ];
    let mut count = 0;
    for row in rows(ZEROS) {
        let index = match row[0] {
            "bessel_j_zer
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 18917 bytes)
