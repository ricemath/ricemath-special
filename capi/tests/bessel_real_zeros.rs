//! C Bessel bindings replay the Rust reference tables without copying reference values.
use ricemath_special::Float;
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
            );
            answered += 1;
        }
    }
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
        assert_eq!(
            // SAFETY: outputs are writable and disjoint; null pointers are checked by the C API.
            unsafe { pair(0.5, 1.0, &raw mut a, &raw mut b, core::ptr::null_mut()) },
            0
        );
        let reference = rows(if i == 0 { JY } else { IK })
            .find(|r| r[1].parse::<f64>() == Ok(0.5) && r[2].parse::<f64>() == Ok(1.0))
            .unwrap();
        for (value, index) in [(a, 2 * i), (b, 2 * i + 1)] {
            let oracle: f64 = reference[3 + index - 2 * i].parse().unwrap();
            assert!((f64::from(value) - oracle).abs() <= 1e-6 * oracle.abs());
            let mut expected = 0.0;
            assert_eq!(
                // SAFETY: outputs are writable and disjoint; null pointers are checked by the C API.
                unsafe {
                    scalar_functions()[index].1(0.5, 1.0, &raw mut expected, core::ptr::null_mut())
                },
                0
            );
            assert_eq!(value.to_bits(), expected.to_bits());
        }
        let saved = (a.to_bits(), b.to_bits());
        // SAFETY: outputs are writable and disjoint; detail may be null.
        let code = unsafe { pair(201.0, 1.0, &raw mut a, &raw mut b, core::ptr::null_mut()) };
        assert_eq!(code, 257);
        assert_eq!((a.to_bits(), b.to_bits()), saved);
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
}

#[test]
fn given_parent_contracts_when_called_then_details_and_exact_values_hold() {
    for (plain, _) in scalar_functions() {
        let mut out = 42.0;
        let mut error = detail();
        // SAFETY: output and detail are disjoint writable locals.
        let status = unsafe { plain(201.0, 1.0, &raw mut out, &raw mut error) };
        assert_eq!(status, 257);
        assert_eq!(error.field[0..3], [110, 117, 0]); // "nu"
        assert_eq!(error.code, status);
        assert_eq!(out, 42.0);
        assert_eq!(
            // SAFETY: null output is checked before invalid input.
            unsafe { plain(f64::NAN, 1.0, core::ptr::null_mut(), &raw mut error) },
            772
        );
    }
}

#[test]
fn given_parent_buffer_references_when_called_then_both_precisions_agree() {
    for row in rows(ZEROS).filter(|row| row[0] == "bessel_j_zeros") {
        let n = row[1].parse().unwrap();
        let k: usize = row[2].parse().unwrap();
        let expected: f64 = row[3].parse().unwrap();
        let mut values = vec![0.0; k];
        // SAFETY: values holds k writable elements; detail may be null.
        let status = unsafe {
            c::rm_special_bessel_j_zeros(n, values.as_mut_ptr(), k as u64, core::ptr::null_mut())
        };
        assert_eq!(status, 0);
        let mut narrow = vec![0.0; k];
        // SAFETY: narrow holds k writable elements; detail may be null.
        let status = unsafe {
            c::rm_special_bessel_j_zeros_f32(
                n,
                narrow.as_mut_ptr(),
                k as u64,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert!(
            values
                .iter()
                .zip(narrow)
                .all(|(a, b)| f32::from_f64(*a).to_bits() == b.to_bits())
        );
        assert!(
            (values[k - 1] - expected).abs()
                <= 4.0 * (f64::from_bits(expected.to_bits() + 1) - expected)
        );
    }
}

#[test]
fn given_exact_measurements_when_called_then_values_match_and_details_hold() {
    let measured = [
        c::rm_special_bessel_j_nu_u_f32,
        c::rm_special_bessel_y_nu_u_f32,
        c::rm_special_bessel_i_nu_u_f32,
        c::rm_special_bessel_k_nu_u_f32,
        c::rm_special_bessel_i_nu_scaled_u_f32,
        c::rm_special_bessel_k_nu_scaled_u_f32,
    ];
    for ((_, plain), measured) in scalar_functions().into_iter().zip(measured) {
        let mut value = 0.0;
        let mut out = c::RmMeasuredOut {
            value: 42.0,
            std_dev: 43.0,
            note: -1,
        };
        let exact = c::RmMeasured {
            value: 0.5,
            std_dev: 0.0,
        };
        let x = c::RmMeasured {
            value: 1.0,
            std_dev: 0.0,
        };
        assert_eq!(
            // SAFETY: output is writable and detail may be null.
            unsafe { plain(exact.value, x.value, &raw mut value, core::ptr::null_mut()) },
            0
        );
        assert_eq!(
            // SAFETY: output is writable and detail may be null.
            unsafe { measured(exact, x, &raw mut out, core::ptr::null_mut()) },
            0
        );
        assert_eq!(out.value.to_bits(), value.to_bits());
        assert_eq!(out.std_dev.to_bits(), 0.0_f32.to_bits());
        assert_eq!(out.note, 0);
        let mut error = detail();
        // SAFETY: output and detail are writable and disjoint.
        let status = unsafe {
            measured(
                exact,
                c::RmMeasured { std_dev: -1.0, ..x },
                &raw mut out,
                &raw mut error,
            )
        };
        assert_eq!(status, 513);
        assert_eq!(out.value.to_bits(), value.to_bits());
        assert_eq!(out.std_dev.to_bits(), 0.0_f32.to_bits());
        assert_eq!(error.field[0..8], [115, 116, 100, 95, 100, 101, 118, 0]); // "std_dev"
    }
}
