//! Replays the reference rows of the newer functions through the C `_u` and `_propagate` exports.
//! The inputs come from the reference tables in `tests/data/`; no value is typed here.
//! The value of each measured call has the bits of the plain call. The deviation of `_u` agrees
//! with the one of `_propagate` (where the library has one) within a relative 1e-9.

use ricemath_special::Float;
use ricemath_special_capi::{
    self as capi, RmMeasured as M, RmMeasuredOut as O, RmSpecialErrorDetail as D,
};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/data/");
const ROWS: usize = 6;

struct Spec {
    name: &'static str,
    file: &'static str,
    arity: usize,
    exact: usize,
}

type PlainFn<'a, T> = &'a dyn Fn(&[T], &mut T, &mut D) -> i32;
type MeasFn<'a, T> = &'a dyn Fn(&[M<T>], &mut O<T>, &mut D) -> i32;
type PropFn<'a, T> = Option<&'a dyn Fn(&[M<T>], &mut O<T>, &mut [T], &mut D) -> i32>;

fn blank() -> D {
    D {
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

// The input points of the reference rows of one function.
fn points(spec: &Spec) -> Vec<Vec<f64>> {
    let text = std::fs::read_to_string(format!("{ROOT}{}", spec.file)).unwrap_or_default();
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.first() != Some(&spec.name) {
            continue;
        }
        let Some(cols) = f.get(1..) else { continue };
        let first = cols.first().copied().unwrap_or("");
        let groups: Vec<Vec<&str>> = if spec.file.starts_with("hyp") {
            first.split(';').map(|g| g.split(',').collect()).collect()
        } else if spec.file == "stable.dat" {
            vec![first.split(',').collect()]
        } else {
            vec![cols.to_vec()]
        };
        for g in groups {
            let p: Vec<f64> = g
                .iter()
                .take(spec.arity)
                .filter_map(|t| t.parse().ok())
                .collect();
            if p.len() == spec.arity {
                out.push(p);
            }
        }
    }
    let step = (out.len() / ROWS).max(1);
    out.into_iter().step_by(step).take(ROWS).collect()
}

fn replay<T: Float>(
    spec: &Spec,
    plain: PlainFn<'_, T>,
    meas: MeasFn<'_, T>,
    prop: PropFn<'_, T>,
) -> usize {
    let mut done = 0;
    let rows = points(spec);
    for p in &rows {
        let v: Vec<T> = p.iter().map(|x| T::from_f64(*x)).collect();
        let mut d = blank();
        let mut o = T::ZERO;
        if plain(&v, &mut o, &mut d) != 0 {
            continue;
        }
        let sd = |i: usize, x: T| {
            if i < spec.exact {
                T::ZERO
            } else {
                T::from_f64(1e-3 * x.to_f64().abs().max(1e-3))
            }
        };
        for scale in [0.0, 1.0] {
            let m: Vec<M<T>> = v
                .iter()
                .enumerate()
                .map(|(i, x)| M {
                    value: *x,
                    std_dev: T::from_f64(sd(i, *x).to_f64() * scale),
                })
                .collect();
            let mut u = O {
                value: T::ZERO,
                std_dev: T::ZERO,
                note: 0,
            };
            let st = meas(&m, &mut u, &mut d);
            if st == capi::RM_SPECIAL_UNAVAILABLE || st == capi::RM_SPECIAL_NO_VALUE {
                continue;
            }
            assert_eq!(st, 0, "{} {p:?} scale {scale}", spec.name);
            assert_eq!(
                u.value.to_f64().to_bits(),
                o.to_f64().to_bits(),
                "{} {p:?}",
                spec.name
            );
            if scale == 0.0 {
                assert_eq!(
                    u.std_dev.to_f64(),
                    0.0,
                    "{} {p:?} zero deviation",
                    spec.name
                );
            }
            if let Some(f) = prop {
                let mut w = O {
                    value: T::ZERO,
                    std_dev: T::ZERO,
                    note: 0,
                };
                let mut g = vec![T::ZERO; m.len()];
                let st = f(&m, &mut w, &mut g, &mut d);
                if st == capi::RM_SPECIAL_UNAVAILABLE || st == capi::RM_SPECIAL_NO_VALUE {
                    continue;
                }
                assert_eq!(st, 0, "{} {p:?} propagate", spec.name);
                assert_eq!(
                    w.value.to_f64().to_bits(),
                    o.to_f64().to_bits(),
                    "{} {p:?}",
                    spec.name
                );
                let (a, b) = (u.std_dev.to_f64(), w.std_dev.to_f64());
                assert!(
                    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()) + 1e-300,
                    "{} {p:?}: {a} vs {b}",
                    spec.name
                );
            }
            done += 1;
        }
    }
    done
}

