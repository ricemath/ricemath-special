//! Replay the Lambert W and Faddeeva/Voigt reference tables through the C exports.
//! The tolerance is the one of `tests/lambert_w.rs` and `tests/faddeeva.rs`.

use ricemath_special_capi::{self as capi, RmSpecialErrorDetail};

const LAMBERT: &str = include_str!("../../tests/data/lambert_w/lambert_w.tsv");
const LAMBERT_F32: &str = include_str!("../../tests/data/lambert_w/lambert_w_f32.tsv");
const FADDEEVA: &str = include_str!("../../tests/data/faddeeva/faddeeva.tsv");
const FADDEEVA_F32: &str = include_str!("../../tests/data/faddeeva/faddeeva_f32.tsv");

type Detail = RmSpecialErrorDetail;

fn blank() -> Detail {
    Detail {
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

/// Rounds a table input to `f32`, as the single-precision table was made.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the f32 table rounds its inputs"
)]
fn narrow(v: f64) -> f32 {
    v as f32
}

fn run_lambert(name: &str, a: [f64; 3], single: bool) -> Option<(i32, [f64; 2])> {
    let [x, y, z] = a;
    let _ = (y, z);
    let mut d = blank();
    let mut o64 = [0.0_f64; 2];
    let mut o32 = [0.0_f32; 2];
    macro_rules! one {
        ($f64:ident, $f32:ident, $($i:ident),+) => {{
            // SAFETY: the outputs are aligned and writable; detail is disjoint.
            unsafe {
                if single { capi::$f32($(narrow($i),)+ o32.as_mut_ptr(), &raw mut d) }
                else { capi::$f64($($i,)+ o64.as_mut_ptr(), &raw mut d) }
            }
        }};
    }
    let code = match name {
        "lambert_w0" => one!(rm_special_lambert_w0, rm_special_lambert_w0_f32, x),
        "lambert_wm1" => one!(rm_special_lambert_wm1, rm_special_lambert_wm1_f32, x),
        "wright_omega" => one!(rm_special_wright_omega, rm_special_wright_omega_f32, x),
        "lambert_w0_prime" => one!(
            rm_special_lambert_w0_prime,
            rm_special_lambert_w0_prime_f32,
            x
        ),
        "lambert_wm1_prime" => one!(
            rm_special_lambert_wm1_prime,
            rm_special_lambert_wm1_prime_f32,
            x
        ),
        "wright_omega_prime" => one!(
            rm_special_wright_omega_prime,
            rm_special_wright_omega_prime_f32,
            x
        ),
        "lambert_w0_branch" => one!(
            rm_special_lambert_w0_branch,
            rm_special_lambert_w0_branch_f32,
            x
        ),
        "lambert_wm1_branch" => one!(
            rm_special_lambert_wm1_branch,
            rm_special_lambert_wm1_branch_f32,
            x
        ),
        "lambert_w0_prime_branch" => one!(
            rm_special_lambert_w0_prime_branch,
            rm_special_lambert_w0_prime_branch_f32,
            x
        ),
        "lambert_wm1_prime_branch" => one!(
            rm_special_lambert_wm1_prime_branch,
            rm_special_lambert_wm1_prime_branch_f32,
            x
        ),
        _ => return None,
    };
    let out = if single {
        let [p, q] = o32;
        [f64::from(p), f64::from(q)]
    } else {
        o64
    };
    Some((code, out))
}

fn run_voigt(name: &str, a: [f64; 3], single: bool) -> Option<(i32, [f64; 2])> {
    let [x, y, z] = a;
    let _ = (y, z);
    let mut d = blank();
    let mut o64 = [0.0_f64; 2];
    let mut o32 = [0.0_f32; 2];
    macro_rules! one {
        ($f64:ident, $f32:ident, $($i:ident),+) => {{
            // SAFETY: the outputs are aligned and writable; detail is disjoint.
            unsafe {
                if single { capi::$f32($(narrow($i),)+ o32.as_mut_ptr(), &raw mut d) }
                else { capi::$f64($($i,)+ o64.as_mut_ptr(), &raw mut d) }
            }
        }};
    }
    let code = match name {
        "faddeeva_w" => one!(rm_special_faddeeva_w, rm_special_faddeeva_w_f32, x, y),
        "erf_complex" => one!(rm_special_erf_complex, rm_special_erf_complex_f32, x, y),
        "erfc_complex" => one!(rm_special_erfc_complex, rm_special_erfc_complex_f32, x, y),
        "erfi_complex" => one!(rm_special_erfi_complex, rm_special_erfi_complex_f32, x, y),
        "voigt_profile" => one!(
            rm_special_voigt_profile,
            rm_special_voigt_profile_f32,
            x,
            y,
            z
        ),
        "voigt_profile_dx" => one!(
            rm_special_voigt_profile_dx,
            rm_special_voigt_profile_dx_f32,
            x,
            y,
            z
        ),
        "voigt_profile_dsigma" => one!(
            rm_special_voigt_profile_dsigma,
            rm_special_voigt_profile_dsigma_f32,
            x,
            y,
            z
        ),
        "voigt_profile_dgamma" => one!(
            rm_special_voigt_profile_dgamma,
            rm_special_voigt_profile_dgamma_f32,
            x,
            y,
            z
        ),
        _ => return None,
    };
    let out = if single {
        let [p, q] = o32;
        [f64::from(p), f64::from(q)]
    } else {
        o64
    };
    Some((code, out))
}

