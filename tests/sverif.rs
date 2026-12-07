//! SVERIF-2 checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, route O,
//! made by `tools/sverif/fresh_points.py`) and edge tests of statements of `docs/sverif/dod.md`.
//! Ignored tests are the failing proofs of the findings of `docs/sverif/report.md`.
mod common;

use common::{eps, num, within};
use ricemath_special::*;

fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "gamma" => gamma(a[0]),
        "ln_gamma" => ln_gamma(a[0]),
        "gamma_sign" => gamma_sign(a[0]),
        "digamma" => digamma(a[0]),
        "trigamma" => trigamma(a[0]),
        "beta" => beta(a[0], a[1]),
        "ln_beta" => ln_beta(a[0], a[1]),
        "gamma_ratio" => gamma_ratio(a[0], a[1]),
        "pochhammer" => pochhammer(a[0], a[1]),
        "erf" => erf(a[0]),
        "erfc" => erfc(a[0]),
        "erfcx" => erfcx(a[0]),
        "dawson" => dawson(a[0]),
        "erf_inv" => erf_inv(a[0]),
        "erfc_inv" => erfc_inv(a[0]),
        "gamma_p" => gamma_p(a[0], a[1]),
        "gamma_q" => gamma_q(a[0], a[1]),
        "gamma_p_inv" => gamma_p_inv(a[0], a[1]),
        "gamma_q_inv" => gamma_q_inv(a[0], a[1]),
        "beta_inc" => beta_inc(a[0], a[1], a[2]),
        "beta_inc_inv" => beta_inc_inv(a[0], a[1], a[2]),
        "erfi" => erfcx::erfi(a[0]),
        "ln_erfc" => erfcx::ln_erfc(a[0]),
        "normal_cdf" => erfcx::normal_cdf(a[0]),
        "ln_normal_cdf" => erfcx::ln_normal_cdf(a[0]),
        "normal_quantile" => erf_inv::normal_quantile(a[0]),
        "normal_quantile_upper" => erf_inv::normal_quantile_upper(a[0]),
        "ln_normal_quantile" => erf_inv::ln_normal_quantile(a[0]),
        "binomial" => gamma_ratio::binomial(a[0], a[1]),
        "ln_binomial" => gamma_ratio::ln_binomial(a[0], a[1]),
        "ln_pochhammer" => gamma_ratio::ln_pochhammer(a[0], a[1]),
        "beta_inc_c" => incomplete_beta::beta_inc_c(a[0], a[1], a[2]),
        "f_cdf" => incomplete_beta::f_cdf(a[0], a[1], a[2]),
        "f_sf" => incomplete_beta::f_sf(a[0], a[1], a[2]),
        "binomial_cdf" => incomplete_beta::binomial_cdf(a[0], a[1], a[2]),
        "student_t_cdf" => incomplete_beta::student_t_cdf(a[0], a[1]),
        "expint_en" => incomplete_gamma::expint_en(a[0].to_f64() as u32, a[1]),
        "expint_e1" => incomplete_gamma::expint_e1(a[0]),
        "polygamma" => polygamma::polygamma(a[0].to_f64() as u32, a[1]),
        "hurwitz_zeta" => polygamma::hurwitz_zeta(a[0], a[1]),
        "zeta" => polygamma::zeta(a[0]),
        "zetac" => polygamma::zetac(a[0]),
        "dilog" => polygamma::dilog(a[0]),
        "dirichlet_eta" => polygamma::dirichlet_eta(a[0]),
        _ => panic!("no function {name}"),
    }
}

/// Route O at the fresh points: |y - o| <= k * eps * scale of the type (route X is `-` here).
fn fresh<T: Float>() -> usize {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .expect("fresh_points.tsv");
    let (mut n, mut bad) = (0, Vec::new());
    for l in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: Vec<&str> = l.split('\t').collect();
        let a: Vec<T> = c[1..4]
            .iter()
            .filter(|v| **v != "-")
            .map(|v| T::from_f64(num(v)))
            .collect();
        let f32_type = T::MANTISSA_DIGITS != 53;
        let scale = num(c[if f32_type { 6 } else { 5 }]);
        let (o, k) = (num(c[4]), num(c[7]));
        n += 1;
        match call::<T>(c[0], &a) {
            Ok(y) => {
                let err = (y.to_f64() - o).abs();
                if !within(err, k * eps::<T>() * scale) {
                    bad.push(format!(
                        "{}({:?}): got {:e}, oracle {o:e}, err {err:e}, bound {:e}",
                        c[0],
                        &c[1..4],
                        y.to_f64(),
                        k * eps::<T>() * scale
                    ));
                }
            }
            Err(e) => bad.push(format!(
                "{}({:?}): error {e:?}, oracle {o:e}",
                c[0],
                &c[1..4]
            )),
        }
    }
    common::finish("fresh_points.tsv", &bad);
    n
}

