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
}

mod parent_reference_suite {
    // Parent suite: reference replay, domain errors and caller-owned outputs.
    use core::ptr;
    use ricemath_special_capi::*;
    // Adapt the parent's array-pair and exact-order test calls to the public ABI.
    macro_rules! pair_adapter {
        ($name:ident, $ty:ty) => {
            unsafe extern "C" fn $name(
                nu: $ty,
                x: $ty,
                out: *mut $ty,
                detail: *mut RmSpecialErrorDetail,
            ) -> i32 {
                // SAFETY: callers supply two writable values, or null for rejection.
                let second = if out.is_null() {
                    out
                } else {
                    // SAFETY: the caller supplies two writable array elements.
                    unsafe { out.add(1) }
                };
                // SAFETY: both pointers follow the caller's array contract.
                unsafe { ricemath_special_capi::$name(nu, x, out, second, detail) }
            }
        };
    }
    pair_adapter!(rm_special_bessel_jy_nu, f64);
    pair_adapter!(rm_special_bessel_ik_nu, f64);
    pair_adapter!(rm_special_bessel_jy_nu_f32, f32);
    pair_adapter!(rm_special_bessel_ik_nu_f32, f32);
    macro_rules! measured_adapter {
        ($name:ident, $ty:ty) => {
            unsafe extern "C" fn $name(
                nu: $ty,
                x: RmMeasured<$ty>,
                out: *mut RmMeasuredOut<$ty>,
                detail: *mut RmSpecialErrorDetail,
            ) -> i32 {
                // SAFETY: pointers retain the caller's contracts; order is exact.
                unsafe {
                    ricemath_special_capi::$name(
                        RmMeasured {
                            value: nu,
                            std_dev: 0.0,
                        },
                        x,
                        out,
                        detail,
                    )
                }
            }
        };
    }
    measured_adapter!(rm_special_bessel_j_nu_u, f64);
    measured_adapter!(rm_special_bessel_j_nu_u_f32, f32);
    measured_adapter!(rm_special_bessel_y_nu_u, f64);
    measured_adapter!(rm_special_bessel_y_nu_u_f32, f32);
    measured_adapter!(rm_special_bessel_i_nu_u, f64);
    measured_adapter!(rm_special_bessel_i_nu_u_f32, f32);
    measured_adapter!(rm_special_bessel_k_nu_u, f64);
    measured_adapter!(rm_special_bessel_k_nu_u_f32, f32);
    measured_adapter!(rm_special_bessel_i_nu_scaled_u, f64);
    measured_adapter!(rm_special_bessel_i_nu_scaled_u_f32, f32);
    measured_adapter!(rm_special_bessel_k_nu_scaled_u, f64);
    measured_adapter!(rm_special_bessel_k_nu_scaled_u_f32, f32);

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
                            || (nu - nu.round()).abs() >= 0.25
                                && x <= 1.5 * (nu.abs() + 1.0).sqrt()),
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
    fn given_pairs_and_buffers_when_called_then_match_reference_and_preserve_errors() -> TestResult
    {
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
        let status =
            unsafe { rm_special_bessel_j_zeros(0, output.as_mut_ptr(), 1001, &raw mut error) };
        assert_eq!(status, RM_SPECIAL_INVALID_INPUT + 2 * 256);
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
}
