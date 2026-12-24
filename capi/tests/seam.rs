//! A method switch is not a seam: propagation through the C exports keeps the true gradient.
//! Feature: Method switch is not a seam; Limits poles and slopes (scenario names, no step module).

use ricemath_special::{
    gamma::{self, gamma as gamma_fn},
    polygamma,
};
use ricemath_special_capi::{
    self as capi, RM_SPECIAL_NOTE_NEAR_LIMIT, RM_SPECIAL_UNAVAILABLE, RmMeasured, RmMeasuredOut,
    RmSpecialErrorDetail,
};

type Prop = unsafe extern "C" fn(
    *const RmMeasured<f64>,
    *const f64,
    *mut RmMeasuredOut<f64>,
    *mut f64,
    *mut RmSpecialErrorDetail,
) -> i32;

/// Calls a C export with independent inputs; returns status, output and gradient.
fn call(f: Prop, inputs: &[(f64, f64)]) -> (i32, RmMeasuredOut<f64>, [f64; 2]) {
    let input: Vec<RmMeasured<f64>> = inputs
        .iter()
        .map(|&(value, std_dev)| RmMeasured { value, std_dev })
        .collect();
    let mut out = RmMeasuredOut {
        value: 0.0,
        std_dev: 0.0,
        note: 0,
    };
    let mut grad = [0.0; 2];
    // SAFETY: `input` has one entry per input, `out` and `grad` are writable and disjoint, and
    // the correlation and detail pointers are null.
    let status = unsafe {
        f(
            input.as_ptr(),
            core::ptr::null(),
            &raw mut out,
            grad.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    (status, out, grad)
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-300)
}

// Given a method switch inside 2 std_dev, when the C export runs, then std_dev is from the true
// gradient, there is no note and no unavailable output.
#[test]
fn method_switch_keeps_true_gradient() {
    let sd = 0.3;
    let erf_slope = |x: f64| 2.0 / core::f64::consts::PI.sqrt() * (-x * x).exp();
    let dg = |x: f64| polygamma::digamma(x).unwrap();
    let cases: [(Prop, f64, f64); 4] = [
        (
            capi::rm_special_gamma_propagate,
            10.0,
            gamma_fn(10.0).unwrap() * dg(10.0),
        ),
        (capi::rm_special_ln_gamma_propagate, 10.0, dg(10.0)),
        (capi::rm_special_erf_propagate, 2.0, erf_slope(2.0)),
        (capi::rm_special_erf_propagate, 0.5, erf_slope(0.5)),
    ];
    for (f, x, slope) in cases {
        let (status, out, grad) = call(f, &[(x, sd)]);
        assert_eq!((status, out.note), (0, 0), "x={x}");
        assert!(close(grad[0], slope, 1e-9), "x={x}: {} vs {slope}", grad[0]);
        assert!(close(out.std_dev, slope.abs() * sd, 1e-9), "x={x}");
    }
    // Two inputs: gamma_p(a, x) with x = a + 1 (series versus continued fraction).
    let (a, x) = (2.0_f64, 3.0_f64);
    let (status, out, grad) = call(capi::rm_special_gamma_p_propagate, &[(a, 0.1), (x, 0.1)]);
    assert_eq!((status, out.note), (0, 0));
    let dx = ((a - 1.0) * x.ln() - x - gamma::ln_gamma(a).unwrap()).exp();
    assert!(close(grad[1], dx, 1e-8), "{} vs {dx}", grad[1]);
    assert!(out.std_dev.is_finite() && out.std_dev > 0.0);
}

// Given zeta with s=0.1 and std_dev 0.1 (reflection shortcut inside 2 std_dev), when it runs, then
// the slope is the true slope (central difference of the plain function) and there is no warning.
#[test]
fn zeta_method_switch_keeps_true_gradient() {
    let s = 0.1;
    let p = polygamma::zeta_propagate([s], [0.1], None).unwrap();
    assert!(p.output.warning.is_none());
    let h = 1e-5;
    let fd = (polygamma::zeta(s + h).unwrap() - polygamma::zeta(s - h).unwrap()) / (2.0 * h);
    assert!(close(p.gradient[0], fd, 1e-6), "{} vs {fd}", p.gradient[0]);
}

// Given an input near its range limit, a pole, or a non-finite slope, when the C export runs, then
// the limit warns by name and the pole is unavailable.
#[test]
fn limits_and_poles_still_report() {
    let (status, out, _) = call(
        capi::rm_special_gamma_p_propagate,
        &[(2.0, 0.0), (0.01, 0.01)],
    );
    assert_eq!(status, 0);
    assert_eq!(out.note, RM_SPECIAL_NOTE_NEAR_LIMIT + 256 * 2);
    let (status, ..) = call(capi::rm_special_digamma_propagate, &[(-1.01, 0.01)]);
    assert_eq!(status, RM_SPECIAL_UNAVAILABLE);
    let (status, ..) = call(capi::rm_special_trigamma_propagate, &[(0.01, 0.01)]);
    assert_eq!(status, RM_SPECIAL_UNAVAILABLE);
}
