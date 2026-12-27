//! Bessel C boundary: reference replay, domain errors and caller-owned outputs.
use core::ptr;
use ricemath_special_capi::*;

type TestResult = Result<(), Box<dyn core::error::Error>>;
type Real = unsafe extern "C" fn(f64, f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;

#[test]
fn given_real_reference_when_c_called_then_rust_tolerance_holds() -> TestResult {
    let functions: [Real; 4] = [
        rm_special_bessel_i_nu,
        rm_special_bessel_k_nu,
        rm_special_bessel_i_nu_scaled,
        rm_special_bessel_k_nu_scaled,
    ];
    let mut count = 0;
    for line in include_str!("../../tests/data/bessel_real/ik.tsv")
        .lines()
        .filter(|line| line.starts_with("bessel_"))
    {
        let mut fields = line.split('\t').skip(1);
        let nu: f64 = fields.next().ok_or("nu")?.parse()?;
        let x: f64 = fields.next().ok_or("x")?.parse()?;
        let tolerance = if nu.abs() >= 1.0 && x >= 0.5 * nu.abs() && x <= 2.0 * nu.abs() {
            1e-13
        } else {
            5e-15
        };
        for (function, field) in functions.iter().zip(fields) {
            let Ok(expected) = field.parse::<f64>() else {
                continue;
            };
            let mut output = 0.0;
            // SAFETY: output is writable and detail may be null.
            let status = unsafe { function(nu, x, &raw mut output, ptr::null_mut()) };
            assert_eq!(status, 0, "{line}");
            assert!(
                (output - expected).abs() <= tolerance * expected.abs(),
                "{line}"
            );
            count += 1;
        }
    }
    assert!(count > 1000);
    Ok(())
}

fn detail() -> RmSpecialErrorDetail {
    RmSpecialErrorDetail {
        code: -1,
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

fn text(bytes: &[core::ffi::c_char]) -> String {
    bytes
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| char::from(c.to_ne_bytes()[0]))
        .collect()
}

#[test]
fn given_jy_reference_when_c_called_then_values_or_named_refusal() -> TestResult {
    let functions: [Real; 2] = [rm_special_bessel_j_nu, rm_special_bessel_y_nu];
    let mut count = 0;
    for line in include_str!("../../tests/data/bessel_real/jy.tsv")
        .lines()
        .filter(|line| line.starts_with("bessel_"))
    {
        let mut fields = line.split('\t').skip(1);
        let nu: f64 = fields.next().ok_or("nu")?.parse()?;
        let x: f64 = fields.next().ok_or("x")?.parse()?;
        let whole = (nu - nu.round()).abs() < 1e-12;
        let tolerance = if whole {
            1e-14
        } else if nu.abs() >= 1.0 && x >= 0.5 * nu.abs() && x <= 2.0 * nu.abs() {
            1e-13
        } else {
            2.2e-15
        };
        for (function, field) in functions.iter().zip(fields) {
            let Ok(expected) = field.parse::<f64>() else {
                continue;
            };
            let mut output = 42.0;
            let mut error = detail();
            // SAFETY: output and error are disjoint writable locals.
            let status = unsafe { function(nu, x, &raw mut output, &raw mut error) };
            if status == 0 {
                assert!(
                    (output - expected).abs() <= tolerance * expected.abs()
                        || (output - expected).abs() <= 1e-15,
                    "{line}"
                );
                count += 1;
            } else {
                assert_eq!(rm_special_error_kind(status), RM_SPECIAL_NO_VALUE);
                assert!(text(&error.reason).starts_with("not supported"));
                assert!(
                    !(whole
                        || (nu - nu.round()).abs() >= 0.25 && x <= 1.5 * (nu.abs() + 1.0).sqrt()),
                    "{line}"
                );
                assert_eq!(output.to_bits(), 42.0_f64.to_bits());
            }
        }
    }
    assert!(count > 800);
    Ok(())
}

type Zero = unsafe extern "C" fn(u32, u32, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type Zero32 = unsafe extern "C" fn(u32, u32, *mut f32, *mut RmSpecialErrorDetail) -> i32;

#[test]
fn given_zero_reference_when_c_called_then_four_ulp_and_f32_rounding() -> TestResult {
    let mut count = 0;
    for line in include_str!("../../tests/data/bessel_zeros/zeros.tsv")
        .lines()
        .filter(|line| line.starts_with("bessel_"))
    {
        let mut fields = line.split('\t');
        let name = fields.next().ok_or("name")?;
        let (function, single): (Zero, Zero32) = match name {
            "bessel_j_zero" | "bessel_j_zeros" => {
                (rm_special_bessel_j_zero, rm_special_bessel_j_zero_f32)
            }
            "bessel_y_zero" => (rm_special_bessel_y_zero, rm_special_bessel_y_zero_f32),
            "bessel_j_prime_zero" => (
                rm_special_bessel_j_prime_zero,
                rm_special_bessel_j_prime_zero_f32,
            ),
            _ => return Err("unexpected zero function".into()),
        };
        let n = fields.next().ok_or("n")?.parse()?;
        let k = fields.next().ok_or("k")?.parse()?;
        let expected: f64 = fields.next().ok_or("expected")?.parse()?;
        let mut output = 0.0;
        assert_eq!(
            // SAFETY: output is writable and null detail is allowed.
            unsafe { function(n, k, &raw mut output, ptr::null_mut()) },
            0
        );
        let ulp = f64::from_bits(expected.to_bits() + 1) - expected;
        assert!((output - expected).abs() <= 4.0 * ulp, "{line}");
        let mut output32 = 0.0;
        assert_eq!(
            // SAFETY: output32 is writable and null detail is allowed.
            unsafe { single(n, k, &raw mut output32, ptr::null_mut()) },
            0
        );
        assert!((f64::from(output32) - expected).abs() <= f64::from(f32::EPSILON) * expected);
        if name == "bessel_j_zeros" {
            let mut values = vec![0.0; usize::try_from(k)?];
            // SAFETY: values holds k writable elements and detail may be null.
            let status = unsafe {
                rm_special_bessel_j_zeros(n, values.as_mut_ptr(), u64::from(k), ptr::null_mut())
            };
            assert_eq!(status, 0);
            let last = values.last().ok_or("empty fill reference")?;
            assert!((*last - expected).abs() <= 4.0 * ulp, "{line}");
        }
        assert_eq!(
            // SAFETY: output32 is writable; invalid k is rejected without changing it.
            unsafe { single(n, 0, &raw mut output32, ptr::null_mut()) },
            513
        );
        count += 1;
    }
    assert!(count >= 2400);
    Ok(())
}

#[test]
fn given_pairs_and_buffers_when_called_then_match_reference_and_preserve_errors() -> TestResult {
    let pairs: [(Real, Real, Real); 2] = [
        (
            rm_special_bessel_jy_nu,
            rm_special_bessel_j_nu,
            rm_special_bessel_y_nu,
        ),
        (
            rm_special_bessel_ik_nu,
            rm_special_bessel_i_nu,
            rm_special_bessel_k_nu,
        ),
    ];
    for (pair, a, b) in pairs {
        let mut actual = [0.0; 2];
        assert_eq!(
            // SAFETY: actual holds two writable values; detail may be null.
            unsafe { pair(0.5, 1.0, actual.as_mut_ptr(), ptr::null_mut()) },
            0
        );
        for (value, function) in actual.into_iter().zip([a, b]) {
            let mut expected = 0.0;
            assert_eq!(
                // SAFETY: expected is writable and detail may be null.
                unsafe { function(0.5, 1.0, &raw mut expected, ptr::null_mut()) },
                0
            );
            assert_eq!(value.to_bits(), expected.to_bits());
        }
        let saved = actual;
        assert_ne!(
            // SAFETY: actual holds two writable values; detail may be null.
            unsafe { pair(201.0, 1.0, actual.as_mut_ptr(), ptr::null_mut()) },
            0
        );
        assert_eq!(actual.map(f64::to_bits), saved.map(f64::to_bits));
    }
    let mut values = [0.0; 8];
    assert_eq!(
        // SAFETY: values has eight writable elements; detail may be null.
        unsafe { rm_special_bessel_j_zeros(2, values.as_mut_ptr(), 8, ptr::null_mut()) },
        0
    );
    for (index, value) in values.into_iter().enumerate() {
        let mut expected = 0.0;
        assert_eq!(
            // SAFETY: expected is writable; detail may be null.
            unsafe {
                rm_special_bessel_j_zero(
                    2,
                    u32::try_from(index)? + 1,
                    &raw mut expected,
                    ptr::null_mut(),
                )
            },
            0
        );
        assert_eq!(value.to_bits(), expected.to_bits());
    }
    let mut output = [42.0; 1001];
    let mut error = detail();
    // SAFETY: output has 1001 writable elements and error is disjoint.
    let status = unsafe { rm_special_bessel_j_zeros(0, output.as_mut_ptr(), 1001, &raw mut error) };
    assert_eq!(status, RM_SPECIAL_INVALID_INPUT + 3 * 256);
    assert!(output.iter().all(|x| x.to_bits() == 42.0_f64.to_bits()));
    assert!(text(&error.reason).contains("not supported"));
    assert_eq!(
        // SAFETY: null is permitted for checked rejection; error is writable.
        unsafe { rm_special_bessel_j_zeros(0, ptr::null_mut(), 0, &raw mut error) },
        516
    );
    assert_eq!(
        // SAFETY: a nonnull writable pointer is valid for an empty buffer.
        unsafe { rm_special_bessel_j_zeros(0, output.as_mut_ptr(), 0, ptr::null_mut()) },
        0
    );
    Ok(())
}

type Measured = unsafe extern "C" fn(
    f64,
    RmMeasured<f64>,
    *mut RmMeasuredOut<f64>,
    *mut RmSpecialErrorDetail,
) -> i32;

#[test]
fn given_derivative_reference_when_measured_called_then_tolerance_holds() -> TestResult {
    let functions: [Measured; 6] = [
        rm_special_bessel_j_nu_u,
        rm_special_bessel_y_nu_u,
        rm_special_bessel_i_nu_u,
        rm_special_bessel_k_nu_u,
        rm_special_bessel_i_nu_scaled_u,
        rm_special_bessel_k_nu_scaled_u,
    ];
    let mut count = 0;
    for line in include_str!("../../tests/data/bessel_real/du.tsv")
        .lines()
        .filter(|line| line.starts_with("bessel_"))
    {
        let mut fields = line.split('\t').skip(1);
        let nu = fields.next().ok_or("nu")?.parse()?;
        let x = fields.next().ok_or("x")?.parse()?;
        for (function, field) in functions.iter().zip(fields) {
            let Ok(slope) = field.parse::<f64>() else {
                continue;
            };
            let mut out = RmMeasuredOut {
                value: 42.0,
                std_dev: 42.0,
                note: -1,
            };
            let mut error = detail();
            // SAFETY: out and error are disjoint writable locals.
            let status = unsafe {
                function(
                    nu,
                    RmMeasured {
                        value: x,
                        std_dev: 0.01,
                    },
                    &raw mut out,
                    &raw mut error,
                )
            };
            if status != 0 {
                assert_eq!(rm_special_error_kind(status), RM_SPECIAL_NO_VALUE);
                assert!(text(&error.reason).starts_with("not supported"));
                continue;
            }
            let expected = slope.abs() * 0.01;
            assert!(
                (out.std_dev - expected).abs() < 1e-12 * expected
                    || (out.std_dev - expected).abs() < 1e-15,
                "{line}"
            );
            assert_eq!(out.note, 0);
            count += 1;
        }
    }
    assert!(count >= 250);
    Ok(())
}

#[test]
fn given_invalid_inputs_when_called_then_details_and_outputs_are_preserved() {
    let functions: [Real; 8] = [
        rm_special_bessel_j_nu,
        rm_special_bessel_y_nu,
        rm_special_bessel_i_nu,
        rm_special_bessel_k_nu,
        rm_special_bessel_i_nu_scaled,
        rm_special_bessel_k_nu_scaled,
        rm_special_bessel_jy_nu,
        rm_special_bessel_ik_nu,
    ];
    for function in functions {
        let mut out = [42.0; 2];
        let mut error = detail();
        // SAFETY: out is large enough for either result shape, and error is disjoint.
        let status = unsafe { function(201.0, 1.0, out.as_mut_ptr(), &raw mut error) };
        assert_eq!(status, 257);
        assert_eq!(text(&error.field), "nu");
        assert_eq!(error.code, status);
        assert!(out.iter().all(|x| x.to_bits() == 42.0_f64.to_bits()));
        assert_eq!(
            // SAFETY: null output is explicitly accepted for rejection before the core call.
            unsafe { function(f64::NAN, 1.0, ptr::null_mut(), &raw mut error) },
            772
        );
    }
    let zeros: [Zero; 3] = [
        rm_special_bessel_j_zero,
        rm_special_bessel_y_zero,
        rm_special_bessel_j_prime_zero,
    ];
    for function in zeros {
        let mut out = 42.0;
        let mut error = detail();
        // SAFETY: out and error are writable and disjoint.
        assert_eq!(unsafe { function(0, 0, &raw mut out, &raw mut error) }, 513);
        assert_eq!(out.to_bits(), 42.0_f64.to_bits());
        assert!(text(&error.reason).contains("not supported"));
    }
    let measured: [Measured; 6] = [
        rm_special_bessel_j_nu_u,
        rm_special_bessel_y_nu_u,
        rm_special_bessel_i_nu_u,
        rm_special_bessel_k_nu_u,
        rm_special_bessel_i_nu_scaled_u,
        rm_special_bessel_k_nu_scaled_u,
    ];
    for function in measured {
        let mut out = RmMeasuredOut {
            value: 42.0,
            std_dev: 42.0,
            note: -1,
        };
        let mut error = detail();
        assert_eq!(
            // SAFETY: out and error are writable and disjoint.
            unsafe {
                function(
                    0.5,
                    RmMeasured {
                        value: 1.0,
                        std_dev: -1.0,
                    },
                    &raw mut out,
                    &raw mut error,
                )
            },
            513
        );
        assert_eq!(out.value.to_bits(), 42.0_f64.to_bits());
        assert_eq!(out.std_dev.to_bits(), 42.0_f64.to_bits());
        assert_eq!(out.note, -1);
        assert_eq!(text(&error.field), "std_dev");
    }
}

type Real32 = unsafe extern "C" fn(f32, f32, *mut f32, *mut RmSpecialErrorDetail) -> i32;
type Measured32 = unsafe extern "C" fn(
    f32,
    RmMeasured<f32>,
    *mut RmMeasuredOut<f32>,
    *mut RmSpecialErrorDetail,
) -> i32;

#[test]
fn given_f32_exports_when_called_then_reference_and_error_contracts_hold() -> TestResult {
    let functions: [(Real32, Measured32); 6] = [
        (rm_special_bessel_j_nu_f32, rm_special_bessel_j_nu_u_f32),
        (rm_special_bessel_y_nu_f32, rm_special_bessel_y_nu_u_f32),
        (rm_special_bessel_i_nu_f32, rm_special_bessel_i_nu_u_f32),
        (rm_special_bessel_k_nu_f32, rm_special_bessel_k_nu_u_f32),
        (
            rm_special_bessel_i_nu_scaled_f32,
            rm_special_bessel_i_nu_scaled_u_f32,
        ),
        (
            rm_special_bessel_k_nu_scaled_f32,
            rm_special_bessel_k_nu_scaled_u_f32,
        ),
    ];
    let mut nominal = [0.0; 6];
    for ((plain, measured), value) in functions.into_iter().zip(&mut nominal) {
        // SAFETY: value is writable; detail may be null.
        assert_eq!(unsafe { plain(0.5, 1.0, value, ptr::null_mut()) }, 0);
        let mut output = RmMeasuredOut {
            value: 42.0,
            std_dev: 42.0,
            note: -1,
        };
        // SAFETY: output is writable; detail may be null.
        let status = unsafe {
            measured(
                0.5,
                RmMeasured {
                    value: 1.0,
                    std_dev: 0.0,
                },
                &raw mut output,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(output.value.to_bits(), value.to_bits());
        assert_eq!(output.std_dev.to_bits(), 0.0_f32.to_bits());
        let mut error = detail();
        // SAFETY: value and error are writable and disjoint.
        assert_eq!(unsafe { plain(201.0, 1.0, value, &raw mut error) }, 257);
        // SAFETY: output and error are writable and disjoint.
        let status = unsafe {
            measured(
                0.5,
                RmMeasured {
                    value: 1.0,
                    std_dev: -1.0,
                },
                &raw mut output,
                &raw mut error,
            )
        };
        assert_eq!(status, 513);
    }
    let tables = [
        (include_str!("../../tests/data/bessel_real/jy.tsv"), 0),
        (include_str!("../../tests/data/bessel_real/ik.tsv"), 2),
    ];
    for (table, offset) in tables {
        let row = table
            .lines()
            .find(|line| {
                let mut fields = line.split('\t').skip(1);
                fields.next().and_then(|v| v.parse::<f64>().ok()) == Some(0.5)
                    && fields.next().and_then(|v| v.parse::<f64>().ok()) == Some(1.0)
            })
            .ok_or("missing reference point")?;
        for (value, reference) in nominal.iter().skip(offset).zip(row.split('\t').skip(3)) {
            let expected: f64 = reference.parse()?;
            assert!((f64::from(*value) - expected).abs() <= 1e-6 * expected.abs());
        }
    }
    check_f32_pairs_and_buffers(&nominal)
}

fn check_f32_pairs_and_buffers(nominal: &[f32]) -> TestResult {
    let pairs: [Real32; 2] = [rm_special_bessel_jy_nu_f32, rm_special_bessel_ik_nu_f32];
    for (pair, expected) in pairs.into_iter().zip(nominal.chunks_exact(2)) {
        let mut output = [42.0; 2];
        assert_eq!(
            // SAFETY: output has two writable elements; detail may be null.
            unsafe { pair(0.5, 1.0, output.as_mut_ptr(), ptr::null_mut()) },
            0
        );
        assert!(
            output
                .iter()
                .zip(expected)
                .all(|(a, b)| a.to_bits() == b.to_bits())
        );
        assert_eq!(
            // SAFETY: output has two writable elements; detail may be null.
            unsafe { pair(201.0, 1.0, output.as_mut_ptr(), ptr::null_mut()) },
            257
        );
    }
    let mut zeros = [0.0; 8];
    assert_eq!(
        // SAFETY: zeros has eight writable elements; detail may be null.
        unsafe { rm_special_bessel_j_zeros_f32(2, zeros.as_mut_ptr(), 8, ptr::null_mut()) },
        0
    );
    for (index, value) in zeros.into_iter().enumerate() {
        let mut expected = 0.0;
        // SAFETY: expected is writable; detail may be null.
        let status = unsafe {
            rm_special_bessel_j_zero_f32(
                2,
                u32::try_from(index)? + 1,
                &raw mut expected,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(value.to_bits(), expected.to_bits());
    }
    Ok(())
}
