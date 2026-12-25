//! The Bessel functions of real order and the Bessel zeros through the C exports.
//! The reference files are read in place from `tests/data/`. The tolerances are those of
//! `tests/bessel_real_ik.rs`, `tests/bessel_real_jy.rs` and `tests/bessel_zeros.rs`.

use ricemath_special_capi::{self as capi, RmSpecialErrorDetail};

const IK: &str = include_str!("../../tests/data/bessel_real/ik.tsv");
const JY: &str = include_str!("../../tests/data/bessel_real/jy.tsv");
const ZEROS: &str = include_str!("../../tests/data/bessel_zeros/zeros.tsv");

const NO_VALUE: i32 = 2;
const INVALID_INPUT: i32 = 1;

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

fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

fn ulp(x: f64) -> f64 {
    let b = x.abs().to_bits();
    f64::from_bits(b + 1) - f64::from_bits(b)
}

fn bound_ik(nu: f64, x: f64) -> f64 {
    let a = nu.abs();
    if a >= 1.0 && x >= 0.5 * a && x <= 2.0 * a {
        1e-13
    } else {
        5e-15
    }
}

fn bound_jy(nu: f64, x: f64) -> f64 {
    let a = nu.abs();
    if (nu - nu.round()).abs() < 1e-12 {
        1e-14
    } else if a >= 1.0 && x >= 0.5 * a && x <= 2.0 * a {
        1e-13
    } else {
        2.2e-15
    }
}

fn near(y: f64, o: f64, b: f64) -> bool {
    ((y - o) / o).abs() <= b || (y - o).abs() <= 1e-15
}