fn at<T: Copy>(s: &[T], i: usize) -> T {
    s.get(i)
        .copied()
        .unwrap_or_else(|| panic!("missing input {i}"))
}

// One replay of a function in one precision. Each unsafe call passes valid, disjoint pointers.
macro_rules! rp {
    ($t:ty, $name:literal, $file:literal, [$($i:literal),+], $ex:literal, $plain:ident, $meas:ident, $prop:tt) => {
        replay::<$t>(
            &Spec { name: $name, file: $file, arity: [$($i),+].len(), exact: $ex },
            &|v: &[$t], o: &mut $t, d: &mut D| {
                // SAFETY: o and d are valid, disjoint and writable.
                unsafe { capi::$plain($(at(v, $i),)+ o, d) }
            },
            &|m: &[M<$t>], o: &mut O<$t>, d: &mut D| {
                // SAFETY: o and d are valid, disjoint and writable.
                unsafe { capi::$meas($(at(m, $i),)+ o, d) }
            },
            rp!(@prop $t, $prop),
        )
    };
    (@prop $t:ty, none) => { None };
    (@prop $t:ty, $prop:ident) => {
        Some(&|m: &[M<$t>], o: &mut O<$t>, g: &mut [$t], d: &mut D| {
            // SAFETY: m holds the inputs, g one gradient value per input; all pointers are disjoint.
            unsafe { capi::$prop(m.as_ptr(), core::ptr::null(), o, g.as_mut_ptr(), d) }
        })
    };
}

