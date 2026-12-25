//! Replay the Fresnel, trig integral and Ei reference files through the C functions.

use ricemath_special_capi::{self as c, RmSpecialErrorDetail};

type F1 = unsafe extern "C" fn(f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;
type F2 = unsafe extern "C" fn(f64, *mut f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;

fn single(name: &str) -> Option<F1> {
    Some(match name {
        "fresnel_c" => c::rm_special_fresnel_c,
        "fresnel_s" => c::rm_special_fresnel_s,
        "fresnel_f" => c::rm_special_fresnel_f,
        "fresnel_g" => c::rm_special_fresnel_g,
        "sin_integral" => c::rm_special_sin_integral,
        "sin_integral_si" => c::rm_special_sin_integral_si,
        "cos_integral" => c::rm_special_cos_integral,
        "cos_integral_cin" => c::rm_special_cos_integral_cin,
        "sinh_integral" => c::rm_special_sinh_integral,
        "cosh_integral" => c::rm_special_cosh_integral,
        "trig_integral_f" => c::rm_special_trig_integral_f,
        "trig_integral_g" => c::rm_special_trig_integral_g,
        "expint_ein" => c::rm_special_expint_ein,
        "expint_ei" => c::rm_special_expint_ei,
        "expint_ei_scaled" => c::rm_special_expint_ei_scaled,
        "log_integral" => c::rm_special_log_integral,
        "log_integral_offset" => c::rm_special_log_integral_offset,
        _ => return None,
    })
}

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

fn eval(f: F1, x: f64) -> (i32, f64) {
    let mut out = 42.0;
    let mut detail = blank();
    // SAFETY: out and detail are writable, aligned and disjoint.
    let code = unsafe { f(x, &raw mut out, &raw mut detail) };
    (code, out)
}

#[test]
fn fresnel_trig_rows() {
    let data = include_str!("../../tests/data/fresnel_trig/fresnel_trig.tsv");
    let mut count = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let [name, x, value, zero] = f[..] else {
            panic!("bad row {line:?}");
        };
        let x: f64 = x.parse().unwrap();
        let slack = if zero == "z" { 2e-16 } else { 0.0 };
        if let Some((o1, o2)) = value.split_once(',') {
            let pair: F2 = if name == "fresnel" {
                c::rm_special_fresnel
            } else {
                c::rm_special_sin_cos_integral
            };
            let (mut a, mut b) = (0.0, 0.0);
            // SAFETY: outputs are writable, aligned and disjoint; detail is null.
            let code = unsafe { pair(x, &raw mut a, &raw mut b, core::ptr::null_mut()) };
            assert_eq!(code, 0, "{line}");
            for (got, want) in [(a, o1), (b, o2)] {
                let want: f64 = want.parse().unwrap();
                assert!(
                    (got - want).abs() <= 1e-15 * want.abs() + slack,
                    "{line}: {got:e}"
                );
            }
        } else {
            let want: f64 = value.parse().unwrap();
            let Some(f) = single(name) else {
                panic!("unknown function {name}");
            };
            let (code, got) = eval(f, x);
            assert_eq!(code, 0, "{line}");
            let floor = if want.abs() < f64::MIN_POSITIVE {
                1e-300
            } else {
                0.0
            };
            assert!(
                (got - want).abs() <= 1e-15 * want.abs() + slack + floor,
                "{line}: got {got:e}"
            );
        }
        count += 1;
    }
    assert!(count >= 3000, "{count} rows");
}

#[test]
fn ei_rows() {
    let data = include_str!("../../tests/data/ei/ei.tsv");
    let mut count = 0;
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        let [name, x, error, o, _peer, scale, k] = f[..] else {
            panic!("bad row {line:?}");
        };
        let Some(f) = single(name) else {
            panic!("unknown function {name}");
        };
        let (code, got) = eval(f, x.parse().unwrap());
        match error {
            "-" => {
                let rel = (got - o.parse::<f64>().unwrap()).abs() / scale.parse::<f64>().unwrap();
                assert_eq!(code, 0, "{line}");
                assert!(
                    rel <= k.parse::<f64>().unwrap() * f64::EPSILON,
                    "{line}: {got:e}"
                );
            }
            "-inf" => assert!(code == 0 && got == f64::NEG_INFINITY, "{line}"),
            "NoValue" => assert_eq!(code, 2, "{line}"),
            _ => assert_eq!(code, 257, "{line}"),
        }
        count += 1;
    }
    assert!(count >= 1000, "{count} rows");
}

#[test]
fn invalid_input_and_null_outputs() {
    let (code, out) = eval(c::rm_special_fresnel_c, f64::NAN);
    assert_eq!((code, out), (257, 42.0));
    let (code, out) = eval(c::rm_special_cos_integral, -1.0);
    assert_eq!((code, out), (257, 42.0));
    let mut d = blank();
    let mut b = 7.0;
    // SAFETY: the null output is the case under test; detail and b are writable.
    let code = unsafe { c::rm_special_fresnel(1.0, core::ptr::null_mut(), &raw mut b, &raw mut d) };
    assert_eq!((code, b), (4 + 512, 7.0));
    // SAFETY: as above for the second output.
    let code = unsafe {
        c::rm_special_sin_cos_integral(1.0, &raw mut b, core::ptr::null_mut(), &raw mut d)
    };
    assert_eq!(code, 4 + 768);
    let (mut a, mut b) = (1.0, 2.0);
    let (pa, pb) = (&raw mut a, &raw mut b);
    // SAFETY: NaN input; both outputs are writable and disjoint; detail is null.
    let code = unsafe { c::rm_special_fresnel(f64::NAN, pa, pb, core::ptr::null_mut()) };
    assert_eq!((code, a, b), (257, 1.0, 2.0));
}

#[test]
fn f32_forms() {
    let mut out = 0.0_f32;
    // SAFETY: out is writable; detail may be null.
    let code = unsafe { c::rm_special_expint_ei_f32(1.0, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(code, 0);
    assert!((f64::from(out) - 1.895_117_816_355_936_8).abs() < 1e-6);
}
