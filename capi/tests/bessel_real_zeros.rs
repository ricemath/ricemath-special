//! Bessel C ABI: common reference data and caller-owned error details.

use ricemath_special_capi as capi;

#[test]
fn given_invalid_order_when_called_then_output_is_preserved() {
    let mut output = 17.0;
    // SAFETY: output is writable and aligned; a null detail is allowed.
    let code =
        unsafe { capi::rm_special_bessel_j_nu(201.0, 1.0, &raw mut output, core::ptr::null_mut()) };
    assert_eq!(code, capi::RM_SPECIAL_INVALID_INPUT + 256);
    assert_eq!(output, 17.0);
}

type F64 = unsafe extern "C" fn(f64, f64, *mut f64, *mut capi::RmSpecialErrorDetail) -> i32;
type F32 = unsafe extern "C" fn(f32, f32, *mut f32, *mut capi::RmSpecialErrorDetail) -> i32;

const FUNCTIONS: [(F64, F32); 6] = [
    (
        capi::rm_special_bessel_j_nu,
        capi::rm_special_bessel_j_nu_f32,
    ),
    (
        capi::rm_special_bessel_y_nu,
        capi::rm_special_bessel_y_nu_f32,
    ),
    (
        capi::rm_special_bessel_i_nu,
        capi::rm_special_bessel_i_nu_f32,
    ),
    (
        capi::rm_special_bessel_k_nu,
        capi::rm_special_bessel_k_nu_f32,
    ),
    (
        capi::rm_special_bessel_i_nu_scaled,
        capi::rm_special_bessel_i_nu_scaled_f32,
    ),
    (
        capi::rm_special_bessel_k_nu_scaled,
        capi::rm_special_bessel_k_nu_scaled_f32,
    ),
];

fn detail() -> capi::RmSpecialErrorDetail {
    capi::fault_of(
        &ricemath_special::Error::NoValue { reason: "sentinel" },
        &[],
    )
    .detail()
}

fn replay(table: &str, offset: usize) {
    let mut checked = [0; 6];
    for line in table.lines().filter(|line| line.starts_with("bessel_")) {
        let columns: Vec<_> = line.split('\t').collect();
        let nu: f64 = columns
            .get(1)
            .expect("order column")
            .parse()
            .expect("numeric order");
        let x: f64 = columns
            .get(2)
            .expect("argument column")
            .parse()
            .expect("numeric argument");
        let whole = (nu - nu.round()).abs() < 1e-12;
        let transition = nu.abs() >= 1.0 && x >= 0.5 * nu.abs() && x <= 2.0 * nu.abs();
        let relative = if offset == 0 && whole {
            1e-14
        } else if transition {
            1e-13
        } else if offset == 0 {
            2.2e-15
        } else {
            5e-15
        };
        for (index, value) in columns.iter().skip(3).enumerate() {
            let Ok(want) = value.parse::<f64>() else {
                continue;
            };
            let (double, single) = *FUNCTIONS.get(offset + index).expect("function column");
            let mut got = 17.0;
            let mut d = detail();
            // SAFETY: outputs and detail are writable, aligned and disjoint.
            let code = unsafe { double(nu, x, &raw mut got, &raw mut d) };
            if code != 0 {
                let distance = (nu - nu.round()).abs();
                assert_eq!(offset, 0);
                assert_eq!(code, capi::RM_SPECIAL_NO_VALUE);
                assert!(!(whole || distance >= 0.25 && x <= 1.5 * (nu.abs() + 1.0).sqrt()));
                // SAFETY: the C boundary returns nul-terminated text in the detail buffer.
                let reason = unsafe { core::ffi::CStr::from_ptr(d.reason.as_ptr()) };
                assert!(
                    reason
                        .to_str()
                        .expect("UTF-8 reason")
                        .starts_with("not supported")
                );
                assert_eq!(got, 17.0);
                continue;
            }
            assert_eq!(d.code, 0);
            assert_eq!(d.reason[0], 0);
            let error = (got - want).abs();
            assert!(
                error <= relative * want.abs() || (offset == 0 && error <= 1e-15),
                "{line}: {got}"
            );
            *checked.get_mut(offset + index).expect("function counter") += 1;
            let nu32 = <f32 as ricemath_special::Float>::from_f64(nu);
            let x32 = <f32 as ricemath_special::Float>::from_f64(x);
            if f64::from(nu32).to_bits() == nu.to_bits()
                && f64::from(x32).to_bits() == x.to_bits()
                && (1e-30..=1e37).contains(&want.abs())
            {
                let mut out = 17.0_f32;
                // SAFETY: output and detail are writable, aligned and disjoint.
                let status = unsafe { single(nu32, x32, &raw mut out, &raw mut d) };
                assert_eq!(status, 0, "{line}");
                assert!(
                    (f64::from(out) - want).abs() <= 1e-6 * want.abs()
                        || (offset == 0 && (f64::from(out) - want).abs() <= 1e-6),
                    "{line}"
                );
            }
        }
    }
    assert!(
        checked
            .iter()
            .skip(offset)
            .take(if offset == 0 { 2 } else { 4 })
            .all(|n| *n > 100)
    );
}

#[test]
fn given_common_references_when_c_scalars_run_then_rust_bounds_hold() {
    replay(include_str!("../../tests/data/bessel_real/jy.tsv"), 0);
    replay(include_str!("../../tests/data/bessel_real/ik.tsv"), 2);
}

#[test]
fn given_invalid_inputs_when_each_precision_runs_then_detail_and_outputs_are_correct() {
    for (double, single) in FUNCTIONS {
        let mut d = detail();
        for (nu, x, position) in [(201.0, 1.0, 1), (0.5, -1.0, 2), (f64::NAN, 1.0, 1)] {
            let mut out = 17.0;
            // SAFETY: output and detail are writable, aligned and disjoint.
            let code = unsafe { double(nu, x, &raw mut out, &raw mut d) };
            assert_eq!(code, capi::RM_SPECIAL_INVALID_INPUT + 256 * position);
            assert_eq!(out, 17.0);
            assert_eq!(d.code, code);
            assert_ne!(d.reason[0], 0);
            assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
            assert_eq!((d.expected_value, d.found_value), (0.0, 0.0));
            let mut out32 = 17.0_f32;
            // SAFETY: output and detail are writable, aligned and disjoint.
            let status = unsafe {
                single(
                    <f32 as ricemath_special::Float>::from_f64(nu),
                    <f32 as ricemath_special::Float>::from_f64(x),
                    &raw mut out32,
                    &raw mut d,
                )
            };
            assert_eq!(status, code);
            assert_eq!(out32, 17.0);
        }
        // SAFETY: null output is checked before the invalid inputs; detail is writable.
        let code = unsafe { double(f64::NAN, -1.0, core::ptr::null_mut(), &raw mut d) };
        assert_eq!(code, capi::RM_SPECIAL_NULL_POINTER + 3 * 256);
        // SAFETY: the single-precision null output has the same contract.
        let code = unsafe { single(f32::NAN, -1.0, core::ptr::null_mut(), &raw mut d) };
        assert_eq!(code, capi::RM_SPECIAL_NULL_POINTER + 3 * 256);
    }
}
