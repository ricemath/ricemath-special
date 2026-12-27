<<<<<<< HEAD
//! Replay the Bessel real-order and Bessel zero reference files through the C functions.

use ricemath_special::bessel_real as core_real;
use ricemath_special_capi::{self as c, RmSpecialErrorDetail};

type F2 = unsafe extern "C" fn(f64, f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type P2 = unsafe extern "C" fn(f64, f64, *mut f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type Z = unsafe extern "C" fn(u32, u32, *mut f64, *mut RmSpecialErrorDetail) -> i32;

fn blank() -> RmSpecialErrorDetail {
=======
//! C Bessel bindings replay the Rust reference tables without copying reference values.
use ricemath_special_capi::{self as c, RmSpecialErrorDetail};

type Scalar = unsafe extern "C" fn(f64, f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;

#[test]
fn given_invalid_order_when_called_then_output_is_unchanged() {
    let functions: [Scalar; 6] = [
        c::rm_special_bessel_j_nu,
        c::rm_special_bessel_y_nu,
        c::rm_special_bessel_i_nu,
        c::rm_special_bessel_k_nu,
        c::rm_special_bessel_i_nu_scaled,
        c::rm_special_bessel_k_nu_scaled,
    ];
    for function in functions {
        let mut output = 42.0;
        // SAFETY: output is writable, and a null detail is permitted.
        let code = unsafe { function(201.0, 1.0, &raw mut output, core::ptr::null_mut()) };
        assert_eq!(code, c::RM_SPECIAL_INVALID_INPUT + 256);
        assert_eq!(output, 42.0);
    }
}

const IK: &str = include_str!("../../tests/data/bessel_real/ik.tsv");
const JY: &str = include_str!("../../tests/data/bessel_real/jy.tsv");
const DU: &str = include_str!("../../tests/data/bessel_real/du.tsv");
const ZEROS: &str = include_str!("../../tests/data/bessel_zeros/zeros.tsv");
type Scalar32 = unsafe extern "C" fn(f32, f32, *mut f32, *mut RmSpecialErrorDetail) -> i32;
type Pair = unsafe extern "C" fn(f64, f64, *mut f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type Zero = unsafe extern "C" fn(u32, u32, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type Zero32 = unsafe extern "C" fn(u32, u32, *mut f32, *mut RmSpecialErrorDetail) -> i32;
type Measured = unsafe extern "C" fn(
    c::RmMeasured<f64>,
    c::RmMeasured<f64>,
    *mut c::RmMeasuredOut<f64>,
    *mut RmSpecialErrorDetail,
) -> i32;

fn detail() -> RmSpecialErrorDetail {
>>>>>>> 63b2ba3e3133c8a6215fe4d6cf31f9f83326955f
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
            "bessel_j_zero" | "bessel_j_zeros" => 0,
            "bessel_y_zero" => 1,
            _ => 2,
        };
        let (f, small) = functions[index];
        let n = row[1].parse().unwrap();
        let k = row[2].parse().unwrap();
        let expected: f64 = row[3].parse().unwrap();
        let (mut output, mut output32) = (0.0, 0.0);
        // SAFETY: both calls have writable outputs; detail may be null.
        assert_eq!(
            // SAFETY: output storage covers each declared length; null pointers are checked.
            unsafe { f(n, k, &raw mut output, core::ptr::null_mut()) },
            0
        );
        assert_eq!(
            // SAFETY: output storage covers each declared length; null pointers are checked.
            unsafe { small(n, k, &raw mut output32, core::ptr::null_mut()) },
            0
        );
        assert!(
            (output - expected).abs() <= 4.0 * (f64::from_bits(expected.to_bits() + 1) - expected)
        );
        assert!((f64::from(output32) - expected).abs() <= f64::from(f32::EPSILON) * expected);
        count += 1;
    }
    assert!(count >= 2400);
    for (f, small) in functions {
        for (n, k, position) in [(101, 1, 1), (0, 0, 2), (0, 1001, 2)] {
            let (mut output, mut output32) = (42.0, 42.0);
            // SAFETY: output storage is writable and detail may be null.
            assert_eq!(
                // SAFETY: output storage covers each declared length; null pointers are checked.
                unsafe { f(n, k, &raw mut output, core::ptr::null_mut()) },
                c::RM_SPECIAL_INVALID_INPUT + position * 256
            );
            assert_eq!(
                // SAFETY: output storage covers each declared length; null pointers are checked.
                unsafe { small(n, k, &raw mut output32, core::ptr::null_mut()) },
                c::RM_SPECIAL_INVALID_INPUT + position * 256
            );
            assert_eq!(output, 42.0);
            assert_eq!(output32, 42.0);
        }
    }
}

#[test]
fn given_zero_buffer_when_called_then_reference_values_and_bounds_hold() {
    let mut output = [0.0; 12];
    let mut small = [0.0_f32; 12];
    // SAFETY: buffers each have 12 writable values.
    assert_eq!(
        // SAFETY: output storage covers each declared length; null pointers are checked.
        unsafe { c::rm_special_bessel_j_zeros(3, output.as_mut_ptr(), 12, core::ptr::null_mut()) },
        0
    );
    assert_eq!(
        // SAFETY: output storage covers each declared length; null pointers are checked.
        unsafe {
            c::rm_special_bessel_j_zeros_f32(3, small.as_mut_ptr(), 12, core::ptr::null_mut())
        },
        0
    );
    for row in rows(ZEROS).filter(|r| r[0] == "bessel_j_zero" && r[1] == "3") {
        let k: usize = row[2].parse().unwrap();
        if k > output.len() {
            continue;
        }
        let expected: f64 = row[3].parse().unwrap();
        assert!(
            (output[k - 1] - expected).abs()
                <= 4.0 * (f64::from_bits(expected.to_bits() + 1) - expected)
        );
        assert!((f64::from(small[k - 1]) - expected).abs() <= f64::from(f32::EPSILON) * expected);
    }
    let mut bad = [42.0; 1001];
    // SAFETY: buffers cover the declared lengths; null output is explicitly checked.
    assert_eq!(
        // SAFETY: output storage covers each declared length; null pointers are checked.
        unsafe { c::rm_special_bessel_j_zeros(0, bad.as_mut_ptr(), 1001, core::ptr::null_mut()) },
        c::RM_SPECIAL_INVALID_INPUT + 512
    );
    assert_eq!(
        // SAFETY: output storage covers each declared length; null pointers are checked.
        unsafe { c::rm_special_bessel_j_zeros(101, bad.as_mut_ptr(), 1, core::ptr::null_mut()) },
        c::RM_SPECIAL_INVALID_INPUT + 256
    );
    assert_eq!(
        // SAFETY: output storage covers each declared length; null pointers are checked.
        unsafe { c::rm_special_bessel_j_zeros(0, core::ptr::null_mut(), 0, core::ptr::null_mut()) },
        c::RM_SPECIAL_NULL_POINTER + 512
    );
    assert_eq!(
        // SAFETY: output storage covers each declared length; null pointers are checked.
        unsafe { c::rm_special_bessel_j_zeros(0, bad.as_mut_ptr(), 0, core::ptr::null_mut()) },
        0
    );
    assert!(bad.iter().all(|v| v.to_bits() == 42.0_f64.to_bits()));
}

#[test]
fn given_uncertainty_reference_when_called_then_slope_tolerance_and_errors_hold() {
    let functions: [Measured; 6] = [
        c::rm_special_bessel_j_nu_u,
        c::rm_special_bessel_y_nu_u,
        c::rm_special_bessel_i_nu_u,
        c::rm_special_bessel_k_nu_u,
        c::rm_special_bessel_i_nu_scaled_u,
        c::rm_special_bessel_k_nu_scaled_u,
    ];
    let mut answered = 0;
    for row in rows(DU) {
        let nu = c::RmMeasured {
            value: row[1].parse().unwrap(),
            std_dev: 0.0,
        };
        let x = c::RmMeasured {
            value: row[2].parse().unwrap(),
            std_dev: 0.01,
        };
        for (index, f) in functions.iter().enumerate() {
            let Ok(slope) = row[3 + index].parse::<f64>() else {
                continue;
            };
            let mut output = c::RmMeasuredOut {
                value: 42.0,
                std_dev: 43.0,
                note: 44,
            };
            let mut error = detail();
            // SAFETY: output and detail are writable and disjoint.
            let code = unsafe { f(nu, x, &raw mut output, &raw mut error) };
            if code != 0 {
                assert_eq!(code, c::RM_SPECIAL_NO_VALUE);
                assert_eq!(
                    (output.value, output.std_dev, output.note),
                    (42.0, 43.0, 44)
                );
                continue;
            }
            let expected = slope.abs() * x.std_dev;
            assert!(
                (output.std_dev - expected).abs() <= 1e-12 * expected
                    || (output.std_dev - expected).abs() <= 1e-15
>>>>>>> 63b2ba3e3133c8a6215fe4d6cf31f9f83326955f
            );
            answered += 1;
        }
    }
<<<<<<< HEAD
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
=======
    assert!(answered >= 250);
    for f in functions {
        for (nu_sd, x_sd, position) in [(0.1, 0.01, 1), (0.0, -0.1, 2), (0.0, f64::NAN, 2)] {
            let nu = c::RmMeasured {
                value: 0.5,
                std_dev: nu_sd,
            };
            let x = c::RmMeasured {
                value: 1.0,
                std_dev: x_sd,
            };
            let mut output = c::RmMeasuredOut {
                value: 42.0,
                std_dev: 43.0,
                note: 44,
            };
            // SAFETY: output is writable; detail may be null.
            assert_eq!(
                // SAFETY: outputs are writable and disjoint; null pointers are checked by the C API.
                unsafe { f(nu, x, &raw mut output, core::ptr::null_mut()) },
                c::RM_SPECIAL_INVALID_INPUT + 256 * position
            );
            assert_eq!(
                (output.value, output.std_dev, output.note),
                (42.0, 43.0, 44)
            );
        }
    }
}

#[test]
fn given_float_forms_when_called_then_pairs_and_uncertainty_replay() {
    type Pair32 =
        unsafe extern "C" fn(f32, f32, *mut f32, *mut f32, *mut RmSpecialErrorDetail) -> i32;
    let pairs: [Pair32; 2] = [
        c::rm_special_bessel_jy_nu_f32,
        c::rm_special_bessel_ik_nu_f32,
    ];
    for (i, pair) in pairs.into_iter().enumerate() {
        let (mut a, mut b) = (0.0, 0.0);
        // SAFETY: outputs are writable and disjoint; null detail is allowed.
        assert_eq!(
            // SAFETY: outputs are writable and disjoint; null pointers are checked by the C API.
            unsafe { pair(0.5, 1.0, &raw mut a, &raw mut b, core::ptr::null_mut()) },
            0
        );
        for (value, index) in [(a, 2 * i), (b, 2 * i + 1)] {
            let mut expected = 0.0;
            // SAFETY: expected is writable; null detail is allowed.
            assert_eq!(
                // SAFETY: outputs are writable and disjoint; null pointers are checked by the C API.
                unsafe {
                    scalar_functions()[index].1(0.5, 1.0, &raw mut expected, core::ptr::null_mut())
                },
                0
            );
            assert_eq!(value.to_bits(), expected.to_bits());
        }
        // SAFETY: the null output must be rejected before validating inputs.
        assert_eq!(
            // SAFETY: outputs are writable and disjoint; null pointers are checked by the C API.
            unsafe {
                pair(
                    f32::NAN,
                    1.0,
                    core::ptr::null_mut(),
                    &raw mut b,
                    core::ptr::null_mut(),
                )
            },
            c::RM_SPECIAL_NULL_POINTER + 768
        );
    }
    for (_, f) in scalar_functions() {
        let mut output = 42.0;
        let mut error = detail();
        // SAFETY: output and error are writable and disjoint.
        let code = unsafe { f(201.0, 1.0, &raw mut output, &raw mut error) };
        assert_eq!(code, c::RM_SPECIAL_INVALID_INPUT + 256);
        assert_eq!(output, 42.0);
        assert_eq!(error.code, code);
    }
}

#[test]
fn given_float_uncertainty_when_called_then_reference_and_errors_hold() {
    type Measured32 = unsafe extern "C" fn(
        c::RmMeasured<f32>,
        c::RmMeasured<f32>,
        *mut c::RmMeasuredOut<f32>,
        *mut RmSpecialErrorDetail,
    ) -> i32;
    let measured: [Measured32; 6] = [
        c::rm_special_bessel_j_nu_u_f32,
        c::rm_special_bessel_y_nu_u_f32,
        c::rm_special_bessel_i_nu_u_f32,
        c::rm_special_bessel_k_nu_u_f32,
        c::rm_special_bessel_i_nu_scaled_u_f32,
        c::rm_special_bessel_k_nu_scaled_u_f32,
    ];
    let mut answered = 0;
    for row in rows(DU).filter(|r| r[2] == "1.0") {
        let nu = c::RmMeasured {
            value: row[1].parse().unwrap(),
            std_dev: 0.0,
        };
        // Compare only orders held exactly by f32, as in the Rust f32 reference test.
        let original: f64 = row[1].parse().unwrap();
        if f64::from(nu.value).to_bits() != original.to_bits() {
            continue;
        }
        let x = c::RmMeasured {
            value: 1.0,
            std_dev: 0.01,
        };
        for (i, f) in measured.iter().enumerate() {
            let slope: f64 = row[3 + i].parse().unwrap();
            let mut output = c::RmMeasuredOut {
                value: 42.0,
                std_dev: 43.0,
                note: 44,
            };
            // SAFETY: output is writable and detail may be null.
            let code = unsafe { f(nu, x, &raw mut output, core::ptr::null_mut()) };
            if code == 0 {
                let expected = slope.abs() * f64::from(x.std_dev);
                assert!(
                    (f64::from(output.std_dev) - expected).abs() <= 1e-6 * expected,
                    "nu={} column={i} actual={} expected={expected}",
                    nu.value,
                    output.std_dev
                );
                answered += 1;
            } else {
                assert_eq!(code, c::RM_SPECIAL_NO_VALUE);
            }
        }
    }
    assert!(answered >= 50, "answered {answered}");
    for f in measured {
        let nu = c::RmMeasured {
            value: 0.5,
            std_dev: 0.0,
        };
        let x = c::RmMeasured {
            value: 1.0,
            std_dev: -0.1,
        };
        let mut output = c::RmMeasuredOut {
            value: 42.0,
            std_dev: 43.0,
            note: 44,
        };
        // SAFETY: output is writable and detail may be null.
        assert_eq!(
            // SAFETY: outputs are writable and disjoint; null pointers are checked by the C API.
            unsafe { f(nu, x, &raw mut output, core::ptr::null_mut()) },
            c::RM_SPECIAL_INVALID_INPUT + 512
        );
        assert_eq!(
            (output.value, output.std_dev, output.note),
            (42.0, 43.0, 44)
        );
    }
>>>>>>> 63b2ba3e3133c8a6215fe4d6cf31f9f83326955f
}