/// Calls the export; returns the status and the output values.
fn run(name: &str, a: [f64; 3], single: bool) -> Option<(i32, [f64; 2])> {
    run_lambert(name, a, single).or_else(|| run_voigt(name, a, single))
}

fn replay(data: &str, single: bool, lambert: bool) -> usize {
    let (mut checked, mut bad) = (0, Vec::new());
    let eps = if single {
        f64::from(f32::EPSILON)
    } else {
        f64::EPSILON
    };
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let col = |i: usize| f.get(i).copied().unwrap_or("-");
        let num = |i: usize| col(i).parse::<f64>().unwrap_or(0.0);
        // Columns: lambert `function x error o peer scale k`;
        // faddeeva `function a1 a2 a3 error o1 o2 scale k`.
        let (args, error, o1, o2, scale, k) = if lambert {
            ([num(1), 0.0, 0.0], col(2), num(3), f64::NAN, num(5), num(6))
        } else {
            (
                [num(1), num(2), num(3)],
                col(4),
                num(5),
                num(6),
                num(7),
                num(8),
            )
        };
        // The f32 table is rounded to f32; the inputs are rounded here the same way.
        let Some((code, out)) = run(col(0), args, single) else {
            continue; // `_u` rows belong to the uncertain header
        };
        match error {
            "NoValue" if code & 255 == 2 => (),
            "-" if code == 0 => {
                let bound = k * eps * scale;
                let [out_a, out_b] = out;
                let err = if o2.is_nan() || col(6) == "-" {
                    (out_a - o1).abs()
                } else {
                    (out_a - o1).hypot(out_b - o2)
                };
                if err > bound {
                    bad.push(format!(
                        "{line} -> {out:?} (error {err:e}, bound {bound:e})"
                    ));
                }
                checked += 1;
            }
            e if e.starts_with("InvalidInput") && code & 255 == 1 => (),
            _ => bad.push(format!("{line}: status {code}")),
        }
    }
    assert!(
        bad.is_empty(),
        "{} bad of {checked}:\n{}",
        bad.len(),
        bad.join("\n")
    );
    checked
}

#[test]
fn given_the_lambert_tables_when_replayed_through_c_then_every_row_is_within_its_bound() {
    assert!(replay(LAMBERT, false, true) > 100);
    assert!(replay(LAMBERT_F32, true, true) > 50);
}

#[test]
fn given_the_faddeeva_tables_when_replayed_through_c_then_every_row_is_within_its_bound() {
    assert!(replay(FADDEEVA, false, false) > 500);
    assert!(replay(FADDEEVA_F32, true, false) > 200);
}

#[test]
fn given_invalid_input_when_called_then_the_code_names_the_argument() {
    let mut d = blank();
    let mut out = [7.0_f64; 2];
    // SAFETY: the outputs are aligned and writable; detail is disjoint.
    let code = unsafe { capi::rm_special_lambert_w0(-1.0, out.as_mut_ptr(), &raw mut d) };
    assert_eq!(code, 1 + 256, "invalid_input at position 0");
    assert_eq!(out, [7.0, 7.0], "no write on error");
    // SAFETY: as above.
    let code =
        unsafe { capi::rm_special_voigt_profile(0.0, -1.0, 1.0, out.as_mut_ptr(), &raw mut d) };
    assert_eq!(code, 1 + 256 * 2, "invalid_input at sigma");
    // SAFETY: as above.
    let code = unsafe { capi::rm_special_faddeeva_w(0.0, f64::NAN, out.as_mut_ptr(), &raw mut d) };
    assert_eq!(code, 1 + 256 * 2, "invalid_input at im");
    // SAFETY: a null out is the case under test.
    let code = unsafe { capi::rm_special_faddeeva_w(0.0, 0.0, core::ptr::null_mut(), &raw mut d) };
    assert_eq!(code, 4 + 256 * 3, "null_pointer at out");
    // SAFETY: as above.
    let code =
        unsafe { capi::rm_special_faddeeva_w(0.0, 0.0, out.as_mut_ptr(), core::ptr::null_mut()) };
    assert_eq!(code, 0);
    assert!((out[0] - 1.0).abs() < 1e-15 && out[1].abs() < 1e-15);
}