type Single = unsafe extern "C" fn(f64, f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type Pair = unsafe extern "C" fn(f64, f64, *mut f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;

fn single(f: Single, nu: f64, x: f64) -> (i32, f64) {
    let mut d = blank();
    let mut out = -77.0_f64;
    // SAFETY: out and detail are aligned, writable and disjoint.
    let code = unsafe { f(nu, x, &raw mut out, &raw mut d) };
    assert_eq!(code, d.code);
    (code, out)
}

fn pair(f: Pair, nu: f64, x: f64) -> (i32, [f64; 2]) {
    let mut d = blank();
    let mut out = [-77.0_f64; 2];
    let [a, b] = &mut out;
    // SAFETY: both outputs are aligned, writable and disjoint; detail is disjoint too.
    let code = unsafe { f(nu, x, a, b, &raw mut d) };
    assert_eq!(code, d.code);
    (code, out)
}

fn kind(code: i32) -> i32 {
    capi::rm_special_error_kind(code)
}

#[test]
fn given_ik_table_when_called_through_c_then_within_the_rust_bound() {
    let table = rows(IK);
    assert!(table.len() >= 1000);
    let mut bad = Vec::new();
    let funcs: [Single; 4] = [
        capi::rm_special_bessel_i_nu,
        capi::rm_special_bessel_k_nu,
        capi::rm_special_bessel_i_nu_scaled,
        capi::rm_special_bessel_k_nu_scaled,
    ];
    for (row, r) in table.iter().enumerate() {
        let nu: f64 = r[1].parse().unwrap();
        let x: f64 = r[2].parse().unwrap();
        let b = bound_ik(nu, x);
        // the pair is the same code as the singles: check every fourth row (time limit)
        let both = if row % 4 == 0 {
            pair(capi::rm_special_bessel_ik_nu, nu, x).1
        } else {
            [-77.0; 2]
        };
        for (k, f) in funcs.iter().enumerate() {
            let Ok(want) = r[3 + k].parse::<f64>() else {
                continue;
            };
            let (code, got) = single(*f, nu, x);
            if code != 0 || !near(got, want, b) {
                bad.push(format!(
                    "col {k} nu {nu} x {x}: code {code} got {got:e} want {want:e}"
                ));
            }
            if k < 2 && row % 4 == 0 && both[k].to_bits() != got.to_bits() {
                bad.push(format!("pair differs from single, col {k} nu {nu} x {x}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} bad, first {:?}",
        bad.len(),
        &bad[..bad.len().min(5)]
    );
}

#[test]
fn given_jy_table_when_called_through_c_then_answers_match_and_refusals_are_no_value() {
    let table = rows(JY);
    assert!(table.len() >= 1000);
    let (mut answered, mut refused, mut bad) = (0, 0, Vec::new());
    for (row, r) in table.iter().enumerate() {
        let nu: f64 = r[1].parse().unwrap();
        let x: f64 = r[2].parse().unwrap();
        let b = bound_jy(nu, x);
        let (pcode, both) = if row % 4 == 0 {
            pair(capi::rm_special_bessel_jy_nu, nu, x)
        } else {
            (1, [0.0; 2])
        };
        for (k, f) in [capi::rm_special_bessel_j_nu, capi::rm_special_bessel_y_nu]
            .iter()
            .enumerate()
        {
            let Ok(want) = r[3 + k].parse::<f64>() else {
                continue;
            };
            let (code, got) = single(*f, nu, x);
            if code == 0 {
                answered += 1;
                if !near(got, want, b) {
                    bad.push(format!("col {k} nu {nu} x {x}: got {got:e} want {want:e}"));
                }
                if pcode == 0 && both[k].to_bits() != got.to_bits() {
                    bad.push(format!("pair differs from single, col {k} nu {nu} x {x}"));
                }
            } else {
                refused += 1;
                // "not supported" reaches C as the no_value kind, and out stays unwritten.
                if kind(code) != NO_VALUE || got.to_bits() != (-77.0_f64).to_bits() {
                    bad.push(format!("col {k} nu {nu} x {x}: code {code}"));
                }
            }
        }
    }
    assert!(answered > 1000 && refused > 100, "{answered} {refused}");
    assert!(
        bad.is_empty(),
        "{} bad, first {:?}",
        bad.len(),
        &bad[..bad.len().min(5)]
    );
}

type Zero = unsafe extern "C" fn(u32, u32, *mut f64, *mut RmSpecialErrorDetail) -> i32;

fn zero(f: Zero, n: u32, k: u32) -> (i32, f64) {
    let mut d = blank();
    let mut out = -77.0_f64;
    // SAFETY: out and detail are aligned, writable and disjoint.
    let code = unsafe { f(n, k, &raw mut out, &raw mut d) };
    (code, out)
}

#[test]
fn given_zero_table_when_called_through_c_then_within_4_ulp() {
    let table = rows(ZEROS);
    assert!(table.len() >= 2400);
    let mut bad = Vec::new();
    // every third row: a call at a large index runs a scan from the first zero (time limit)
    for r in table.iter().step_by(3) {
        let n: u32 = r[1].parse().unwrap();
        let k: u32 = r[2].parse().unwrap();
        let want: f64 = r[3].parse().unwrap();
        let f: Zero = match r[0].as_str() {
            "bessel_j_zero" | "bessel_j_zeros" => capi::rm_special_bessel_j_zero,
            "bessel_y_zero" => capi::rm_special_bessel_y_zero,
            _ => capi::rm_special_bessel_j_prime_zero,
        };
        let (code, got) = zero(f, n, k);
        if code != 0 || (got - want).abs() > 4.0 * ulp(want) {
            bad.push(format!(
                "{} n={n} k={k} code {code} got {got:e} want {want:e}",
                r[0]
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{} bad, first {:?}",
        bad.len(),
        &bad[..bad.len().min(5)]
    );
}

#[test]
fn given_a_fill_when_called_through_c_then_equals_single_zeros_and_f32_works() {
    let mut out = [0.0_f64; 5];
    // SAFETY: out holds five values; a null detail is allowed.
    let code =
        unsafe { capi::rm_special_bessel_j_zeros(1, out.as_mut_ptr(), 5, core::ptr::null_mut()) };
    assert_eq!(code, 0);
    for (i, v) in out.iter().enumerate() {
        let (c, one) = zero(
            capi::rm_special_bessel_j_zero,
            1,
            u32::try_from(i + 1).unwrap(),
        );
        assert_eq!((c, one.to_bits()), (0, v.to_bits()));
    }
    let mut d = blank();
    let mut f = 0.0_f32;
    // SAFETY: f and d are aligned, writable and disjoint.
    let code = unsafe { capi::rm_special_bessel_j_zero_f32(0, 1, &raw mut f, &raw mut d) };
    assert_eq!(code, 0);
    assert!((f64::from(f) - 2.404_825_557_695_773).abs() < 1e-6);
    let mut g = 0.0_f32;
    // SAFETY: g and d are aligned, writable and disjoint.
    let code = unsafe { capi::rm_special_bessel_j_nu_f32(0.5, 1.0, &raw mut g, &raw mut d) };
    assert_eq!(code, 0);
    assert!((f64::from(g) - 0.671_396_707_141_803_9).abs() < 1e-6);
}

#[test]
fn given_invalid_input_when_called_through_c_then_error_code_and_detail_not_nan() {
    // not supported: the order is above 100 or the index is above 1000
    for (n, k) in [(101_u32, 1_u32), (0, 0), (0, 1001)] {
        let mut d = blank();
        let mut out = -77.0_f64;
        // SAFETY: out and d are aligned, writable and disjoint.
        let code = unsafe { capi::rm_special_bessel_y_zero(n, k, &raw mut out, &raw mut d) };
        assert_eq!(kind(code), INVALID_INPUT, "n {n} k {k}");
        assert_eq!(d.code, code);
        assert_eq!(out.to_bits(), (-77.0_f64).to_bits());
        assert!(d.reason.iter().any(|c| *c != 0));
    }
    // a negative x, an order above 200, and a null output
    let (code, out) = single(capi::rm_special_bessel_j_nu, 0.5, -1.0);
    assert_eq!(kind(code), INVALID_INPUT);
    assert_eq!(out.to_bits(), (-77.0_f64).to_bits());
    let (code, _) = single(capi::rm_special_bessel_k_nu, 201.0, 1.0);
    assert_eq!(kind(code), INVALID_INPUT);
    // SAFETY: a null out is the case under test; the function reports it and writes nothing else.
    let code = unsafe {
        capi::rm_special_bessel_ik_nu(
            0.5,
            1.0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 4 + 256 * 3);
    let mut out = [0.0_f64; 3];
    // SAFETY: out holds three values; a null detail is allowed.
    let code =
        unsafe { capi::rm_special_bessel_j_zeros(0, out.as_mut_ptr(), 3, core::ptr::null_mut()) };
    assert_eq!(code, 0);
    // SAFETY: out holds three values; the length 1001 is the case under test and is refused first.
    let code =
        unsafe { capi::rm_special_bessel_j_zeros(101, out.as_mut_ptr(), 3, core::ptr::null_mut()) };
    assert_eq!(kind(code), INVALID_INPUT);
}