// Given the reference rows of each newer function, when they are replayed through the C measured
// calls in both precisions, then the values have the bits of the plain call and the deviations agree.
fn first_half() -> usize {
    let mut n = 0;
    n += rp!(
        f64,
        "sin_integral",
        "fresnel_trig/fresnel_trig.tsv",
        [0],
        0,
        rm_special_sin_integral,
        rm_special_sin_integral_u,
        rm_special_sin_integral_propagate
    );
    n += rp!(
        f32,
        "sin_integral",
        "fresnel_trig/fresnel_trig.tsv",
        [0],
        0,
        rm_special_sin_integral_f32,
        rm_special_sin_integral_u_f32,
        rm_special_sin_integral_propagate_f32
    );
    n += rp!(
        f64,
        "cos_integral",
        "fresnel_trig/fresnel_trig.tsv",
        [0],
        0,
        rm_special_cos_integral,
        rm_special_cos_integral_u,
        rm_special_cos_integral_propagate
    );
    n += rp!(
        f32,
        "cos_integral",
        "fresnel_trig/fresnel_trig.tsv",
        [0],
        0,
        rm_special_cos_integral_f32,
        rm_special_cos_integral_u_f32,
        rm_special_cos_integral_propagate_f32
    );
    n += rp!(
        f64,
        "sinh_integral",
        "fresnel_trig/fresnel_trig.tsv",
        [0],
        0,
        rm_special_sinh_integral,
        rm_special_sinh_integral_u,
        rm_special_sinh_integral_propagate
    );
    n += rp!(
        f32,
        "sinh_integral",
        "fresnel_trig/fresnel_trig.tsv",
        [0],
        0,
        rm_special_sinh_integral_f32,
        rm_special_sinh_integral_u_f32,
        rm_special_sinh_integral_propagate_f32
    );
    n += rp!(
        f64,
        "cosh_integral",
        "fresnel_trig/fresnel_trig.tsv",
        [0],
        0,
        rm_special_cosh_integral,
        rm_special_cosh_integral_u,
        rm_special_cosh_integral_propagate
    );
    n += rp!(
        f32,
        "cosh_integral",
        "fresnel_trig/fresnel_trig.tsv",
        [0],
        0,
        rm_special_cosh_integral_f32,
        rm_special_cosh_integral_u_f32,
        rm_special_cosh_integral_propagate_f32
    );
    n += rp!(
        f64,
        "fresnel_c",
        "fresnel_trig/fresnel_trig.tsv",
        [0],
        0,
        rm_special_fresnel_c,
        rm_special_fresnel_c_u,
        rm_special_fresnel_c_propagate
    );
    n += rp!(
        f32,
        "fresnel_c",
        "fresnel_trig/fresnel_trig.tsv",
        [0],
        0,
        rm_special_fresnel_c_f32,
        rm_special_fresnel_c_u_f32,
        rm_special_fresnel_c_propagate_f32
    );
    n += rp!(
        f64,
        "fresnel_s",
        "fresnel_trig/fresnel_trig.tsv",
        [0],
        0,
        rm_special_fresnel_s,
        rm_special_fresnel_s_u,
        rm_special_fresnel_s_propagate
    );
    n += rp!(
        f32,
        "fresnel_s",
        "fresnel_trig/fresnel_trig.tsv",
        [0],
        0,
        rm_special_fresnel_s_f32,
        rm_special_fresnel_s_u_f32,
        rm_special_fresnel_s_propagate_f32
    );
    n += rp!(
        f64,
        "expint_ein",
        "ei/ei.tsv",
        [0],
        0,
        rm_special_expint_ein,
        rm_special_expint_ein_u,
        rm_special_expint_ein_propagate
    );
    n += rp!(
        f32,
        "expint_ein",
        "ei/ei.tsv",
        [0],
        0,
        rm_special_expint_ein_f32,
        rm_special_expint_ein_u_f32,
        rm_special_expint_ein_propagate_f32
    );
    n += rp!(
        f64,
        "expint_ei",
        "ei/ei.tsv",
        [0],
        0,
        rm_special_expint_ei,
        rm_special_expint_ei_u,
        rm_special_expint_ei_propagate
    );
    n += rp!(
        f32,
        "expint_ei",
        "ei/ei.tsv",
        [0],
        0,
        rm_special_expint_ei_f32,
        rm_special_expint_ei_u_f32,
        rm_special_expint_ei_propagate_f32
    );
    n += rp!(
        f64,
        "expint_ei_scaled",
        "ei/ei.tsv",
        [0],
        0,
        rm_special_expint_ei_scaled,
        rm_special_expint_ei_scaled_u,
        rm_special_expint_ei_scaled_propagate
    );
    n += rp!(
        f32,
        "expint_ei_scaled",
        "ei/ei.tsv",
        [0],
        0,
        rm_special_expint_ei_scaled_f32,
        rm_special_expint_ei_scaled_u_f32,
        rm_special_expint_ei_scaled_propagate_f32
    );
    n += rp!(
        f64,
        "log_integral",
        "ei/ei.tsv",
        [0],
        0,
        rm_special_log_integral,
        rm_special_log_integral_u,
        rm_special_log_integral_propagate
    );
    n += rp!(
        f32,
        "log_integral",
        "ei/ei.tsv",
        [0],
        0,
        rm_special_log_integral_f32,
        rm_special_log_integral_u_f32,
        rm_special_log_integral_propagate_f32
    );
    n += rp!(
        f64,
        "log_integral_offset",
        "ei/ei.tsv",
        [0],
        0,
        rm_special_log_integral_offset,
        rm_special_log_integral_offset_u,
        rm_special_log_integral_offset_propagate
    );
    n += rp!(
        f32,
        "log_integral_offset",
        "ei/ei.tsv",
        [0],
        0,
        rm_special_log_integral_offset_f32,
        rm_special_log_integral_offset_u_f32,
        rm_special_log_integral_offset_propagate_f32
    );
    n += rp!(
        f64,
        "expit",
        "stable.dat",
        [0],
        0,
        rm_special_expit,
        rm_special_expit_u,
        rm_special_expit_propagate
    );
    n += rp!(
        f32,
        "expit",
        "stable.dat",
        [0],
        0,
        rm_special_expit_f32,
        rm_special_expit_u_f32,
        rm_special_expit_propagate_f32
    );
    n += rp!(
        f64,
        "logit",
        "stable.dat",
        [0],
        0,
        rm_special_logit,
        rm_special_logit_u,
        rm_special_logit_propagate
    );
    n += rp!(
        f32,
        "logit",
        "stable.dat",
        [0],
        0,
        rm_special_logit_f32,
        rm_special_logit_u_f32,
        rm_special_logit_propagate_f32
    );
    n += rp!(
        f64,
        "exprel",
        "stable.dat",
        [0],
        0,
        rm_special_exprel,
        rm_special_exprel_u,
        rm_special_exprel_propagate
    );
    n += rp!(
        f32,
        "exprel",
        "stable.dat",
        [0],
        0,
        rm_special_exprel_f32,
        rm_special_exprel_u_f32,
        rm_special_exprel_propagate_f32
    );
    n += rp!(
        f64,
        "log1pexp",
        "stable.dat",
        [0],
        0,
        rm_special_log1pexp,
        rm_special_log1pexp_u,
        rm_special_log1pexp_propagate
    );
    n += rp!(
        f32,
        "log1pexp",
        "stable.dat",
        [0],
        0,
        rm_special_log1pexp_f32,
        rm_special_log1pexp_u_f32,
        rm_special_log1pexp_propagate_f32
    );
    n += rp!(
        f64,
        "sinc",
        "stable.dat",
        [0],
        0,
        rm_special_sinc,
        rm_special_sinc_u,
        rm_special_sinc_propagate
    );
    n += rp!(
        f32,
        "sinc",
        "stable.dat",
        [0],
        0,
        rm_special_sinc_f32,
        rm_special_sinc_u_f32,
        rm_special_sinc_propagate_f32
    );
    n
}

