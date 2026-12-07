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
        "expint_en" => incomplete_gamma::expint_en(
            a[0].to_f64().to_string().parse().expect("whole order"),
            a[1],
        ),
        "expint_e1" => incomplete_gamma::expint_e1(a[0]),
        "polygamma" => polygamma::polygamma(
            a[0].to_f64().to_string().parse().expect("whole order"),
            a[1],
        ),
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
    let fixture_rows: Vec<Vec<&str>> = [
        include_str!("fixtures/values.tsv"),
        include_str!("fixtures/values_f32.tsv"),
    ]
    .iter()
    .flat_map(|text| text.lines())
    .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    .map(|l| l.split('\t').collect())
    .collect();
    for (name, _) in EXTRA {
        let rows: Vec<_> = data
            .lines()
            .filter(|l| l.starts_with(&format!("{name}\t")))
            .collect();
        assert!((3..=6).contains(&rows.len()), "{name}: {} rows", rows.len());
        for row in &rows {
            let cols: Vec<_> = row.split('\t').collect();
            for fixture in &fixture_rows {
                assert!(
                    fixture[0] != name
                        || (1..4).any(|i| match (cols[i], fixture[i]) {
                            ("-", "-") => false,
                            ("-", _) | (_, "-") => true,
                            (a, b) =>
                                num(a).to_bits() != num(b).to_bits()
                                    && <f32 as Float>::from_f64(num(a)).to_bits()
                                        != <f32 as Float>::from_f64(num(b)).to_bits(),
                        }),
                    "existing fixture: {row}"
                );
            }
        }
        let unique: std::collections::HashSet<_> = rows.iter().copied().collect();
        assert_eq!(unique.len(), rows.len(), "duplicate {name} probe");
    }
}

/// D5 inventory: require the replay assertions and the complete present declaration surfaces.
#[test]
fn binding_replay_inventory() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| std::fs::read_to_string(root.join(path)).expect(path);
    let header = read("capi/include/ricemath_special.h");
    let go: String = std::fs::read_dir(root.join("go"))
        .unwrap()
        .map(Result::unwrap)
        .filter(|e| e.path().extension().is_some_and(|x| x == "go"))
        .map(|e| std::fs::read_to_string(e.path()).unwrap())
        .collect();
    let wasm = read("wasm/js/special.d.ts");
    for (name, exported) in EXTRA {
        assert!(header.contains(&format!("rm_special_{name}(")), "C {name}");
        assert!(
            header.contains(&format!("rm_special_{name}_f32(")),
            "C f32 {name}"
        );
        assert!(go.contains(&format!("func {exported}[")), "Go {name}");
        let js = format!("{}{}", exported[..1].to_ascii_lowercase(), &exported[1..]);
        assert!(wasm.contains(&format!("{js}(")), "wasm {name}");
    }
    for (path, assertions) in [
        (
            "capi/tests/replay.rs",
            vec![
                "out.bits() != expected_out.bits()",
                "counts.len(), FUNCTIONS.len()",
            ],
        ),
        (
            "wasm/tests/replay.mjs",
            vec!["result bits", "fixture function coverage", "8055"],
        ),
        (
            "go/replay_test.go",
            vec!["r.rows > 0", "route O", "expectedError"],
        ),
        (
            "go/cgo/specialcgo_test.go",
            vec!["math.Float64bits(g)", "invalidInputs"],
        ),
        (
            "python/tests/test_replay.py",
            vec![
                "test_every_function_covered",
                "result bits",
                "_FUNCTION_COUNT",
            ],
        ),
    ] {
        let source = read(path);
        for assertion in assertions {
            assert!(source.contains(assertion), "{path}: {assertion}");
        }
    }
}

// Replay the existing independent O/X/error and P suites in the SVERIF command as well.

#[path = "binomial.rs"]
mod checked_binomial;
#[path = "beta_distributions.rs"]
mod checked_distributions;
#[path = "expint.rs"]
mod checked_expint;
#[path = "erfi_normal.rs"]
mod checked_normal;
#[path = "normal_quantile.rs"]
mod checked_quantile;

#[path = "dilog.rs"]
mod checked_dilog;
#[path = "zeta.rs"]
mod checked_zeta;

