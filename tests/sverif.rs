//! SVERIF-2 checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, route O,
//! made by `tools/sverif/fresh_points.py`) and edge tests of statements of `docs/sverif/dod.md`.
//! Closure proofs remain in this repository-only suite alongside their required inputs.
#[path = "sverif/closure.rs"]
mod closure;
mod common;

use common::{eps, num, within};
use ricemath_special::*;

fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    let order = || a[0].to_f64().to_string().parse().expect("whole order");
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
        "expint_en" => incomplete_gamma::expint_en(order(), a[1]),
        "expint_e1" => incomplete_gamma::expint_e1(a[0]),
        "polygamma" => polygamma::polygamma(order(), a[1]),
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

fn non_finite<T: Float>() {
    let names: std::collections::BTreeSet<_> = include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("function"))
        .map(|line| line.split('\t').next().unwrap())
        .collect();
    assert_eq!(names.len(), 44);
    for name in names {
        let (defaults, fields) = arguments(name);
        for (i, field) in fields.iter().enumerate().filter(|(_, f)| **f != "order") {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut a: Vec<T> = defaults.iter().copied().map(T::from_f64).collect();
                a[i] = T::from_f64(bad);
                for _ in 0..2 {
                    let got = call(name, &a);
                    if name == "ln_erfc" && bad == f64::INFINITY {
                        assert!(matches!(got, Err(Error::NoValue { .. })), "{name}");
                    } else {
                        assert!(
                            matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == *field),
                            "{name} {field}: {got:?}"
                        );
                    }
                    // Repeat with later invalid arguments to check validation order.
                    for item in a.iter_mut().skip(i + 1) {
                        *item = T::from_f64(f64::NAN);
                    }
                }
            }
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
    boundary_errors::<f64>();
    boundary_errors::<f32>();
    assert!(invalid(gamma(f64::NAN)));
    assert!(matches!(gamma(0.0_f64), Err(Error::NoValue { .. })));
    assert!(matches!(
        gamma_p(1e12_f64, 1e12),
        Err(Error::NoConvergence { .. })
    ));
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

/// Control: the same check passes for the pure Go binding and the C header.
#[test]
fn go_pure_and_c_have_every_function() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let go: String = std::fs::read_dir(root.join("go"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "go"))
        .filter(|path| !path.to_string_lossy().ends_with("_test.go"))
        .map(|path| std::fs::read_to_string(path).unwrap())
        .collect();
    let h = std::fs::read_to_string(root.join("capi/include/ricemath_special.h")).unwrap();
    for (name, go_name) in EXTRA.into_iter().chain(BASE) {
        assert!(
            go.contains(&format!("func {go_name}[T Float](")),
            "Go lacks {name}"
        );
        for suffix in ["", "_f32"] {
            assert!(
                h.contains(&format!("rm_special_{name}{suffix}(")),
                "C lacks {name}{suffix}"
            );
        }
    }
}

#[test]
fn readme_states_scope_and_f32_rule() {
    let readme = std::fs::read_to_string("README.md").expect("README.md");
    assert!(
        readme.contains("`incomplete_beta::beta_inc_c(a, b, x)`"),
        "beta_inc_c item"
    );
    assert!(
        readme.contains("`ln_erfc(+infinity)` returns `NoValue`"),
        "ln_erfc case"
    );
    assert!(readme.contains("dimensionless"), "units");
    assert!(readme.contains("computes in `f32` arithmetic"), "f32 rule");
}

#[test]
fn binding_replay_inventory() {
    for (path, assertions) in [
        (
            "capi/tests/replay.rs",
            "out.bits() != expected_out.bits()|counts.len(), FUNCTIONS.len()",
        ),
        (
            "wasm/tests/replay.mjs",
            "result bits|fixture function coverage|8055",
        ),
        ("go/replay_test.go", "r.rows > 0|route O|expectedError"),
        (
            "go/cgo/specialcgo_test.go",
            "math.Float64bits(g)|invalidInputs",
        ),
        (
            "python/tests/test_replay.py",
            "test_every_function_covered|result bits|_FUNCTION_COUNT",
        ),
    ] {
        for assertion in assertions.split('|') {
            let source = std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path),
            )
            .expect(path);
            assert!(source.contains(assertion), "{path}: {assertion}");
        }
    }
}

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

