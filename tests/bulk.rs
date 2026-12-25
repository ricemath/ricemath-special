//! Bulk calls (`ricemath_special::bulk`): bit equality with the plain call, row status codes,
//! broadcast of a length-1 input, errors in the call itself, and parts on four threads.

use ricemath_special::Error;
use ricemath_special::bulk::{
    BatchError, FUNCTION_COUNT, STATUS_INVALID_INPUT, STATUS_OK, call_batch, call_batch_f32,
    function_id, function_info,
};

macro_rules! plain_tables {
    ($t:ty) => {{
        let one: Vec<(&'static str, fn($t) -> Result<$t, Error>)> = vec![
            ("gamma", ricemath_special::gamma::gamma),
            ("ln_gamma", ricemath_special::gamma::ln_gamma),
            ("gamma_sign", ricemath_special::gamma::gamma_sign),
            ("expint_e1", ricemath_special::incomplete_gamma::expint_e1),
            ("erf", ricemath_special::erf::erf),
            ("erfc", ricemath_special::erf::erfc),
            ("erf_inv", ricemath_special::erf_inv::erf_inv),
            ("erfc_inv", ricemath_special::erf_inv::erfc_inv),
            (
                "normal_quantile",
                ricemath_special::erf_inv::normal_quantile,
            ),
            (
                "normal_quantile_upper",
                ricemath_special::erf_inv::normal_quantile_upper,
            ),
            (
                "ln_normal_quantile",
                ricemath_special::erf_inv::ln_normal_quantile,
            ),
            ("erfcx", ricemath_special::erfcx::erfcx),
            ("dawson", ricemath_special::erfcx::dawson),
            ("erfi", ricemath_special::erfcx::erfi),
            ("ln_erfc", ricemath_special::erfcx::ln_erfc),
            ("normal_cdf", ricemath_special::erfcx::normal_cdf),
            ("ln_normal_cdf", ricemath_special::erfcx::ln_normal_cdf),
            ("bessel_j0", ricemath_special::bessel::bessel_j0),
            ("bessel_j1", ricemath_special::bessel::bessel_j1),
            ("bessel_y0", ricemath_special::bessel::bessel_y0),
            ("bessel_y1", ricemath_special::bessel::bessel_y1),
            ("bessel_i0", ricemath_special::bessel::bessel_i0),
            ("bessel_i1", ricemath_special::bessel::bessel_i1),
            ("bessel_i0e", ricemath_special::bessel::bessel_i0e),
            ("bessel_i1e", ricemath_special::bessel::bessel_i1e),
            ("bessel_k0", ricemath_special::bessel::bessel_k0),
            ("bessel_k1", ricemath_special::bessel::bessel_k1),
            ("bessel_k0e", ricemath_special::bessel::bessel_k0e),
            ("bessel_k1e", ricemath_special::bessel::bessel_k1e),
        ];
        let two: Vec<(&'static str, fn($t, $t) -> Result<$t, Error>)> = vec![
            ("gamma_ratio", ricemath_special::gamma_ratio::gamma_ratio),
            ("pochhammer", ricemath_special::gamma_ratio::pochhammer),
            ("binomial", ricemath_special::gamma_ratio::binomial),
            ("ln_binomial", ricemath_special::gamma_ratio::ln_binomial),
            (
                "ln_pochhammer",
                ricemath_special::gamma_ratio::ln_pochhammer,
            ),
            ("gamma_p_inv", ricemath_special::gamma_inv::gamma_p_inv),
            ("gamma_q_inv", ricemath_special::gamma_inv::gamma_q_inv),
            ("gamma_p", ricemath_special::incomplete_gamma::gamma_p),
            ("gamma_q", ricemath_special::incomplete_gamma::gamma_q),
            (
                "student_t_cdf",
                ricemath_special::incomplete_beta::student_t_cdf,
            ),
            ("beta", ricemath_special::beta::beta),
            ("ln_beta", ricemath_special::beta::ln_beta),
            ("bessel_i_nu", ricemath_special::bessel_real::bessel_i_nu),
            (
                "bessel_i_nu_scaled",
                ricemath_special::bessel_real::bessel_i_nu_scaled,
            ),
            ("bessel_k_nu", ricemath_special::bessel_real::bessel_k_nu),
            (
                "bessel_k_nu_scaled",
                ricemath_special::bessel_real::bessel_k_nu_scaled,
            ),
            ("bessel_j_nu", ricemath_special::bessel_real::bessel_j_nu),
            ("bessel_y_nu", ricemath_special::bessel_real::bessel_y_nu),
        ];
        (one, two)
    }};
}

fn names_of<F>(v: &[(&str, F)]) -> Vec<String> {
    v.iter().map(|(n, _)| (*n).to_string()).collect()
}

/// The reference rows: a fixed grid made by arithmetic, with negative values, zero, large
/// values and NaN, so that good and bad rows are both present.
fn rows() -> Vec<f64> {
    let mut v = vec![
        f64::NAN,
        0.0,
        -0.5,
        0.5,
        1.0,
        2.5,
        7.0,
        -3.0,
        40.0,
        1e-8,
        1e5,
    ];
    for i in 1..40 {
        v.push(f64::from(i) * 0.37 - 3.1);
    }
    v
}

