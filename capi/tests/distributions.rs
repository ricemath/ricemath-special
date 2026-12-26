//! Given the distribution reference table, when each C export runs, then it meets the row tolerance
//! of the Rust test, and one invalid input gives status kind 1.
#![expect(
    clippy::panic,
    clippy::unwrap_used,
    clippy::multiple_unsafe_ops_per_block,
    reason = "test code"
)]
use ricemath_special_capi as c;

const DATA: &str = include_str!("../../tests/data/distributions/distributions.tsv");

type Detail = *mut c::RmSpecialErrorDetail;
type F2 = unsafe extern "C" fn(f64, f64, *mut f64, Detail) -> i32;
type F3 = unsafe extern "C" fn(f64, f64, f64, *mut f64, Detail) -> i32;

fn run(f: &str, a: f64, b: f64, c3: f64) -> (i32, f64) {
    let two: Option<F2> = match f {
        "chi2_cdf" => Some(c::rm_special_chi2_cdf),
        "chi2_sf" => Some(c::rm_special_chi2_sf),
        "chi_square_quantile" => Some(c::rm_special_chi_square_quantile),
        "chi_square_quantile_upper" => Some(c::rm_special_chi_square_quantile_upper),
        "poisson_cdf" => Some(c::rm_special_poisson_cdf),
        "poisson_sf" => Some(c::rm_special_poisson_sf),
        "student_t_sf" => Some(c::rm_special_student_t_sf),
        "student_t_ppf" => Some(c::rm_special_student_t_ppf),
        "student_t_two_sided_quantile" => Some(c::rm_special_student_t_two_sided_quantile),
        _ => None,
    };
    let three: Option<F3> = match f {
        "gamma_dist_cdf" => Some(c::rm_special_gamma_dist_cdf),
        "gamma_dist_sf" => Some(c::rm_special_gamma_dist_sf),
        "gamma_dist_quantile" => Some(c::rm_special_gamma_dist_quantile),
        "f_quantile" => Some(c::rm_special_f_quantile),
        "f_quantile_upper" => Some(c::rm_special_f_quantile_upper),
        "binomial_sf" => Some(c::rm_special_binomial_sf),
        "neg_binomial_cdf" => Some(c::rm_special_neg_binomial_cdf),
        _ => None,
    };
    let mut out = 42.0_f64;
    // SAFETY: out is aligned and writable; a null detail is allowed.
    let code = unsafe {
        match (two, three) {
            (Some(g), _) => g(a, b, &raw mut out, core::ptr::null_mut()),
            (_, Some(g)) => g(a, b, c3, &raw mut out, core::ptr::null_mut()),
            _ => panic!("unknown function {f}"),
        }
    };
    (code, out)
}

fn num(s: &str) -> f64 {
    if s == "-" { 0.5 } else { s.parse().unwrap() }
}

#[test]
fn c_exports_replay_reference_rows() {
    let mut rows = 0;
    for line in DATA
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        let (name, a, b, c3) = (f[0], num(f[1]), num(f[2]), num(f[3]));
        let (code, out) = run(name, a, b, c3);
        if f[7] != "-" {
            assert_eq!(code & 255, 1, "{line}");
            assert_eq!(out, 42.0, "{line}: out written on error");
            continue;
        }
        let want: f64 = f[4].parse().unwrap();
        let tol: f64 = f[6].parse().unwrap();
        assert_eq!(code, 0, "{line}");
        let err = if want == 0.0 {
            out.abs()
        } else {
            ((out - want) / want).abs()
        };
        assert!(err <= tol, "{line}: got {out:e} err {err:e} tol {tol:e}");
        rows += 1;
    }
    assert!(rows > 100, "rows {rows}");
}

#[test]
fn c_exports_reject_invalid_input_and_null_out() {
    let (code, out) = run("chi2_cdf", 1.0, -1.0, 0.0);
    assert_eq!(code & 255, 1);
    assert_eq!(out, 42.0);
    // SAFETY: a null out is explicitly accepted and reported.
    let code = unsafe {
        c::rm_special_binomial_sf(1.0, 4.0, 0.5, core::ptr::null_mut(), core::ptr::null_mut())
    };
    assert_eq!(code & 255, 4);
    let mut out = 0.0_f32;
    // SAFETY: out is aligned and writable.
    let code =
        unsafe { c::rm_special_poisson_cdf_f32(2.0, 3.0, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(code, 0);
    assert!((f64::from(out) - 0.423_190_08).abs() < 1e-6);
}
