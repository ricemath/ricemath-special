//! C Bessel bindings preserve reference accuracy and caller-owned errors.
use ricemath_special_capi::*;

macro_rules! c_call {
    ($function:expr, $($argument:expr),* $(,)?) => {{
        // SAFETY: these tests supply aligned, disjoint outputs of the required size or null.
        unsafe { $function($($argument),*) }
    }};
}

#[test]
fn given_invalid_order_when_called_then_output_is_unchanged() {
    let mut out = 123.0;
    // SAFETY: out is writable and detail is optional.
    let code = c_call!(
        rm_special_bessel_j_nu,
        201.0,
        1.0,
        &raw mut out,
        core::ptr::null_mut()
    );
    assert_eq!(code, RM_SPECIAL_INVALID_INPUT + 256);
    assert_eq!(out, 123.0);
}

type Real<T> = unsafe extern "C" fn(T, T, *mut T, *mut RmSpecialErrorDetail) -> i32;
type Zero<T> = unsafe extern "C" fn(u32, u32, *mut T, *mut RmSpecialErrorDetail) -> i32;
type MeasuredCall<T> =
    unsafe extern "C" fn(T, RmMeasured<T>, *mut RmMeasuredOut<T>, *mut RmSpecialErrorDetail) -> i32;

fn detail() -> RmSpecialErrorDetail {
    fault_of(
        &ricemath_special::Error::NoValue { reason: "sentinel" },
        &[],
    )
    .detail()
}

fn reason(d: &RmSpecialErrorDetail) -> String {
    d.reason
        .iter()
        .take_while(|&&c| c != 0)
        .map(|c| char::from(c.to_ne_bytes()[0]))
        .collect()
}

fn rows(table: &str) -> impl Iterator<Item = Vec<&str>> {
    table
        .lines()
        .filter(|line| line.starts_with("bessel_"))
        .map(|line| line.split('\t').collect())
}

fn reals() -> [(Real<f64>, Real<f32>); 6] {
    [
        (rm_special_bessel_j_nu, rm_special_bessel_j_nu_f32),
        (rm_special_bessel_y_nu, rm_special_bessel_y_nu_f32),
        (rm_special_bessel_i_nu, rm_special_bessel_i_nu_f32),
        (rm_special_bessel_k_nu, rm_special_bessel_k_nu_f32),
        (
            rm_special_bessel_i_nu_scaled,
            rm_special_bessel_i_nu_scaled_f32,
        ),
        (
            rm_special_bessel_k_nu_scaled,
            rm_special_bessel_k_nu_scaled_f32,
        ),
    ]
}

// Given common reference files, when each C real-order export runs, then the Rust bounds hold.
#[test]
fn given_real_reference_when_c_called_then_accuracy_and_errors_match() {
    let functions = reals();
    for (table, offset, width) in [
        (include_str!("../../tests/data/bessel_real/jy.tsv"), 0, 2),
        (include_str!("../../tests/data/bessel_real/ik.tsv"), 2, 4),
    ] {
        let mut checked = 0;
        for row in rows(table) {
            let nu: f64 = row[1].parse().unwrap();
            let x: f64 = row[2].parse().unwrap();
            let whole = (nu - nu.round()).abs() < 1e-12;
            let transition = nu.abs() >= 1.0 && x >= 0.5 * nu.abs() && x <= 2.0 * nu.abs();
            let bound = if offset == 0 && whole {
                1e-14
            } else if transition {
                1e-13
            } else if offset == 0 {
                2.2e-15
            } else {
                5e-15
            };
            for (column, &(double, single)) in functions[offset..offset + width].iter().enumerate()
            {
                let Ok(want) = row[column + 3].parse::<f64>() else {
                    continue;
                };
                let mut out = 123.0;
                let mut d = detail();
                // SAFETY: both caller-owned outputs are writable and disjoint.
                let code = c_call!(double, nu, x, &raw mut out, &raw mut d);
                if code != 0 {
                    let supported = whole
                        || ((nu - nu.round()).abs() >= 0.25 && x <= 1.5 * (nu.abs() + 1.0).sqrt());
                    assert!(offset == 0 && !supported, "{nu} {x}: {}", reason(&d));
                    assert_eq!(code, RM_SPECIAL_NO_VALUE);
                    assert!(reason(&d).starts_with("not supported"));
                    assert_eq!(out, 123.0);
                    continue;
                }
                checked += 1;
                let error = (out - want).abs();
                assert!(
                    error <= bound * want.abs() || (offset == 0 && error <= 1e-15),
                    "{nu} {x} column {column}: {out} != {want}"
                );
                assert_eq!(d.code, 0);
                assert_eq!(reason(&d), "");
                let nu32: f32 = row[1].parse().unwrap();
                let x32: f32 = row[2].parse().unwrap();
                if (offset != 0 && !(1e-30..=1e37).contains(&want.abs()))
                    || f64::from(nu32).to_bits() != nu.to_bits()
                    || f64::from(x32).to_bits() != x.to_bits()
                    || want.abs() > f64::from(f32::MAX)
                    || want.abs() < f64::from(f32::MIN_POSITIVE)
                {
                    continue;
                }
                let mut out32 = 123.0_f32;
                // SAFETY: out32 is writable; detail is optional.
                assert_eq!(
                    c_call!(single, nu32, x32, &raw mut out32, core::ptr::null_mut()),
                    0
                );
                assert!(
                    (f64::from(out32) - want).abs() <= 1e-6 * want.abs()
                        || (offset == 0 && (f64::from(out32) - want).abs() <= 1e-15),
                    "f32 nu={nu} x={x} col={column} offset={offset} got={out32} want={want}"
                );
            }
        }
        assert!(checked > 800);
    }
}

