//! Replay the complex zeta reference files through the C functions (read in place).

use ricemath_special_capi::{self as c, RmSpecialErrorDetail};

const DATA: &str = include_str!("../../tests/data/zeta_complex/zeta_complex.tsv");
const CHARS: &str = include_str!("../../tests/data/zeta_complex/dirichlet_characters.tsv");

fn rows(name: &str) -> Vec<Vec<f64>> {
    DATA.lines()
        .chain(CHARS.lines())
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .filter(|l| l.split('\t').next() == Some(name))
        .map(|l| l.split('\t').skip(1).map(|v| v.parse().unwrap()).collect())
        .collect()
}

fn rel(got: [f64; 2], r: &[f64]) -> f64 {
    f64::hypot(got[0] - r[4], got[1] - r[5]) / f64::max(1.0, f64::hypot(r[4], r[5]))
}

fn detail() -> RmSpecialErrorDetail {
    // SAFETY: the struct holds only integers and byte arrays; all zero is valid.
    unsafe { core::mem::zeroed() }
}

#[test]
fn zeta_complex_and_hurwitz() {
    for r in rows("zeta_complex") {
        let mut out = [0.0; 2];
        // SAFETY: out holds two values; detail may be null.
        let code = unsafe {
            c::rm_special_zeta_complex(r[0], r[1], out.as_mut_ptr(), core::ptr::null_mut())
        };
        assert_eq!(code, 0);
        assert!(rel(out, &r) < 1e-9, "{r:?}");
    }
    for r in rows("hurwitz_zeta_complex") {
        let mut out = [0.0; 2];
        // SAFETY: out holds two values; detail may be null.
        let code = unsafe {
            c::rm_special_hurwitz_zeta_complex(
                r[0],
                r[1],
                r[2],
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
}

#[test]
fn real_valued_functions() {
    for r in rows("riemann_siegel_theta") {
        let mut v = 0.0;
        // SAFETY: v is writable.
        assert_eq!(
            unsafe { c::rm_special_riemann_siegel_theta(r[0], &mut v, core::ptr::null_mut()) },
            0
        );
        assert!((v - r[4]).abs() / f64::max(1.0, r[4].abs()) < 1e-10);
    }
    for r in rows("hardy_z") {
        let mut v = 0.0;
        // SAFETY: v is writable.
        assert_eq!(
            unsafe { c::rm_special_hardy_z(r[0], &mut v, core::ptr::null_mut()) },
            0
        );
        assert!(
            (v - r[4]).abs() < if r[0] < 1e4 { 1e-9 } else { 5e-8 },
            "t = {}",
            r[0]
        );
    }
    for r in rows("gram_point") {
        let mut v = 0.0;
        // SAFETY: v is writable.
        assert_eq!(
            unsafe { c::rm_special_gram_point(r[0] as i32, &mut v, core::ptr::null_mut()) },
            0
        );
        assert!((v - r[4]).abs() < 1e-8);
    }
    for r in rows("zeta_zero") {
        let mut v = 0.0;
        // SAFETY: v is writable.
        assert_eq!(
            unsafe { c::rm_special_zeta_zero(r[0] as u32, &mut v, core::ptr::null_mut()) },
            0
        );
        assert!((v - r[4]).abs() < 1e-7, "n = {}", r[0]);
    }
    for r in rows("stieltjes_gamma") {
        let mut v = 0.0;
        // SAFETY: v is writable.
        assert_eq!(
            unsafe { c::rm_special_stieltjes_gamma(r[0] as u32, &mut v, core::ptr::null_mut()) },
            0
        );
        assert!((v - r[4]).abs() <= 1e-15 * f64::max(1.0, r[4].abs()));
    }
}

#[test]
fn dirichlet() {
    for r in rows("dirichlet_l") {
        let mut out = [0.0; 2];
        // SAFETY: out holds two values.
        let code = unsafe {
            c::rm_special_dirichlet_l(
                r[2],
                r[3],
                r[0] as u32,
                r[1] as u32,
                out.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert!(rel(out, &r) < 1e-9, "{r:?}");
    }
    for r in rows("dirichlet_value") {
        let mut out = [0.0; 2];
        // SAFETY: out holds two values.
        let code = unsafe {
            c::rm_special_dirichlet_character_value(
                r[0] as u32,
                r[1] as u32,
                r[2] as u32,
                out.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert!(f64::hypot(out[0] - r[4], out[1] - r[5]) < 1e-14);
    }
    for r in rows("dirichlet_props") {
        let mut p = [0_u32; 4];
        // SAFETY: p holds four values.
        let code = unsafe {
            c::rm_special_dirichlet_character_info(
                r[0] as u32,
                r[1] as u32,
                p.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert_eq!(p[0] == 1, r[5] > 0.5);
        assert_eq!(p[1] == 1, r[4] > 0.5);
        assert_eq!([p[2], p[3]], [r[2] as u32, r[3] as u32]);
    }
}

#[test]
fn invalid_input_gives_an_error_detail() {
    let mut out = [7.0; 2];
    let mut d = detail();
    // SAFETY: out holds two values; d is a valid struct.
    let code = unsafe { c::rm_special_zeta_complex(0.5, 1.0e9, out.as_mut_ptr(), &mut d) };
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