/// Valid inputs and argument names, including integer orders held fixed for float sweeps.
fn arguments(name: &str) -> (&'static [f64], &'static [&'static str]) {
    match name {
        "beta" | "ln_beta" | "gamma_ratio" => (&[1.5, 2.5], &["a", "b"]),
        "pochhammer" | "ln_pochhammer" => (&[1.5, 2.5], &["x", "n"]),
        "gamma_p" | "gamma_q" => (&[1.5, 0.5], &["a", "x"]),
        "gamma_p_inv" => (&[1.5, 0.5], &["a", "p"]),
        "gamma_q_inv" => (&[1.5, 0.5], &["a", "q"]),
        "beta_inc" | "beta_inc_c" => (&[1.5, 2.5, 0.5], &["a", "b", "x"]),
        "beta_inc_inv" => (&[1.5, 2.5, 0.5], &["a", "b", "p"]),
        "erf_inv" | "normal_quantile" => (&[0.5], &["p"]),
        "erfc_inv" | "normal_quantile_upper" => (&[0.5], &["q"]),
        "ln_normal_quantile" => (&[-1.5], &["ln_p"]),
        "binomial" | "ln_binomial" => (&[5.5, 2.5], &["n", "k"]),
        "student_t_cdf" => (&[2.5, 0.5], &["df", "t"]),
        "f_cdf" | "f_sf" => (&[2.5, 3.5, 0.5], &["d1", "d2", "x"]),
        "binomial_cdf" => (&[2.0, 5.0, 0.5], &["k", "n", "p"]),
        "expint_en" | "polygamma" => (&[2.0, 1.5], &["order", "x"]),
        "hurwitz_zeta" => (&[2.5, 1.5], &["s", "q"]),
        "zeta" | "zetac" | "dirichlet_eta" => (&[2.5], &["s"]),
        _ => (&[0.5], &["x"]),
    }
}

fn all_names() -> Vec<&'static str> {
    let mut names = vec![
        "gamma",
        "ln_gamma",
        "gamma_sign",
        "digamma",
        "trigamma",
        "beta",
        "ln_beta",
        "gamma_ratio",
        "pochhammer",
        "erf",
        "erfc",
        "erfcx",
        "dawson",
        "erf_inv",
        "erfc_inv",
        "gamma_p",
        "gamma_q",
        "gamma_p_inv",
        "gamma_q_inv",
        "beta_inc",
        "beta_inc_inv",
    ];
    names.extend(EXTRA.map(|e| e.0));
    names
}