/// F2: a finite invalid n must retain its own argument name.
#[test]
fn binomial_invalid_n_names_n() {
    assert!(matches!(
        gamma_ratio::binomial(-1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
}

#[test]
fn report_has_no_unexplained_numerical_skips() {
    let report = include_str!("../docs/sverif/report.md");
    let rows = report.lines().filter(|line| {
        line.starts_with("| D2.") || line.starts_with("| D3.") || line.starts_with("| D4.")
    });
    assert_eq!(rows.clone().count(), 19 + 25 + 21);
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

/// F3: the adjacent-representable sweeps. Each function of the partial rows of D3.4 to D3.20,
/// D4.6 and D4.7 has fresh rows next to its poles, roots and switch values, none in tests/fixtures/.
#[test]
fn adjacent_sweeps_are_fresh() {
    let data = include_str!("sverif/generated/fresh_points.tsv");
    let fixtures: std::collections::HashSet<(String, Vec<u32>)> = [
        include_str!("fixtures/values.tsv"),
        include_str!("fixtures/values_f32.tsv"),
    ]
    .iter()
    .flat_map(|t| t.lines())
    .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    .map(|l| {
        let c: Vec<&str> = l.split('\t').collect();
        let bits = c[1..4]
            .iter()
            .filter(|v| **v != "-")
            .map(|v| <f32 as Float>::from_f64(num(v)).to_bits())
            .collect();
        (c[0].to_string(), bits)
    })
    .collect();
    let names = [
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
    for name in names {
        let rows: Vec<Vec<u32>> = data
            .lines()
            .filter(|l| l.starts_with(&format!("{name}\t")))
            .map(|l| {
                l.split('\t').collect::<Vec<_>>()[1..4]
                    .iter()
                    .filter(|v| **v != "-")
                    .map(|v| <f32 as Float>::from_f64(num(v)).to_bits())
                    .collect()
            })
            .collect();
        assert!(rows.len() >= 20, "{name}: {} rows", rows.len());
        let unique: std::collections::HashSet<_> = rows.iter().collect();
        assert_eq!(unique.len(), rows.len(), "{name}: repeated row");
        for r in rows {
            assert!(
                !fixtures.contains(&(name.to_string(), r)),
                "{name}: in fixtures"
            );
        }
    }
}

/// Given the D6/D7 report, each checked statement names evidence or a missing tool.
#[test]
fn documentation_and_validation_have_no_unexplained_skips() {
    let report = include_str!("../docs/sverif/report.md");
    let rows: Vec<_> = report
        .lines()
        .filter(|line| line.starts_with("| D6.") || line.starts_with("| D7."))
        .collect();
    assert_eq!(rows.len(), 12);
    for row in rows {
        let columns: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(!columns[3].is_empty(), "missing evidence: {row}");
        assert!(
            !columns[2].contains("SKIPPED") || columns[3].contains("missing tool"),
            "unexplained skip: {row}"
        );
    }
}

/// Given the fixed checklist, its IDs, inputs and executable checks stay well formed.
#[test]
fn verification_checklist_structure() {
    let text = include_str!("../docs/sverif/dod.md");
    let first = text.lines().next().unwrap();
    assert!(first.contains("2026-12-06, base "));
    assert!(text.lines().count() < 400);
    let mut ids = std::collections::BTreeSet::new();
    let mut groups = [0; 7];
    for row in text.lines().filter(|line| line.starts_with("| D")) {
        let c: Vec<_> = row.split('|').map(str::trim).collect();
        assert_eq!(c.len(), 6, "{row}");
        let (group, number) = c[1].strip_prefix('D').unwrap().split_once('.').unwrap();
        let group: usize = group.parse().unwrap();
        let number: usize = number.parse().unwrap();
        assert!((1..=7).contains(&group) && number > 0, "{row}");
        assert!(ids.insert(c[1]), "duplicate {}", c[1]);
        groups[group - 1] += 1;
        assert!(
            c[2].starts_with("Given ") && c[2].contains("then "),
            "{row}"
        );
        assert!(!c[3].is_empty() && !c[4].is_empty(), "{row}");
    }
    assert!((40..=150).contains(&ids.len()));
    assert!(groups.into_iter().all(|count| count > 0));
}

/// Given inverse and tail replays, gross numerical, sign and error mutations must fail.
#[test]
fn inverse_and_tail_replay_rejects_broken_results() {
    fn check<T: Float>() {
        for name in [
            "erfc",
            "erfcx",
            "gamma_q",
            "erf_inv",
            "erfc_inv",
            "gamma_p_inv",
            "gamma_q_inv",
            "beta_inc_inv",
        ] {
            for mutation in 0..4 {
                let caught = std::panic::catch_unwind(|| {
                    common::replay::<T, _>(name, |a| {
                        let result = call::<T>(name, a);
                        match mutation {
                            0 => result.map(|_| T::ZERO),
                            1 => result.map(|v| -v),
                            2 => result.map(|_| T::NAN),
                            _ => result.map_err(|error| match error {
                                Error::InvalidInput { .. } => Error::InvalidInput {
                                    name: "wrong_argument",
                                    reason: "verification mutation",
                                },
                                other => other,
                            }),
                        }
                    });
                });
                assert!(caught.is_err(), "{name}: mutation {mutation} accepted");
            }
        }
    }
    check::<f64>();
    check::<f32>();
}

/// Given each replay helper name, when a subtle factor is applied to the value, then the replay rejects it in both types.
#[test]
fn replay_rejects_subtle_factor_mutations_in_both_types() {
    fn check<T: Float>(factor: f64) {
        for name in [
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
        ] {
            let caught = std::panic::catch_unwind(|| {
                common::replay::<T, _>(name, |a| {
                    call::<T>(name, a).map(|v| v * T::from_f64(1.0 + factor))
                });
            });
            assert!(caught.is_err(), "{name}: factor {factor} accepted");
        }
    }
    check::<f64>(1e-6);
    check::<f32>(1e-3);
}

/// Given spec citation records, no absent locator or unsupported read claim is concealed.
#[test]
fn citation_records_keep_unread_sources_explicit() {
    let mut count = 0;
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yaml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let citations = text
            .split_once("citations:\n")
            .unwrap()
            .1
            .split_once("validation:\n")
            .unwrap()
            .0;
        for record in citations.split("  - source:").skip(1) {
            assert!(
                !record.lines().next().unwrap().trim().is_empty(),
                "{path:?}"
            );
            let field = |key: &str| {
                record
                    .lines()
                    .find_map(|line| line.trim().strip_prefix(key))
                    .unwrap_or_else(|| panic!("{path:?}: missing {key}"))
                    .trim()
                    .trim_matches('"')
            };
            // A record read through a task text names that task in `via:` and gives a locator.
            if field("read:") == "direct" {
                // A record read in a kept working copy gives a real place, never "missing".
                assert!(!matches!(field("locator:"), "" | "missing"), "{path:?}");
                count += 1;
                continue;
            }
            if field("read:") == "via" {
                assert!(!field("via:").is_empty(), "{path:?}");
                assert!(!field("locator:").is_empty(), "{path:?}");
                count += 1;
                continue;
            }
            assert_eq!(field("read:"), "none", "{path:?}");
            assert!(
                matches!(
                    field("locator:"),
                    "missing" | "route X values only; source not read"
                ),
                "{path:?}"
            );
            count += 1;
        }
    }
    assert!(count >= 21);
}

/// Given generic algorithms, f32 results must not all be f64 results rounded at the end.
#[test]
fn generic_computation_uses_the_callers_type() {
    for name in ["gamma", "erf", "erfc", "dawson"] {
        let differences = [0.125_f32, 0.75, 1.25, 2.5, 4.5, 8.25]
            .into_iter()
            .filter(|&x| {
                let single = call::<f32>(name, &[x]).unwrap();
                let double = <f32 as Float>::from_f64(call::<f64>(name, &[f64::from(x)]).unwrap());
                single.to_bits() != double.to_bits()
            })
            .count();
        assert!(differences > 0, "{name}: no caller-type rounding witness");
    }
}

/// Given inline distribution examples omitted by rustdoc, execute their stated outcomes.
#[test]
fn inline_distribution_documentation_examples() {
    fn examples<T: Float>() {
        use ricemath_special::incomplete_beta::{binomial_cdf, f_cdf, f_sf, student_t_cdf};
        let t = T::from_f64;
        assert_eq!(student_t_cdf(t(2.0), T::ZERO).unwrap(), T::HALF);
        assert_eq!(f_cdf(t(2.0), t(3.0), T::ZERO).unwrap(), T::ZERO);
        assert_eq!(f_sf(t(2.0), t(3.0), T::ZERO).unwrap(), T::ONE);
        assert_eq!(binomial_cdf(t(10.0), t(10.0), T::HALF).unwrap(), T::ONE);
    }
    examples::<f64>();
    examples::<f32>();
}

/// Given D1/D5 report rows, when checked, then skips name the missing tool.
#[test]
fn report_has_no_unexplained_api_or_binding_skips() {
    let report = include_str!("../docs/sverif/report.md");
    let rows: Vec<_> = report
        .lines()
        .filter(|line| line.starts_with("| D1.") || line.starts_with("| D5."))
        .collect();
    assert_eq!(rows.len(), 16 + 17);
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

/// First-slice names independently tie the binding inventory to the public scope.
const BASE: [(&str, &str); 21] = [
    ("gamma", "Gamma"),
    ("ln_gamma", "LnGamma"),
    ("gamma_sign", "GammaSign"),
    ("digamma", "Digamma"),
    ("trigamma", "Trigamma"),
    ("beta", "Beta"),
    ("ln_beta", "LnBeta"),
    ("gamma_ratio", "GammaRatio"),
    ("pochhammer", "Pochhammer"),
    ("erf", "Erf"),
    ("erfc", "Erfc"),
    ("erfcx", "Erfcx"),
    ("dawson", "Dawson"),
    ("erf_inv", "ErfInv"),
    ("erfc_inv", "ErfcInv"),
    ("gamma_p", "GammaP"),
    ("gamma_q", "GammaQ"),
    ("gamma_p_inv", "GammaPInv"),
    ("gamma_q_inv", "GammaQInv"),
    ("beta_inc", "BetaInc"),
    ("beta_inc_inv", "BetaIncInv"),
];

/// Given both Float types, calls retain Result<T, Error> and standard error traits.
#[test]
fn shared_api_and_version() {
    fn check<T: Float>() {
        let result: Result<T, Error> = gamma(T::ONE);
        assert_eq!(result.unwrap(), T::ONE);
    }
    check::<f32>();
    check::<f64>();
    let error = gamma(0.0_f64).unwrap_err();
    let standard: &dyn core::error::Error = &error;
    assert!(standard.source().is_none());
    assert_eq!(
        standard.to_string(),
        "no value: the argument is a pole of the function"
    );
    assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
    let float = include_str!("../src/float.rs");
    assert!(float.contains("mod private {"));
    assert!(float.contains("+ private::Sealed"));
    assert_eq!(float.matches("impl Sealed for ").count(), 2);
    assert!(include_str!("../src/error.rs").contains("#[non_exhaustive]"));
}

/// Given binding declarations, every scalar mapping has the right argument count.
#[test]
fn wasm_scalar_mapping_inventory() {
    let js = include_str!("../wasm/js/special.js");
    let ts = include_str!("../wasm/js/special.d.ts");
    for (rust, go) in BASE.into_iter().chain(EXTRA) {
        let member = format!("{}{}", go[..1].to_ascii_lowercase(), &go[1..]);
        let (args, _) = arguments(rust);
        assert!(
            js.contains(&format!("[\"{member}\", \"{rust}\", {}]", args.len())),
            "{rust}"
        );
        let declaration = ts
            .lines()
            .find(|line| line.trim_start().starts_with(&format!("{member}(")))
            .unwrap();
        assert_eq!(
            declaration.matches(": number").count(),
            args.len() + 1,
            "{rust}"
        );
    }
}

/// Each scoped fresh-point replay must detect a small multiplicative defect in both precisions.
#[test]
fn all_fresh_replays_reject_subtle_factors() {
    for (epsilon, factor, column) in [(eps::<f64>(), 1e-6, 5), (eps::<f32>(), 1e-3, 6)] {
        let mut rejected = std::collections::BTreeSet::new();
        for line in include_str!("sverif/generated/fresh_points.tsv")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        {
            let c: Vec<_> = line.split('\t').collect();
            let args: Vec<f64> = c[1..4]
                .iter()
                .filter(|v| **v != "-")
                .map(|v| num(v))
                .collect();
            let y = if column == 5 {
                call::<f64>(c[0], &args).unwrap()
            } else {
                let a: Vec<f32> = args.iter().map(|v| <f32 as Float>::from_f64(*v)).collect();
                f64::from(call::<f32>(c[0], &a).unwrap())
            };
            let bound = num(c[7]) * epsilon * num(c[column]);
            assert!(within((y - num(c[4])).abs(), bound), "baseline {}", c[0]);
            if !within((y * (1.0 + factor) - num(c[4])).abs(), bound) {
                rejected.insert(c[0]);
            }
        }
        assert_eq!(rejected.len(), 44, "factor {factor}: {rejected:?}");
    }
}

/// Independently differentiated and reflected values at exact fresh inputs in both types.
#[test]
fn fresh_negative_reflection_and_dawson_derivative() {
    fn check<T: Float>() {
        for line in include_str!("sverif/generated/identity_points.tsv")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        {
            let c: Vec<_> = line.split('\t').collect();
            let x = T::from_f64(num(c[1]));
            let reference = num(c[2]);
            let (got, scale) = if c[0] == "erfcx" {
                let value = erfcx(-x).unwrap();
                let reflected = T::TWO * (x * x).exp() - erfcx(x).unwrap();
                assert!(within(
                    (value - reflected).abs().to_f64(),
                    16.0 * eps::<T>() * reference.abs()
                ));
                (
                    value,
                    reference.abs() * (1.0 + 2.0 * x.to_f64() * x.to_f64()),
                )
            } else {
                let term = T::TWO * x * dawson(x).unwrap();
                // Subtraction in 1-2*x*D(x) requires an absolute scale near a root.
                (T::ONE - term, 1.0 + term.abs().to_f64())
            };
            // Same factor as the existing route-P erfcx/Dawson identity checks.
            assert!(
                within((got.to_f64() - reference).abs(), 16.0 * eps::<T>() * scale),
                "{} {}",
                c[0],
                c[1]
            );
        }
    }
    check::<f64>();
    check::<f32>();
}

#[path = "sverif/recheck.rs"]
mod recheck;