fn second_half() -> usize {
    let mut n = 0;
    n += rp!(
        f64,
        "xlogy",
        "stable.dat",
        [0, 1],
        0,
        rm_special_xlogy,
        rm_special_xlogy_u,
        rm_special_xlogy_propagate
    );
    n += rp!(
        f32,
        "xlogy",
        "stable.dat",
        [0, 1],
        0,
        rm_special_xlogy_f32,
        rm_special_xlogy_u_f32,
        rm_special_xlogy_propagate_f32
    );
    n += rp!(
        f64,
        "polylog",
        "polylog/polylog.tsv",
        [0, 1],
        0,
        rm_special_polylog,
        rm_special_polylog_u,
        rm_special_polylog_propagate
    );
    n += rp!(
        f32,
        "polylog",
        "polylog/polylog.tsv",
        [0, 1],
        0,
        rm_special_polylog_f32,
        rm_special_polylog_u_f32,
        rm_special_polylog_propagate_f32
    );
    n += rp!(
        f64,
        "fermi_dirac",
        "polylog/polylog.tsv",
        [0, 1],
        0,
        rm_special_fermi_dirac,
        rm_special_fermi_dirac_u,
        rm_special_fermi_dirac_propagate
    );
    n += rp!(
        f32,
        "fermi_dirac",
        "polylog/polylog.tsv",
        [0, 1],
        0,
        rm_special_fermi_dirac_f32,
        rm_special_fermi_dirac_u_f32,
        rm_special_fermi_dirac_propagate_f32
    );
    n += rp!(
        f64,
        "bose_einstein",
        "polylog/polylog.tsv",
        [0, 1],
        0,
        rm_special_bose_einstein,
        rm_special_bose_einstein_u,
        rm_special_bose_einstein_propagate
    );
    n += rp!(
        f32,
        "bose_einstein",
        "polylog/polylog.tsv",
        [0, 1],
        0,
        rm_special_bose_einstein_f32,
        rm_special_bose_einstein_u_f32,
        rm_special_bose_einstein_propagate_f32
    );
    n += rp!(
        f64,
        "bessel_j_nu",
        "bessel_real/jy.tsv",
        [0, 1],
        1,
        rm_special_bessel_j_nu,
        rm_special_bessel_j_nu_u,
        none
    );
    n += rp!(
        f32,
        "bessel_j_nu",
        "bessel_real/jy.tsv",
        [0, 1],
        1,
        rm_special_bessel_j_nu_f32,
        rm_special_bessel_j_nu_u_f32,
        none
    );
    n += rp!(
        f64,
        "bessel_y_nu",
        "bessel_real/jy.tsv",
        [0, 1],
        1,
        rm_special_bessel_y_nu,
        rm_special_bessel_y_nu_u,
        none
    );
    n += rp!(
        f32,
        "bessel_y_nu",
        "bessel_real/jy.tsv",
        [0, 1],
        1,
        rm_special_bessel_y_nu_f32,
        rm_special_bessel_y_nu_u_f32,
        none
    );
    n += rp!(
        f64,
        "bessel_i_nu",
        "bessel_real/ik.tsv",
        [0, 1],
        1,
        rm_special_bessel_i_nu,
        rm_special_bessel_i_nu_u,
        none
    );
    n += rp!(
        f32,
        "bessel_i_nu",
        "bessel_real/ik.tsv",
        [0, 1],
        1,
        rm_special_bessel_i_nu_f32,
        rm_special_bessel_i_nu_u_f32,
        none
    );
    n += rp!(
        f64,
        "bessel_k_nu",
        "bessel_real/ik.tsv",
        [0, 1],
        1,
        rm_special_bessel_k_nu,
        rm_special_bessel_k_nu_u,
        none
    );
    n += rp!(
        f32,
        "bessel_k_nu",
        "bessel_real/ik.tsv",
        [0, 1],
        1,
        rm_special_bessel_k_nu_f32,
        rm_special_bessel_k_nu_u_f32,
        none
    );
    n += rp!(
        f64,
        "bessel_i_nu_scaled",
        "bessel_real/ik.tsv",
        [0, 1],
        1,
        rm_special_bessel_i_nu_scaled,
        rm_special_bessel_i_nu_scaled_u,
        none
    );
    n += rp!(
        f32,
        "bessel_i_nu_scaled",
        "bessel_real/ik.tsv",
        [0, 1],
        1,
        rm_special_bessel_i_nu_scaled_f32,
        rm_special_bessel_i_nu_scaled_u_f32,
        none
    );
    n += rp!(
        f64,
        "bessel_k_nu_scaled",
        "bessel_real/ik.tsv",
        [0, 1],
        1,
        rm_special_bessel_k_nu_scaled,
        rm_special_bessel_k_nu_scaled_u,
        none
    );
    n += rp!(
        f32,
        "bessel_k_nu_scaled",
        "bessel_real/ik.tsv",
        [0, 1],
        1,
        rm_special_bessel_k_nu_scaled_f32,
        rm_special_bessel_k_nu_scaled_u_f32,
        none
    );
    n += rp!(
        f64,
        "hyp1f1",
        "hyp1f1/hyp1f1.tsv",
        [0, 1, 2],
        2,
        rm_special_hyp1f1,
        rm_special_hyp1f1_u,
        none
    );
    n += rp!(
        f32,
        "hyp1f1",
        "hyp1f1/hyp1f1.tsv",
        [0, 1, 2],
        2,
        rm_special_hyp1f1_f32,
        rm_special_hyp1f1_u_f32,
        none
    );
    n += rp!(
        f64,
        "hyperu",
        "hyperu/hyperu.tsv",
        [0, 1, 2],
        2,
        rm_special_hyperu,
        rm_special_hyperu_u,
        none
    );
    n += rp!(
        f32,
        "hyperu",
        "hyperu/hyperu.tsv",
        [0, 1, 2],
        2,
        rm_special_hyperu_f32,
        rm_special_hyperu_u_f32,
        none
    );
    n += rp!(
        f64,
        "lambert_w0",
        "lambert_w/lambert_w.tsv",
        [0],
        0,
        rm_special_lambert_w0,
        rm_special_lambert_w0_u,
        none
    );
    n += rp!(
        f32,
        "lambert_w0",
        "lambert_w/lambert_w.tsv",
        [0],
        0,
        rm_special_lambert_w0_f32,
        rm_special_lambert_w0_u_f32,
        none
    );
    n += rp!(
        f64,
        "lambert_wm1",
        "lambert_w/lambert_w.tsv",
        [0],
        0,
        rm_special_lambert_wm1,
        rm_special_lambert_wm1_u,
        none
    );
    n += rp!(
        f32,
        "lambert_wm1",
        "lambert_w/lambert_w.tsv",
        [0],
        0,
        rm_special_lambert_wm1_f32,
        rm_special_lambert_wm1_u_f32,
        none
    );
    n += rp!(
        f64,
        "wright_omega",
        "lambert_w/lambert_w.tsv",
        [0],
        0,
        rm_special_wright_omega,
        rm_special_wright_omega_u,
        none
    );
    n += rp!(
        f32,
        "wright_omega",
        "lambert_w/lambert_w.tsv",
        [0],
        0,
        rm_special_wright_omega_f32,
        rm_special_wright_omega_u_f32,
        none
    );
    n += rp!(
        f64,
        "voigt_profile",
        "faddeeva/faddeeva.tsv",
        [0, 1, 2],
        0,
        rm_special_voigt_profile,
        rm_special_voigt_profile_u,
        none
    );
    n += rp!(
        f32,
        "voigt_profile",
        "faddeeva/faddeeva.tsv",
        [0, 1, 2],
        0,
        rm_special_voigt_profile_f32,
        rm_special_voigt_profile_u_f32,
        none
    );
    n
}

#[test]
fn newer_functions_replay_through_the_measured_calls() {
    let n = first_half() + second_half();
    assert!(n >= 32 * 2 * 2, "only {n} replays ran");
}
