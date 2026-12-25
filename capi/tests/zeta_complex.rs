//! Replay the complex zeta reference files through the C functions (read in place).

use ricemath_special_capi::{self as c, RmSpecialErrorDetail};

type TestResult = Result<(), Box<dyn core::error::Error>>;

const DATA: &str = include_str!("../../tests/data/zeta_complex/zeta_complex.tsv");
const CHARS: &str = include_str!("../../tests/data/zeta_complex/dirichlet_characters.tsv");

fn rows(name: &str) -> Result<Vec<Vec<f64>>, core::num::ParseFloatError> {
    DATA.lines()
        .chain(CHARS.lines())
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .filter(|l| l.split('\t').next() == Some(name))
        .map(|l| l.split('\t').skip(1).map(str::parse).collect())
        .collect()
}

/// Column `k` of a row; NaN when absent so that a comparison fails.
fn at(r: &[f64], k: usize) -> f64 {
    r.get(k).copied().unwrap_or(f64::NAN)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "reference columns hold small non-negative integers"
)]
fn uint(r: &[f64], k: usize) -> u32 {
    at(r, k) as u32
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "reference columns hold small integers"
)]
fn int(r: &[f64], k: usize) -> i32 {
    at(r, k) as i32
}

fn rel(got: [f64; 2], r: &[f64]) -> f64 {
    f64::hypot(got[0] - at(r, 4), got[1] - at(r, 5)) / f64::max(1.0, f64::hypot(at(r, 4), at(r, 5)))
}

fn real(
    f: unsafe extern "C" fn(f64, *mut f64, *mut RmSpecialErrorDetail) -> i32,
    x: f64,
) -> (i32, f64) {
    let mut v = 0.0;
    // SAFETY: v is writable; the detail pointer may be null.
    let code = unsafe { f(x, &raw mut v, core::ptr::null_mut()) };
    (code, v)
}

fn real_u(
    f: unsafe extern "C" fn(u32, *mut f64, *mut RmSpecialErrorDetail) -> i32,
    n: u32,
) -> (i32, f64) {
    let mut v = 0.0;
    // SAFETY: v is writable; the detail pointer may be null.
    let code = unsafe { f(n, &raw mut v, core::ptr::null_mut()) };
    (code, v)
}

#[test]
fn zeta_complex_and_hurwitz() -> TestResult {
    for r in rows("zeta_complex")? {
        let mut out = [0.0; 2];
        // SAFETY: out holds two values; detail may be null.
        let code = unsafe {
            c::rm_special_zeta_complex(
                at(&r, 0),
                at(&r, 1),
                out.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert!(rel(out, &r) < 1e-9, "{r:?}");
    }
    for r in rows("hurwitz_zeta_complex")? {
        let mut out = [0.0; 2];
        // SAFETY: out holds two values; detail may be null.
        let code = unsafe {
            c::rm_special_hurwitz_zeta_complex(
                at(&r, 0),
                at(&r, 1),
                at(&r, 2),
                out.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert!(rel(out, &r) < 1e-10, "{r:?}");
    }
    let mut out = [0.0_f32; 2];
    // SAFETY: out holds two values.
    let code = unsafe {
        c::rm_special_zeta_complex_f32(0.5, 14.1347, out.as_mut_ptr(), core::ptr::null_mut())
    };
    assert_eq!(code, 0);
    assert!(out[0].abs() < 1e-3 && out[1].abs() < 1e-3);
    Ok(())
}

#[test]
fn real_valued_functions() -> TestResult {
    for r in rows("riemann_siegel_theta")? {
        let (code, v) = real(c::rm_special_riemann_siegel_theta, at(&r, 0));
        assert_eq!(code, 0);
        assert!((v - at(&r, 4)).abs() / f64::max(1.0, at(&r, 4).abs()) < 1e-10);
    }
    for r in rows("hardy_z")? {
        let (code, v) = real(c::rm_special_hardy_z, at(&r, 0));
        assert_eq!(code, 0);
        let tol = if at(&r, 0) < 1e4 { 1e-9 } else { 5e-8 };
        assert!((v - at(&r, 4)).abs() < tol, "t = {}", at(&r, 0));
    }
    for r in rows("gram_point")? {
        let mut v = 0.0;
        // SAFETY: v is writable.
        let code =
            unsafe { c::rm_special_gram_point(int(&r, 0), &raw mut v, core::ptr::null_mut()) };
        assert_eq!(code, 0);
        assert!((v - at(&r, 4)).abs() < 1e-8);
    }
    for r in rows("zeta_zero")? {
        let (code, v) = real_u(c::rm_special_zeta_zero, uint(&r, 0));
        assert_eq!(code, 0);
        assert!((v - at(&r, 4)).abs() < 1e-7, "n = {}", at(&r, 0));
    }
    for r in rows("stieltjes_gamma")? {
        let (code, v) = real_u(c::rm_special_stieltjes_gamma, uint(&r, 0));
        assert_eq!(code, 0);
        assert!((v - at(&r, 4)).abs() <= 1e-15 * f64::max(1.0, at(&r, 4).abs()));
    }
    Ok(())
}

#[test]
fn dirichlet() -> TestResult {
    for r in rows("dirichlet_l")? {
        let mut out = [0.0; 2];
        // SAFETY: out holds two values.
        let code = unsafe {
            c::rm_special_dirichlet_l(
                at(&r, 2),
                at(&r, 3),
                uint(&r, 0),
                uint(&r, 1),
                out.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert!(rel(out, &r) < 1e-9, "{r:?}");
    }
    for r in rows("dirichlet_value")? {
        let mut out = [0.0; 2];
        // SAFETY: out holds two values.
        let code = unsafe {
            c::rm_special_dirichlet_character_value(
                uint(&r, 0),
                uint(&r, 1),
                uint(&r, 2),
                out.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert!(f64::hypot(out[0] - at(&r, 4), out[1] - at(&r, 5)) < 1e-14);
    }
    for r in rows("dirichlet_props")? {
        let mut p = [0_u32; 4];
        // SAFETY: p holds four values.
        let code = unsafe {
            c::rm_special_dirichlet_character_info(
                uint(&r, 0),
                uint(&r, 1),
                p.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert_eq!(p[0] == 1, at(&r, 5) > 0.5);
        assert_eq!(p[1] == 1, at(&r, 4) > 0.5);
        assert_eq!([p[2], p[3]], [uint(&r, 2), uint(&r, 3)]);
    }
    Ok(())
}

fn blank() -> RmSpecialErrorDetail {
    // SAFETY: the struct holds only integers and byte arrays; all zero is valid.
    unsafe { core::mem::zeroed() }
}

#[test]
fn invalid_input_gives_an_error_detail() {
    let mut out = [7.0; 2];
    let mut d = blank();
    // SAFETY: out holds two values; d is a valid struct.
    let code = unsafe { c::rm_special_zeta_complex(0.5, 1.0e9, out.as_mut_ptr(), &raw mut d) };
    assert_eq!(code & 255, c::RM_SPECIAL_INVALID_INPUT);
    assert_eq!(out, [7.0; 2]);
    // SAFETY: out holds two values; the character is not valid (q = 0).
    let code = unsafe {
        c::rm_special_dirichlet_l(2.0, 0.0, 0, 1, out.as_mut_ptr(), core::ptr::null_mut())
    };
    assert_ne!(code, 0);
    // SAFETY: a null out is reported, not written.
    let code = unsafe { c::rm_special_hardy_z(1.0, core::ptr::null_mut(), core::ptr::null_mut()) };
    assert_eq!(code & 255, c::RM_SPECIAL_NULL_POINTER);
}