/// D3.1–3: Given nonfinite arguments, validation names each position and the first failure.
fn named_inputs<T: Float>() {
    for name in all_names() {
        let (defaults, fields) = arguments(name);
        for (i, field) in fields.iter().enumerate().filter(|(_, f)| **f != "order") {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut a: Vec<T> = defaults.iter().copied().map(T::from_f64).collect();
                a[i] = T::from_f64(bad);
                let got = call(name, &a);
                if name == "ln_erfc" && bad == f64::INFINITY {
                    assert!(matches!(got, Err(Error::NoValue { .. })), "{name}");
                } else {
                    assert!(
                        matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == *field),
                        "{name} {field}: {got:?}"
                    );
                }
                for item in a.iter_mut().skip(i + 1) {
                    *item = T::from_f64(f64::NAN);
                }
                let got = call(name, &a);
                if name != "ln_erfc" {
                    assert!(
                        matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == *field),
                        "first argument of {name}: {got:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn nonfinite_names_and_precedence() {
    named_inputs::<f64>();
    named_inputs::<f32>();
}

/// D3.8,11–15,20–25: endpoint shortcuts must not hide invalid earlier parameters.
fn boundary_errors<T: Float>() {
    let t = T::from_f64;
    for (name, values, field) in [
        ("beta", vec![0.0, 1.0], "a"),
        ("ln_beta", vec![1.0, 0.0], "b"),
        ("gamma_ratio", vec![0.0, 1.0], "a"),
        ("pochhammer", vec![0.0, 0.0], "x"),
        ("ln_pochhammer", vec![0.0, 0.0], "x"),
        ("beta_inc", vec![0.0, 1.0, 0.0], "a"),
        ("beta_inc_c", vec![1.0, 0.0, 1.0], "b"),
        ("beta_inc_inv", vec![0.0, 1.0, 0.0], "a"),
        ("gamma_p", vec![0.0, 0.0], "a"),
        ("gamma_q", vec![0.0, 0.0], "a"),
        ("gamma_p_inv", vec![0.0, 0.0], "a"),
        ("gamma_q_inv", vec![0.0, 1.0], "a"),
        ("erf_inv", vec![1.1], "p"),
        ("erfc_inv", vec![-0.1], "q"),
        ("normal_quantile", vec![-0.1], "p"),
        ("normal_quantile_upper", vec![1.1], "q"),
        ("ln_normal_quantile", vec![0.1], "ln_p"),
        ("ln_binomial", vec![1.0, -1.0], "k"),
        ("student_t_cdf", vec![0.0, 0.0], "df"),
        ("f_cdf", vec![0.0, 1.0, 0.0], "d1"),
        ("f_sf", vec![1.0, 0.0, 0.0], "d2"),
        ("binomial_cdf", vec![-1.0, 1.5, 0.0], "n"),
        ("binomial_cdf", vec![0.5, 2.0, 1.0], "k"),
        ("binomial_cdf", vec![-1.0, 2.0, -0.1], "p"),
        ("expint_en", vec![1001.0, 0.0], "n"),
        ("polygamma", vec![65.0, 0.0], "n"),
        ("polygamma", vec![2.0, -0.5], "x"),
        ("hurwitz_zeta", vec![1.0, 0.0], "s"),
        ("hurwitz_zeta", vec![2.0, 0.0], "q"),
        ("dilog", vec![1.1], "x"),
    ] {
        let a: Vec<T> = values.into_iter().map(t).collect();
        let got = call(name, &a);
        assert!(
            matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == field),
            "{name} {a:?}: {got:?}"
        );
    }
    for (name, values) in [
        ("erf_inv", vec![-1.0]),
        ("erf_inv", vec![1.0]),
        ("erfc_inv", vec![0.0]),
        ("erfc_inv", vec![2.0]),
        ("gamma_p_inv", vec![2.0, 1.0]),
        ("gamma_q_inv", vec![2.0, 0.0]),
        ("normal_quantile", vec![0.0]),
        ("normal_quantile", vec![1.0]),
        ("normal_quantile_upper", vec![0.0]),
        ("normal_quantile_upper", vec![1.0]),
        ("ln_normal_quantile", vec![0.0]),
        ("expint_en", vec![0.0, 0.0]),
        ("expint_en", vec![1.0, 0.0]),
        ("zeta", vec![1.0]),
        ("zetac", vec![1.0]),
    ] {
        let a: Vec<T> = values.into_iter().map(t).collect();
        assert!(
            matches!(call(name, &a), Err(Error::NoValue { .. })),
            "{name} {a:?}"
        );
    }
    for name in ["gamma", "ln_gamma", "gamma_sign", "digamma", "trigamma"] {
        for x in [0.0, -0.0, -1.0, -2.0, -1024.0] {
            assert!(
                matches!(call(name, &[t(x)]), Err(Error::NoValue { .. })),
                "{name} {x}"
            );
        }
    }
}

#[test]
fn named_boundaries_and_endpoints() {
    boundary_errors::<f64>();
    boundary_errors::<f32>();
}

/// D3.19: all public error variants need concrete calls, including a term-limit witness.
#[test]
fn public_error_witnesses() {
    assert!(invalid(gamma(f64::NAN)));
    assert!(matches!(gamma(0.0_f64), Err(Error::NoValue { .. })));
    assert!(matches!(
        gamma_p(1e12_f64, 1e12),
        Err(Error::NoConvergence { .. })
    ));
}

/// F2: a finite invalid n must retain its own argument name.
#[test]
#[ignore = "F2: binomial reports k for a finite invalid n; production fix outside tests-only scope"]
fn binomial_invalid_n_names_n() {
    assert!(matches!(
        gamma_ratio::binomial(-1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
}

/// Given the report, D2–D4 must state evidence/findings or identify a missing tool.
#[test]
fn report_has_no_unexplained_numerical_skips() {
    let report = include_str!("../docs/sverif/report.md");
    let rows: Vec<_> = report
        .lines()
        .filter(|line| {
            line.starts_with("| D2.") || line.starts_with("| D3.") || line.starts_with("| D4.")
        })
        .collect();
    assert_eq!(rows.len(), 19 + 25 + 21);
    for row in rows {
        let columns: Vec<_> = row.split('|').collect();
        assert!(!columns[3].trim().is_empty(), "missing evidence: {row}");
        if columns[2].contains("SKIPPED") {
            assert!(
                columns[3].contains("missing tool"),
                "unexplained skip: {row}"
            );
        }
    }
}