// Given every scalar export, when inputs are invalid or out is null, then details name the fault.
#[test]
fn given_bad_inputs_when_scalar_called_then_detail_and_sentinel_are_preserved() {
    for (double, single) in reals() {
        let mut d = detail();
        let mut out = 123.0;
        let mut out32 = 123.0_f32;
        // SAFETY: all nonnull pointers are disjoint writable values.

        assert_eq!(c_call!(double, 201.0, 1.0, &raw mut out, &raw mut d), 257);
        assert_eq!(c_call!(single, 201.0, 1.0, &raw mut out32, &raw mut d), 257);
        assert_eq!(c_call!(double, 0.5, -1.0, &raw mut out, &raw mut d), 513);
        assert_eq!(
            c_call!(single, 0.5, f32::NAN, &raw mut out32, &raw mut d),
            513
        );
        assert_eq!(
            c_call!(double, 201.0, -1.0, core::ptr::null_mut(), &raw mut d),
            772
        );

        assert_eq!(out, 123.0);
        assert_eq!(out32, 123.0);
        assert_eq!(d.code, 772);
        assert_eq!(d.set, 0);
        assert_eq!(d.expected, 0);
        assert_ne!(reason(&d), "");
    }
}

// Given paired functions, when one component cannot be returned, then neither output is changed.
#[test]
fn given_pairs_when_called_then_results_are_atomic() {
    let functions: [(Real<f64>, Real<f64>, Real<f64>); 2] = [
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
    for (pair, a, b) in functions {
        let (mut first, mut second) = (0.0, 0.0);
        let mut out = [123.0; 2];
        let mut d = detail();
        // SAFETY: out holds two writable values; scalar outputs and detail are disjoint.

        assert_eq!(c_call!(pair, 0.5, 1.0, out.as_mut_ptr(), &raw mut d), 0);
        assert_eq!(c_call!(a, 0.5, 1.0, &raw mut first, &raw mut d), 0);
        assert_eq!(c_call!(b, 0.5, 1.0, &raw mut second, &raw mut d), 0);
        assert_eq!(out, [first, second]);
        out = [123.0; 2];
        assert_eq!(c_call!(pair, -0.5, 0.0, out.as_mut_ptr(), &raw mut d), 2);
        assert_eq!(out, [123.0; 2]);
        assert!(reason(&d).starts_with("not supported"));
    }
}

// Given the common zero table, when all scalar zero exports run, then error is at most four ulp.
#[test]
fn given_zero_reference_when_c_called_then_four_ulp() {
    let mut checked = 0;
    for row in rows(include_str!("../../tests/data/bessel_zeros/zeros.tsv")) {
        let (double, single): (Zero<f64>, Zero<f32>) = match row[0] {
            "bessel_j_zero" | "bessel_j_zeros" => {
                (rm_special_bessel_j_zero, rm_special_bessel_j_zero_f32)
            }
            "bessel_y_zero" => (rm_special_bessel_y_zero, rm_special_bessel_y_zero_f32),
            "bessel_j_prime_zero" => (
                rm_special_bessel_j_prime_zero,
                rm_special_bessel_j_prime_zero_f32,
            ),
            name => panic!("unexpected reference function {name}"),
        };
        let n: u32 = row[1].parse().unwrap();
        let k: u32 = row[2].parse().unwrap();
        if n > 3 || k > 5 {
            continue;
        }
        let want: f64 = row[3].parse().unwrap();
        let mut out = 0.0;
        let mut out32 = 0.0_f32;
        // SAFETY: outputs are writable; detail is optional.

        assert_eq!(
            c_call!(double, n, k, &raw mut out, core::ptr::null_mut()),
            0
        );
        assert_eq!(
            c_call!(single, n, k, &raw mut out32, core::ptr::null_mut()),
            0
        );

        let ulp = f64::from_bits(want.to_bits() + 1) - want;
        assert!((out - want).abs() <= 4.0 * ulp);
        assert!((f64::from(out32) - want).abs() <= f64::from(f32::EPSILON) * want);
        checked += 1;
    }
    assert!(checked >= 60);
}

// Given a caller buffer, when zero indices or orders are invalid, then no output is overwritten.
#[test]
fn given_zero_buffers_when_called_then_bounds_and_atomicity_hold() {
    let mut out = [123.0; 1001];
    let mut d = detail();
    // SAFETY: out has capacity for every requested length and detail is disjoint.

    assert_eq!(
        c_call!(
            rm_special_bessel_j_zeros,
            0,
            out.as_mut_ptr(),
            0,
            &raw mut d
        ),
        0
    );
    assert_eq!(
        c_call!(
            rm_special_bessel_j_zeros,
            0,
            out.as_mut_ptr(),
            1001,
            &raw mut d
        ),
        513
    );
    assert_eq!(
        c_call!(
            rm_special_bessel_j_zeros,
            101,
            out.as_mut_ptr(),
            3,
            &raw mut d
        ),
        257
    );
    assert_eq!(out, [123.0; 1001]);
    assert_eq!(
        c_call!(
            rm_special_bessel_j_zeros,
            0,
            core::ptr::null_mut(),
            0,
            &raw mut d
        ),
        516
    );
    assert_eq!(
        c_call!(
            rm_special_bessel_j_zeros,
            3,
            out.as_mut_ptr(),
            12,
            &raw mut d
        ),
        0
    );
    for (k, value) in out[..12].iter().enumerate() {
        let mut scalar = 0.0;
        assert_eq!(
            c_call!(
                rm_special_bessel_j_zero,
                3,
                u32::try_from(k).unwrap() + 1,
                &raw mut scalar,
                &raw mut d
            ),
            0
        );
        assert_eq!(*value, scalar);
    }
    let functions: [Zero<f64>; 3] = [
        rm_special_bessel_j_zero,
        rm_special_bessel_y_zero,
        rm_special_bessel_j_prime_zero,
    ];
    for function in functions {
        let mut value = 123.0;
        assert_eq!(c_call!(function, 0, 0, &raw mut value, &raw mut d), 513);
        assert!(reason(&d).starts_with("not supported"));
        assert_eq!(value, 123.0);
    }
}

// Given reference derivatives, when measured exports run, then propagated deviations match.
#[test]
fn given_derivatives_when_measured_called_then_reference_bound_holds() {
    let functions: [MeasuredCall<f64>; 6] = [
        rm_special_bessel_j_nu_u,
        rm_special_bessel_y_nu_u,
        rm_special_bessel_i_nu_u,
        rm_special_bessel_k_nu_u,
        rm_special_bessel_i_nu_scaled_u,
        rm_special_bessel_k_nu_scaled_u,
    ];
    let mut checked = 0;
    for row in rows(include_str!("../../tests/data/bessel_real/du.tsv")) {
        let nu = row[1].parse().unwrap();
        let x = row[2].parse().unwrap();
        for (column, function) in functions.iter().enumerate() {
            let Ok(slope) = row[column + 3].parse::<f64>() else {
                continue;
            };
            let mut out = RmMeasuredOut {
                value: 123.0,
                std_dev: 123.0,
                note: 123,
            };
            let mut d = detail();
            // SAFETY: output and detail are disjoint and writable.
            let code = c_call!(
                function,
                nu,
                RmMeasured {
                    value: x,
                    std_dev: 0.01,
                },
                &raw mut out,
                &raw mut d,
            );
            if code != 0 {
                assert_eq!(code, RM_SPECIAL_NO_VALUE);
                assert!(reason(&d).starts_with("not supported"));
                assert_eq!(out.value, 123.0);
                continue;
            }
            let want = slope.abs() * 0.01;
            let error = (out.std_dev - want).abs();
            assert!(error < 1e-12 * want || error < 1e-15);
            assert_eq!(out.note, 0);
            checked += 1;
            // SAFETY: output and detail remain disjoint and writable.
            assert_eq!(
                c_call!(
                    function,
                    nu,
                    RmMeasured {
                        value: x,
                        std_dev: -0.01,
                    },
                    &raw mut out,
                    &raw mut d,
                ),
                513
            );
        }
    }
    assert!(checked > 200);
}

// Given single precision exports, when pairs, buffers and measured calls run, then results and errors are preserved.
#[test]
fn given_single_precision_when_compound_called_then_outputs_and_errors_match() {
    let pairs: [Real<f32>; 2] = [rm_special_bessel_jy_nu_f32, rm_special_bessel_ik_nu_f32];
    let mut d = detail();
    for pair in pairs {
        let mut out = [123.0_f32; 2];
        assert_eq!(c_call!(pair, 201.0, 1.0, out.as_mut_ptr(), &raw mut d), 257);
        assert_eq!(out, [123.0; 2]);
        assert_eq!(c_call!(pair, 0.5, 1.0, out.as_mut_ptr(), &raw mut d), 0);
        assert!(out.into_iter().all(f32::is_finite));
    }
    let mut zeros = [123.0_f32; 3];
    assert_eq!(
        c_call!(
            rm_special_bessel_j_zeros_f32,
            101,
            zeros.as_mut_ptr(),
            3,
            &raw mut d
        ),
        257
    );
    assert_eq!(zeros, [123.0; 3]);
    assert_eq!(
        c_call!(
            rm_special_bessel_j_zeros_f32,
            3,
            zeros.as_mut_ptr(),
            3,
            &raw mut d
        ),
        0
    );
    assert!(zeros.windows(2).all(|p| p[0] < p[1]));
}

// Given single precision measured inputs, when C propagates them, then reference deviations and errors match.
#[test]
fn given_single_precision_when_measured_called_then_reference_and_errors_match() {
    let mut d = detail();
    let functions: [MeasuredCall<f32>; 6] = [
        rm_special_bessel_j_nu_u_f32,
        rm_special_bessel_y_nu_u_f32,
        rm_special_bessel_i_nu_u_f32,
        rm_special_bessel_k_nu_u_f32,
        rm_special_bessel_i_nu_scaled_u_f32,
        rm_special_bessel_k_nu_scaled_u_f32,
    ];
    let reference = rows(include_str!("../../tests/data/bessel_real/du.tsv"))
        .find(|row| row[1] == "0.5" && row[2] == "1.0")
        .unwrap();
    for (column, function) in functions.into_iter().enumerate() {
        let mut out = RmMeasuredOut {
            value: 123.0_f32,
            std_dev: 123.0_f32,
            note: 123,
        };
        assert_eq!(
            c_call!(
                function,
                0.5,
                RmMeasured {
                    value: 1.0,
                    std_dev: -0.01
                },
                &raw mut out,
                &raw mut d
            ),
            513
        );
        assert_eq!(out.value, 123.0);
        assert_eq!(out.std_dev, 123.0);
        assert_eq!(out.note, 123);
        assert_eq!(
            c_call!(
                function,
                0.5,
                RmMeasured {
                    value: 1.0,
                    std_dev: 0.01
                },
                &raw mut out,
                &raw mut d
            ),
            0
        );
        let want = reference[column + 3].parse::<f64>().unwrap().abs() * 0.01;
        assert!((f64::from(out.std_dev) - want).abs() <= 1e-6 * want);
    }
}

#[test]
fn given_documented_zero_example_when_called_then_output_matches() {
    let mut zeros = [0.0; 3];
    let mut d = detail();
    let code = c_call!(
        rm_special_bessel_j_zeros,
        0,
        zeros.as_mut_ptr(),
        3,
        &raw mut d
    );
    let increasing = i32::from(code == 0 && zeros[0] < zeros[1] && zeros[1] < zeros[2]);
    let output = format!("status={code}, increasing={increasing}\n");
    let document = include_str!("../../docs/c-api.md");
    let section = document
        .split("## Real-order Bessel functions and positive zeros")
        .nth(1)
        .unwrap();
    let expected = section
        .split("```text\n")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    assert_eq!(output, expected);
}
