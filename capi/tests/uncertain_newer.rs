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
        let groups: Vec<Vec<&str>> = if spec.file.starts_with("hyp") {
            f[1].split(';').map(|g| g.split(',').collect()).collect()
        } else if spec.file == "stable.dat" {
            vec![f[1].split(',').collect()]
        } else {
            vec![f[1..].to_vec()]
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

// Given the reference rows of each newer function, when they are replayed through the C measured
// calls in both precisions, then the values have the bits of the plain call and the deviations agree.
#[test]
fn newer_functions_replay_through_the_measured_calls() {
    let mut n = 0;
    n += replay::<f64>(
        &Spec {
            name: "sin_integral",
            file: "fresnel_trig/fresnel_trig.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_sin_integral(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_sin_integral_u(m[0], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_sin_integral_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "sin_integral",
            file: "fresnel_trig/fresnel_trig.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_sin_integral_f32(v[0], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_sin_integral_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_sin_integral_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "cos_integral",
            file: "fresnel_trig/fresnel_trig.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_cos_integral(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_cos_integral_u(m[0], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_cos_integral_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "cos_integral",
            file: "fresnel_trig/fresnel_trig.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_cos_integral_f32(v[0], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_cos_integral_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_cos_integral_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "sinh_integral",
            file: "fresnel_trig/fresnel_trig.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_sinh_integral(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_sinh_integral_u(m[0], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_sinh_integral_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "sinh_integral",
            file: "fresnel_trig/fresnel_trig.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_sinh_integral_f32(v[0], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_sinh_integral_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_sinh_integral_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "cosh_integral",
            file: "fresnel_trig/fresnel_trig.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_cosh_integral(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_cosh_integral_u(m[0], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_cosh_integral_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "cosh_integral",
            file: "fresnel_trig/fresnel_trig.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_cosh_integral_f32(v[0], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_cosh_integral_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_cosh_integral_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "fresnel_c",
            file: "fresnel_trig/fresnel_trig.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_fresnel_c(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_fresnel_c_u(m[0], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_fresnel_c_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "fresnel_c",
            file: "fresnel_trig/fresnel_trig.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe { capi::rm_special_fresnel_c_f32(v[0], o, d) },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_fresnel_c_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_fresnel_c_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "fresnel_s",
            file: "fresnel_trig/fresnel_trig.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_fresnel_s(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_fresnel_s_u(m[0], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_fresnel_s_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "fresnel_s",
            file: "fresnel_trig/fresnel_trig.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe { capi::rm_special_fresnel_s_f32(v[0], o, d) },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_fresnel_s_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_fresnel_s_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "expint_ein",
            file: "ei/ei.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_expint_ein(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_expint_ein_u(m[0], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_expint_ein_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "expint_ein",
            file: "ei/ei.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe { capi::rm_special_expint_ein_f32(v[0], o, d) },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_expint_ein_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_expint_ein_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "expint_ei",
            file: "ei/ei.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_expint_ei(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_expint_ei_u(m[0], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_expint_ei_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "expint_ei",
            file: "ei/ei.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe { capi::rm_special_expint_ei_f32(v[0], o, d) },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_expint_ei_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_expint_ei_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "expint_ei_scaled",
            file: "ei/ei.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_expint_ei_scaled(v[0], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_expint_ei_scaled_u(m[0], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_expint_ei_scaled_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "expint_ei_scaled",
            file: "ei/ei.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_expint_ei_scaled_f32(v[0], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_expint_ei_scaled_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_expint_ei_scaled_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "log_integral",
            file: "ei/ei.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_log_integral(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_log_integral_u(m[0], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_log_integral_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "log_integral",
            file: "ei/ei.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_log_integral_f32(v[0], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_log_integral_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_log_integral_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "log_integral_offset",
            file: "ei/ei.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_log_integral_offset(v[0], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_log_integral_offset_u(m[0], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_log_integral_offset_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "log_integral_offset",
            file: "ei/ei.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_log_integral_offset_f32(v[0], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_log_integral_offset_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_log_integral_offset_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "expit",
            file: "stable.dat",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_expit(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe { capi::rm_special_expit_u(m[0], o, d) },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_expit_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "expit",
            file: "stable.dat",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe { capi::rm_special_expit_f32(v[0], o, d) },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_expit_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_expit_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "logit",
            file: "stable.dat",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_logit(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe { capi::rm_special_logit_u(m[0], o, d) },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_logit_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "logit",
            file: "stable.dat",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe { capi::rm_special_logit_f32(v[0], o, d) },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_logit_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_logit_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "exprel",
            file: "stable.dat",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_exprel(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe { capi::rm_special_exprel_u(m[0], o, d) },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_exprel_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "exprel",
            file: "stable.dat",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe { capi::rm_special_exprel_f32(v[0], o, d) },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_exprel_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_exprel_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "log1pexp",
            file: "stable.dat",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_log1pexp(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_log1pexp_u(m[0], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_log1pexp_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "log1pexp",
            file: "stable.dat",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe { capi::rm_special_log1pexp_f32(v[0], o, d) },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_log1pexp_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_log1pexp_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "sinc",
            file: "stable.dat",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_sinc(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe { capi::rm_special_sinc_u(m[0], o, d) },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_sinc_propagate(m.as_ptr(), core::ptr::null(), o, g.as_mut_ptr(), d)
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "sinc",
            file: "stable.dat",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe { capi::rm_special_sinc_f32(v[0], o, d) },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_sinc_u_f32(m[0], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_sinc_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "xlogy",
            file: "stable.dat",
            arity: 2,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_xlogy(v[0], v[1], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_xlogy_u(m[0], m[1], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_xlogy_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "xlogy",
            file: "stable.dat",
            arity: 2,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_xlogy_f32(v[0], v[1], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_xlogy_u_f32(m[0], m[1], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_xlogy_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "polylog",
            file: "polylog/polylog.tsv",
            arity: 2,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_polylog(v[0], v[1], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_polylog_u(m[0], m[1], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_polylog_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "polylog",
            file: "polylog/polylog.tsv",
            arity: 2,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_polylog_f32(v[0], v[1], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_polylog_u_f32(m[0], m[1], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_polylog_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "fermi_dirac",
            file: "polylog/polylog.tsv",
            arity: 2,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_fermi_dirac(v[0], v[1], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_fermi_dirac_u(m[0], m[1], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_fermi_dirac_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "fermi_dirac",
            file: "polylog/polylog.tsv",
            arity: 2,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_fermi_dirac_f32(v[0], v[1], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_fermi_dirac_u_f32(m[0], m[1], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_fermi_dirac_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "bose_einstein",
            file: "polylog/polylog.tsv",
            arity: 2,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_bose_einstein(v[0], v[1], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_bose_einstein_u(m[0], m[1], o, d)
        },
        Some(
            &|m: &[M<f64>], o: &mut O<f64>, g: &mut [f64], d: &mut D| unsafe {
                capi::rm_special_bose_einstein_propagate(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f32>(
        &Spec {
            name: "bose_einstein",
            file: "polylog/polylog.tsv",
            arity: 2,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_bose_einstein_f32(v[0], v[1], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_bose_einstein_u_f32(m[0], m[1], o, d)
        },
        Some(
            &|m: &[M<f32>], o: &mut O<f32>, g: &mut [f32], d: &mut D| unsafe {
                capi::rm_special_bose_einstein_propagate_f32(
                    m.as_ptr(),
                    core::ptr::null(),
                    o,
                    g.as_mut_ptr(),
                    d,
                )
            },
        ),
    );
    n += replay::<f64>(
        &Spec {
            name: "bessel_j_nu",
            file: "bessel_real/jy.tsv",
            arity: 2,
            exact: 1,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_bessel_j_nu(v[0], v[1], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_bessel_j_nu_u(m[0], m[1], o, d)
        },
        None,
    );
    n += replay::<f32>(
        &Spec {
            name: "bessel_j_nu",
            file: "bessel_real/jy.tsv",
            arity: 2,
            exact: 1,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_bessel_j_nu_f32(v[0], v[1], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_bessel_j_nu_u_f32(m[0], m[1], o, d)
        },
        None,
    );
    n += replay::<f64>(
        &Spec {
            name: "bessel_y_nu",
            file: "bessel_real/jy.tsv",
            arity: 2,
            exact: 1,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_bessel_y_nu(v[0], v[1], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_bessel_y_nu_u(m[0], m[1], o, d)
        },
        None,
    );
    n += replay::<f32>(
        &Spec {
            name: "bessel_y_nu",
            file: "bessel_real/jy.tsv",
            arity: 2,
            exact: 1,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_bessel_y_nu_f32(v[0], v[1], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_bessel_y_nu_u_f32(m[0], m[1], o, d)
        },
        None,
    );
    n += replay::<f64>(
        &Spec {
            name: "bessel_i_nu",
            file: "bessel_real/ik.tsv",
            arity: 2,
            exact: 1,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_bessel_i_nu(v[0], v[1], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_bessel_i_nu_u(m[0], m[1], o, d)
        },
        None,
    );
    n += replay::<f32>(
        &Spec {
            name: "bessel_i_nu",
            file: "bessel_real/ik.tsv",
            arity: 2,
            exact: 1,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_bessel_i_nu_f32(v[0], v[1], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_bessel_i_nu_u_f32(m[0], m[1], o, d)
        },
        None,
    );
    n += replay::<f64>(
        &Spec {
            name: "bessel_k_nu",
            file: "bessel_real/ik.tsv",
            arity: 2,
            exact: 1,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_bessel_k_nu(v[0], v[1], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_bessel_k_nu_u(m[0], m[1], o, d)
        },
        None,
    );
    n += replay::<f32>(
        &Spec {
            name: "bessel_k_nu",
            file: "bessel_real/ik.tsv",
            arity: 2,
            exact: 1,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_bessel_k_nu_f32(v[0], v[1], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_bessel_k_nu_u_f32(m[0], m[1], o, d)
        },
        None,
    );
    n += replay::<f64>(
        &Spec {
            name: "bessel_i_nu_scaled",
            file: "bessel_real/ik.tsv",
            arity: 2,
            exact: 1,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_bessel_i_nu_scaled(v[0], v[1], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_bessel_i_nu_scaled_u(m[0], m[1], o, d)
        },
        None,
    );
    n += replay::<f32>(
        &Spec {
            name: "bessel_i_nu_scaled",
            file: "bessel_real/ik.tsv",
            arity: 2,
            exact: 1,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_bessel_i_nu_scaled_f32(v[0], v[1], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_bessel_i_nu_scaled_u_f32(m[0], m[1], o, d)
        },
        None,
    );
    n += replay::<f64>(
        &Spec {
            name: "bessel_k_nu_scaled",
            file: "bessel_real/ik.tsv",
            arity: 2,
            exact: 1,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_bessel_k_nu_scaled(v[0], v[1], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_bessel_k_nu_scaled_u(m[0], m[1], o, d)
        },
        None,
    );
    n += replay::<f32>(
        &Spec {
            name: "bessel_k_nu_scaled",
            file: "bessel_real/ik.tsv",
            arity: 2,
            exact: 1,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_bessel_k_nu_scaled_f32(v[0], v[1], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_bessel_k_nu_scaled_u_f32(m[0], m[1], o, d)
        },
        None,
    );
    n += replay::<f64>(
        &Spec {
            name: "hyp1f1",
            file: "hyp1f1/hyp1f1.tsv",
            arity: 3,
            exact: 2,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_hyp1f1(v[0], v[1], v[2], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_hyp1f1_u(m[0], m[1], m[2], o, d)
        },
        None,
    );
    n += replay::<f32>(
        &Spec {
            name: "hyp1f1",
            file: "hyp1f1/hyp1f1.tsv",
            arity: 3,
            exact: 2,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_hyp1f1_f32(v[0], v[1], v[2], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_hyp1f1_u_f32(m[0], m[1], m[2], o, d)
        },
        None,
    );
    n += replay::<f64>(
        &Spec {
            name: "hyperu",
            file: "hyperu/hyperu.tsv",
            arity: 3,
            exact: 2,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_hyperu(v[0], v[1], v[2], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_hyperu_u(m[0], m[1], m[2], o, d)
        },
        None,
    );
    n += replay::<f32>(
        &Spec {
            name: "hyperu",
            file: "hyperu/hyperu.tsv",
            arity: 3,
            exact: 2,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_hyperu_f32(v[0], v[1], v[2], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_hyperu_u_f32(m[0], m[1], m[2], o, d)
        },
        None,
    );
    n += replay::<f64>(
        &Spec {
            name: "lambert_w0",
            file: "lambert_w/lambert_w.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_lambert_w0(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_lambert_w0_u(m[0], o, d)
        },
        None,
    );
    n += replay::<f32>(
        &Spec {
            name: "lambert_w0",
            file: "lambert_w/lambert_w.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe { capi::rm_special_lambert_w0_f32(v[0], o, d) },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_lambert_w0_u_f32(m[0], o, d)
        },
        None,
    );
    n += replay::<f64>(
        &Spec {
            name: "lambert_wm1",
            file: "lambert_w/lambert_w.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_lambert_wm1(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_lambert_wm1_u(m[0], o, d)
        },
        None,
    );
    n += replay::<f32>(
        &Spec {
            name: "lambert_wm1",
            file: "lambert_w/lambert_w.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_lambert_wm1_f32(v[0], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_lambert_wm1_u_f32(m[0], o, d)
        },
        None,
    );
    n += replay::<f64>(
        &Spec {
            name: "wright_omega",
            file: "lambert_w/lambert_w.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe { capi::rm_special_wright_omega(v[0], o, d) },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_wright_omega_u(m[0], o, d)
        },
        None,
    );
    n += replay::<f32>(
        &Spec {
            name: "wright_omega",
            file: "lambert_w/lambert_w.tsv",
            arity: 1,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_wright_omega_f32(v[0], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_wright_omega_u_f32(m[0], o, d)
        },
        None,
    );
    n += replay::<f64>(
        &Spec {
            name: "voigt_profile",
            file: "faddeeva/faddeeva.tsv",
            arity: 3,
            exact: 0,
        },
        &|v: &[f64], o: &mut f64, d: &mut D| unsafe {
            capi::rm_special_voigt_profile(v[0], v[1], v[2], o, d)
        },
        &|m: &[M<f64>], o: &mut O<f64>, d: &mut D| unsafe {
            capi::rm_special_voigt_profile_u(m[0], m[1], m[2], o, d)
        },
        None,
    );
    n += replay::<f32>(
        &Spec {
            name: "voigt_profile",
            file: "faddeeva/faddeeva.tsv",
            arity: 3,
            exact: 0,
        },
        &|v: &[f32], o: &mut f32, d: &mut D| unsafe {
            capi::rm_special_voigt_profile_f32(v[0], v[1], v[2], o, d)
        },
        &|m: &[M<f32>], o: &mut O<f32>, d: &mut D| unsafe {
            capi::rm_special_voigt_profile_u_f32(m[0], m[1], m[2], o, d)
        },
        None,
    );
    assert!(n >= 32 * 2 * 2, "only {n} replays ran");
}