fn same_bits(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn plain64() -> (
    Vec<(&'static str, fn(f64) -> Result<f64, Error>)>,
    Vec<(&'static str, fn(f64, f64) -> Result<f64, Error>)>,
) {
    plain_tables!(f64)
}

fn plain32() -> (
    Vec<(&'static str, fn(f32) -> Result<f32, Error>)>,
    Vec<(&'static str, fn(f32, f32) -> Result<f32, Error>)>,
) {
    plain_tables!(f32)
}

#[test]
fn table_matches_the_plain_function_names() {
    let (one, two) = plain64();
    let mut names = names_of(&one);
    names.extend(names_of(&two));
    names.sort();
    let mut table: Vec<String> = (0..FUNCTION_COUNT)
        .map(|i| function_info(i).unwrap().name.to_string())
        .collect();
    table.sort();
    assert_eq!(names, table);
    assert_eq!(FUNCTION_COUNT, names.len());
    for id in 0..FUNCTION_COUNT {
        let info = function_info(id).unwrap();
        assert_eq!(info.id, id);
        assert_eq!(function_id(info.name), Some(id));
        assert_eq!(info.outputs, ["value"]);
    }
    assert!(function_info(FUNCTION_COUNT).is_none());
}

/// Bit equality for every function, f64 and f32, with the status of each row.
#[test]
fn every_function_has_the_bits_of_the_plain_call() {
    let x = rows();
    let n = x.len();
    let y: Vec<f64> = x.iter().rev().copied().collect();
    let (one, two) = plain64();
    for (name, f) in &one {
        let id = function_id(name).unwrap();
        let mut out = vec![0.0; n];
        let mut st = vec![-1; n];
        call_batch(id, &[&x], &mut [&mut out[..]], &mut st).unwrap();
        for i in 0..n {
            check64(f(x[i]), out[i], st[i], name);
        }
    }
    for (name, f) in &two {
        let id = function_id(name).unwrap();
        let mut out = vec![0.0; n];
        let mut st = vec![-1; n];
        call_batch(id, &[&x, &y], &mut [&mut out[..]], &mut st).unwrap();
        for i in 0..n {
            check64(f(x[i], y[i]), out[i], st[i], name);
        }
    }
    let x32: Vec<f32> = x.iter().map(|v| *v as f32).collect();
    let y32: Vec<f32> = y.iter().map(|v| *v as f32).collect();
    let (one, two) = plain32();
    for (name, f) in &one {
        let id = function_id(name).unwrap();
        let mut out = vec![0.0_f32; n];
        let mut st = vec![-1; n];
        call_batch_f32(id, &[&x32], &mut [&mut out[..]], &mut st).unwrap();
        for i in 0..n {
            check32(f(x32[i]), out[i], st[i], name);
        }
    }
    for (name, f) in &two {
        let id = function_id(name).unwrap();
        let mut out = vec![0.0_f32; n];
        let mut st = vec![-1; n];
        call_batch_f32(id, &[&x32, &y32], &mut [&mut out[..]], &mut st).unwrap();
        for i in 0..n {
            check32(f(x32[i], y32[i]), out[i], st[i], name);
        }
    }
}

fn check64(plain: Result<f64, Error>, got: f64, status: i32, name: &str) {
    match plain {
        Ok(v) => {
            assert!(same_bits(v, got), "{name}: {v} vs {got}");
            assert_eq!(status, STATUS_OK, "{name}");
        }
        Err(_) => {
            assert!(got.is_nan(), "{name}");
            assert_ne!(status, 0, "{name}");
        }
    }
}

fn check32(plain: Result<f32, Error>, got: f32, status: i32, name: &str) {
    match plain {
        Ok(v) => {
            assert!(
                v.to_bits() == got.to_bits() || (v.is_nan() && got.is_nan()),
                "{name}"
            );
            assert_eq!(status, STATUS_OK, "{name}");
        }
        Err(_) => {
            assert!(got.is_nan(), "{name}");
            assert_ne!(status, 0, "{name}");
        }
    }
}

/// One bad row: NaN and a status that is not 0; the others have the plain bits.
#[test]
fn a_bad_row_does_not_stop_the_call() {
    let id = function_id("erf_inv").unwrap();
    let p = [0.1, 0.2, 7.0, 0.3];
    let mut out = [0.0; 4];
    let mut st = [-1; 4];
    call_batch(id, &[&p], &mut [&mut out[..]], &mut st).unwrap();
    assert!(out[2].is_nan());
    assert_eq!(st, [0, 0, STATUS_INVALID_INPUT, 0]);
    for i in [0, 1, 3] {
        assert_eq!(
            out[i].to_bits(),
            ricemath_special::erf_inv(p[i]).unwrap().to_bits()
        );
    }
}

/// Each kind of plain error has its own code, and the codes are documented ones.
#[test]
fn each_error_kind_has_its_own_code() {
    use ricemath_special::bulk::{STATUS_NO_CONVERGENCE, STATUS_NO_VALUE, status_code};
    let codes = [
        status_code(&Error::InvalidInput {
            name: "x",
            reason: "r",
        }),
        status_code(&Error::NoValue { reason: "r" }),
        status_code(&Error::NoConvergence { reason: "r" }),
    ];
    assert_eq!(
        codes,
        [STATUS_INVALID_INPUT, STATUS_NO_VALUE, STATUS_NO_CONVERGENCE]
    );
    assert_eq!(codes, [1, 2, 3]);
    // gamma(0) is a pole: NoValue.
    let id = function_id("gamma").unwrap();
    let mut out = [0.0];
    let mut st = [-1];
    call_batch(id, &[&[0.0]], &mut [&mut out[..]], &mut st).unwrap();
    assert_eq!(st[0], STATUS_NO_VALUE);
}

#[test]
fn an_input_of_length_one_is_used_for_every_row() {
    let id = function_id("gamma_p").unwrap();
    let x = [0.5, 1.0, 2.0, 4.0, 8.0];
    let a = [2.5];
    let mut out = [0.0; 5];
    let mut st = [-1; 5];
    call_batch(id, &[&a, &x], &mut [&mut out[..]], &mut st).unwrap();
    for i in 0..5 {
        let want = ricemath_special::gamma_p(2.5_f64, x[i]).unwrap();
        assert_eq!(out[i].to_bits(), want.to_bits());
        assert_eq!(st[i], 0);
    }
    // Both inputs of length 1 and one row.
    let mut o1 = [0.0];
    let mut s1 = [-1];
    call_batch(id, &[&[2.5], &[1.0]], &mut [&mut o1[..]], &mut s1).unwrap();
    assert_eq!(o1[0].to_bits(), out[1].to_bits());
}

/// An error in the call is found before any value or status is written.
#[test]
fn an_error_in_the_call_writes_nothing() {
    let x = [1.0, 2.0, 3.0];
    let mut out = [7.0; 3];
    let mut st = [9; 3];
    let id = function_id("erf").unwrap();
    assert_eq!(
        call_batch(FUNCTION_COUNT, &[&x], &mut [&mut out[..]], &mut st),
        Err(BatchError::UnknownFunction)
    );
    assert_eq!(
        call_batch(id, &[&x[..2]], &mut [&mut out[..]], &mut st),
        Err(BatchError::Length)
    );
    assert_eq!(
        call_batch(id, &[&x, &x], &mut [&mut out[..]], &mut st),
        Err(BatchError::InputCount)
    );
    assert_eq!(
        call_batch(id, &[&x], &mut [], &mut st),
        Err(BatchError::OutputCount)
    );
    let mut short = [7.0; 2];
    assert_eq!(
        call_batch(id, &[&x], &mut [&mut short[..]], &mut st),
        Err(BatchError::Length)
    );
    assert_eq!(
        call_batch(id, &[&x], &mut [&mut out[..]], &mut st[..2]),
        Err(BatchError::Length)
    );
    assert_eq!(out, [7.0; 3]);
    assert_eq!(st, [9; 3]);
    assert_eq!(short, [7.0; 2]);
    let mut o32 = [7.0_f32; 3];
    assert_eq!(
        call_batch_f32(
            FUNCTION_COUNT + 5,
            &[&[1.0_f32; 3]],
            &mut [&mut o32[..]],
            &mut st
        ),
        Err(BatchError::UnknownFunction)
    );
    assert_eq!(o32, [7.0; 3]);
}

/// Four parts on four threads equal one call, bit for bit.
#[test]
fn four_threads_equal_one_call() {
    let n = 1003;
    let x: Vec<f64> = (0..n).map(|i| f64::from(i) * 0.013 - 2.0).collect();
    let y: Vec<f64> = (0..n).map(|i| f64::from(i % 17) * 0.4 + 0.1).collect();
    for name in ["bessel_j_nu", "gamma_p", "erfcx", "ln_gamma"] {
        let id = function_id(name).unwrap();
        let two = function_info(id).unwrap().inputs.len() == 2;
        let cols: Vec<&[f64]> = if two { vec![&y, &x] } else { vec![&x] };
        let mut whole = vec![0.0; n as usize];
        let mut whole_st = vec![0; n as usize];
        call_batch(id, &cols, &mut [&mut whole[..]], &mut whole_st).unwrap();
        let mut parts = vec![0.0; n as usize];
        let mut parts_st = vec![0; n as usize];
        let size = (n as usize).div_ceil(4);
        std::thread::scope(|s| {
            let jobs = parts.chunks_mut(size).zip(parts_st.chunks_mut(size));
            for (k, (o, st)) in jobs.enumerate() {
                let cols: Vec<&[f64]> = cols
                    .iter()
                    .map(|c| &c[k * size..k * size + o.len()])
                    .collect();
                s.spawn(move || {
                    call_batch(id, &cols, &mut [o], st).unwrap();
                });
            }
        });
        assert_eq!(whole_st, parts_st, "{name}");
        for i in 0..n as usize {
            assert!(same_bits(whole[i], parts[i]), "{name} row {i}");
        }
    }
}