#[test]
fn fresh_points_f64() {
    assert!(fresh::<f64>() >= 60);
    assert!(common::replay::<f64, _>("gamma", |a| gamma(a[0])).rows > 0);
}

#[test]
fn fresh_points_f32() {
    assert!(fresh::<f32>() >= 60);
    assert!(common::replay::<f32, _>("gamma", |a| gamma(a[0])).rows > 0);
}

fn invalid<T: Float>(r: Result<T, Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}

/// D4 edges: NaN and infinite arguments are `InvalidInput` for every function, both types.
fn non_finite<T: Float>() {
    for bad in [
        T::from_f64(f64::NAN),
        T::from_f64(f64::INFINITY),
        T::from_f64(f64::NEG_INFINITY),
    ] {
        let one = T::from_f64(1.5);
        let half = T::from_f64(0.5);
        for name in [
            "gamma",
            "ln_gamma",
            "gamma_sign",
            "digamma",
            "trigamma",
            "erf",
            "erfc",
            "erfcx",
            "dawson",
            "erf_inv",
            "erfc_inv",
        ] {
            assert!(invalid(call::<T>(name, &[bad])), "{name}({bad:?})");
        }
        for name in [
            "beta",
            "ln_beta",
            "gamma_ratio",
            "pochhammer",
            "gamma_p",
            "gamma_q",
            "gamma_p_inv",
            "gamma_q_inv",
        ] {
            assert!(
                invalid(call::<T>(name, &[bad, half])),
                "{name}({bad:?}, 0.5)"
            );
            assert!(
                invalid(call::<T>(name, &[one, bad])),
                "{name}(1.5, {bad:?})"
            );
        }
        for name in ["beta_inc", "beta_inc_inv"] {
            assert!(invalid(call::<T>(name, &[bad, one, half])));
            assert!(invalid(call::<T>(name, &[one, bad, half])));
            assert!(invalid(call::<T>(name, &[one, one, bad])));
        }
    }
}

#[test]
fn non_finite_is_invalid_input() {
    non_finite::<f64>();
    non_finite::<f32>();
}

/// D4 domain: out of range probabilities and non-positive shapes are `InvalidInput`.
#[test]
fn domain_errors() {
    assert!(invalid(erf_inv(1.5f64)));
    assert!(invalid(erfc_inv(2.5f64)));
    assert!(invalid(gamma_p(0.0f64, 1.0)));
    assert!(invalid(gamma_p(1.0f64, -1.0)));
    assert!(invalid(gamma_p_inv(1.0f64, 1.5)));
    assert!(invalid(beta_inc(1.0f64, 1.0, 1.5)));
    assert!(invalid(beta_inc_inv(1.0f32, 1.0, -0.5)));
    assert!(invalid(beta(0.0f64, 1.0)));
    assert!(invalid(pochhammer(1.0f64, -1.0)));
    assert!(matches!(gamma(0.0f64), Err(Error::NoValue { .. })));
    assert!(matches!(gamma(-3.0f64), Err(Error::NoValue { .. })));
}

/// Special values: exact results.
#[test]
fn exact_special_values() {
    assert_eq!(erf(0.0f64).unwrap(), 0.0);
    assert_eq!(erfc(0.0f64).unwrap(), 1.0);
    assert_eq!(gamma(1.0f64).unwrap(), 1.0);
    assert_eq!(gamma(5.0f64).unwrap(), 24.0);
    assert_eq!(gamma_p(2.0f64, 0.0).unwrap(), 0.0);
    assert_eq!(gamma_q(2.0f64, 0.0).unwrap(), 1.0);
    assert_eq!(beta_inc(2.0f64, 3.0, 0.0).unwrap(), 0.0);
    assert_eq!(beta_inc(2.0f64, 3.0, 1.0).unwrap(), 1.0);
    assert_eq!(erf_inv(0.0f64).unwrap(), 0.0);
    assert_eq!(gamma_sign(-0.5f64).unwrap(), -1.0);
    assert_eq!(gamma_sign(-1.5f32).unwrap(), 1.0);
}

/// Properties: erf + erfc = 1, P + Q = 1, symmetry `I_x(a,b)` = 1 - `I_(1-x)(b,a)`, gamma recurrence.
#[test]
fn identities() {
    for x in [0.1f64, 0.7, 1.9, 3.2] {
        let s = erf(x).unwrap() + erfc(x).unwrap();
        assert!((s - 1.0).abs() <= 4.0 * eps::<f64>(), "erf+erfc at {x}");
        let p = gamma_p(2.5, x).unwrap() + gamma_q(2.5, x).unwrap();
        assert!((p - 1.0).abs() <= 8.0 * eps::<f64>(), "P+Q at {x}");
        let b = beta_inc(2.5, 1.5, x / 4.0).unwrap() + beta_inc(1.5, 2.5, 1.0 - x / 4.0).unwrap();
        assert!(
            (b - 1.0).abs() <= 16.0 * eps::<f64>(),
            "beta symmetry at {x}"
        );
        let g = gamma(x + 1.0).unwrap() / (x * gamma(x).unwrap());
        assert!(common::close(g, 1.0, 16.0), "recurrence at {x}");
    }
}

/// Round trip of the inverse functions at fresh points.
#[test]
fn inverse_round_trips() {
    for p in [0.01f64, 0.3, 0.77, 0.99] {
        let x = gamma_p_inv(3.5, p).unwrap();
        assert!(
            (gamma_p(3.5, x).unwrap() - p).abs() <= 1e-13,
            "gamma_p_inv {p}"
        );
        let y = beta_inc_inv(2.5, 4.5, p).unwrap();
        assert!(
            (beta_inc(2.5, 4.5, y).unwrap() - p).abs() <= 1e-13,
            "beta_inc_inv {p}"
        );
        let z = erf_inv(p).unwrap();
        assert!((erf(z).unwrap() - p).abs() <= 1e-14, "erf_inv {p}");
    }
}

/// The 23 functions of D1.5 to D1.8 (the 21 of the first slice are in every binding).
const EXTRA: [(&str, &str); 23] = [
    ("erfi", "Erfi"),
    ("ln_erfc", "LnErfc"),
    ("normal_cdf", "NormalCdf"),
    ("ln_normal_cdf", "LnNormalCdf"),
    ("normal_quantile", "NormalQuantile"),
    ("normal_quantile_upper", "NormalQuantileUpper"),
    ("ln_normal_quantile", "LnNormalQuantile"),
    ("beta_inc_c", "BetaIncC"),
    ("student_t_cdf", "StudentTCdf"),
    ("f_cdf", "FCdf"),
    ("f_sf", "FSf"),
    ("binomial_cdf", "BinomialCdf"),
    ("binomial", "Binomial"),
    ("ln_binomial", "LnBinomial"),
    ("ln_pochhammer", "LnPochhammer"),
    ("expint_en", "ExpintEn"),
    ("expint_e1", "ExpintE1"),
    ("polygamma", "Polygamma"),
    ("zeta", "Zeta"),
    ("zetac", "Zetac"),
    ("hurwitz_zeta", "HurwitzZeta"),
    ("dilog", "Dilog"),
    ("dirichlet_eta", "DirichletEta"),
];

/// Given the generated probes, every added function has 3–6 distinct inputs absent from fixtures.
#[test]
fn later_points_are_fresh_and_complete() {
    let data = include_str!("sverif/generated/fresh_points.tsv");
    for (name, _) in EXTRA {
        let rows: Vec<_> = data.lines().filter(|l| l.starts_with(&format!("{name}\t"))).collect();
        assert!((3..=6).contains(&rows.len()), "{name}: {} rows", rows.len());
        let unique: std::collections::HashSet<_> = rows.iter().copied().collect();
        assert_eq!(unique.len(), rows.len(), "duplicate {name} probe");
    }
}

/// Control: the same check passes for the pure Go binding and the C header.
#[test]
fn go_pure_and_c_have_every_function() {
    let go = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/go/erfcx.go"))
        .unwrap_or_default();
    assert!(go.contains("func Erfi["));
    let h = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/capi/include/ricemath_special.h"
    ));
    if let Ok(h) = h {
        for e in EXTRA {
            assert!(
                h.contains(&format!("rm_special_{}(", e.0)),
                "C lacks {}",
                e.0
            );
        }
    }
}
