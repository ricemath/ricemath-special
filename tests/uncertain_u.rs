//! Uncertain forms of `erf`, `erfcx`, `erf_inv` and `gamma` (part 1): reference replay, bits, warnings,
//! unavailable outputs, correlation checks and a fixed-seed Monte Carlo run.

use ricemath_special::uncertain::{Measured, Propagated, Uncertain, UncertainError, WarningKind};
use ricemath_special::{erf, erf_inv, erfcx, gamma};

type Prop = fn(f64) -> Result<Propagated<f64, 1>, UncertainError>;
type Plain = fn(f64) -> Result<f64, ricemath_special::Error>;

macro_rules! entry {
    ($m:ident, $f:ident, $p:ident) => {
        (stringify!($f), |x| $m::$p([x], [0.01], None), $m::$f::<f64>)
    };
}

fn table() -> Vec<(&'static str, Prop, Plain)> {
    vec![
        entry!(erf, erf, erf_propagate),
        entry!(erf, erfc, erfc_propagate),
        entry!(erfcx, erfcx, erfcx_propagate),
        entry!(erfcx, dawson, dawson_propagate),
        entry!(erfcx, erfi, erfi_propagate),
        entry!(erfcx, ln_erfc, ln_erfc_propagate),
        entry!(erfcx, normal_cdf, normal_cdf_propagate),
        entry!(erfcx, ln_normal_cdf, ln_normal_cdf_propagate),
        entry!(erf_inv, erf_inv, erf_inv_propagate),
        entry!(erf_inv, erfc_inv, erfc_inv_propagate),
        entry!(erf_inv, normal_quantile, normal_quantile_propagate),
        entry!(
            erf_inv,
            normal_quantile_upper,
            normal_quantile_upper_propagate
        ),
        entry!(erf_inv, ln_normal_quantile, ln_normal_quantile_propagate),
        entry!(gamma, gamma, gamma_propagate),
        entry!(gamma, ln_gamma, ln_gamma_propagate),
    ]
}

fn measured(name: &str, x: f64, std_dev: f64) -> Uncertain<f64> {
    let input = Measured::new(x, std_dev).unwrap();
    match name {
        "erf" => erf::erf_u(input),
        "erfc" => erf::erfc_u(input),
        "erfcx" => erfcx::erfcx_u(input),
        "dawson" => erfcx::dawson_u(input),
        "erfi" => erfcx::erfi_u(input),
        "ln_erfc" => erfcx::ln_erfc_u(input),
        "normal_cdf" => erfcx::normal_cdf_u(input),
        "ln_normal_cdf" => erfcx::ln_normal_cdf_u(input),
        "erf_inv" => erf_inv::erf_inv_u(input),
        "erfc_inv" => erf_inv::erfc_inv_u(input),
        "normal_quantile" => erf_inv::normal_quantile_u(input),
        "normal_quantile_upper" => erf_inv::normal_quantile_upper_u(input),
        "ln_normal_quantile" => erf_inv::ln_normal_quantile_u(input),
        "gamma" => gamma::gamma_u(input),
        "ln_gamma" => gamma::ln_gamma_u(input),
        _ => panic!("unknown uncertain function {name}"),
    }
    .unwrap()
}

fn reference() -> Vec<(String, f64, f64, f64)> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/uncertain_reference.tsv"
    );
    std::fs::read_to_string(path)
        .expect("generate with tools/oracle/uncertain_reference.py")
        .lines()
        .filter(|l| !l.starts_with('#'))
        // Two-input rows hold `a|b` in the second column; tests/uncertain_u2.rs replays them.
        .filter(|l| !l.split('\t').nth(1).is_some_and(|x| x.contains('|')))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (
                c[0].to_string(),
                c[1].parse().unwrap(),
                c[2].parse().unwrap(),
                c[3].parse().unwrap(),
            )
        })
        .collect()
}

#[test]
fn given_reference_rows_when_replayed_then_gradient_and_std_dev_agree() {
    let t = table();
    let rows = reference();
    assert!(rows.len() >= 80);
    for (name, x, value, d) in rows {
        let base = name
            .strip_suffix("_propagate")
            .or_else(|| name.strip_suffix("_u"))
            .unwrap_or(&name);
        // Rows of the part 3 functions are replayed by tests/uncertain_u5.rs.
        let Some((_, prop, plain)) = t.iter().find(|e| e.0 == base) else {
            continue;
        };
        let p = prop(x).unwrap_or_else(|e| panic!("{name}({x}): {e}"));
        let output = measured(base, x, 0.01);
        assert_eq!(output, p.output, "{name}({x}) measured and array forms");
        let exact = measured(base, x, 0.0);
        assert_eq!(exact.value.to_bits(), plain(x).unwrap().to_bits());
        assert_eq!(exact.std_dev, 0.0, "{name}({x}) exact input");
        let tol = 1e-9 * d.abs() + 1e-300;
        assert!(
            (p.gradient[0] - d).abs() <= tol,
            "{name}({x}): {} vs {d}",
            p.gradient[0]
        );
        let sd = d.abs() * 0.01;
        assert!(
            (p.output.std_dev - sd).abs() <= 1e-9 * sd + 1e-300,
            "{name}({x}) std_dev"
        );
        assert_eq!(
            p.output.value.to_bits(),
            plain(x).unwrap().to_bits(),
            "{name}({x}) bits"
        );
        assert!(
            (p.output.value - value).abs() <= 1e-12 * value.abs() + 1e-300,
            "{name}({x}) value"
        );
    }
}

#[test]
fn given_exact_inputs_when_u_runs_then_value_bits_equal_plain_and_std_dev_is_zero() {
    let a = erf::erf_u(Measured::exact(0.7_f64)).unwrap();
    assert_eq!(a.value.to_bits(), erf(0.7_f64).unwrap().to_bits());
    assert_eq!(a.std_dev, 0.0);
    let b = gamma::gamma_u(Measured::exact(-1.5_f64)).unwrap();
    assert_eq!(b.value.to_bits(), gamma(-1.5_f64).unwrap().to_bits());
    assert_eq!(b.std_dev, 0.0);
    let c = erf_inv::erf_inv_u(Measured::exact(0.3_f32)).unwrap();
    assert_eq!(c.value.to_bits(), erf_inv(0.3_f32).unwrap().to_bits());
    assert_eq!(c.std_dev, 0.0);
    // The derivative of an exact input is not used by `_u`, even at a pole of the slope.
    let e = erf_inv::erf_inv_u(Measured::exact(0.999_999_f64)).unwrap();
    assert_eq!(e.std_dev, 0.0);
}

#[test]
fn given_f32_input_when_u_runs_then_value_has_plain_bits_and_std_dev_is_rounded_once() {
    let m = Measured::new(0.5_f32, 0.01).unwrap();
    let r = erfcx::dawson_u(m).unwrap();
    assert_eq!(r.value.to_bits(), erfcx::dawson(0.5_f32).unwrap().to_bits());
    let g = 1.0 - 2.0 * 0.5 * erfcx::dawson(0.5_f64).unwrap();
    assert_eq!(
        r.std_dev,
        <f32 as ricemath_special::Float>::from_f64(g.abs() * f64::from(0.01_f32))
    );
}

#[test]
fn given_input_near_range_edge_when_u_runs_then_result_has_near_limit_warning() {
    let r = erf_inv::erf_inv_u(Measured::new(0.99_f64, 0.01).unwrap()).unwrap();
    let w = r.warning.expect("warning");
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "p"));
    assert_eq!(w.to_string(), "near_limit: p");
    assert!(r.to_string().ends_with("(warning: near_limit: p)"));
    let r = erf_inv::erf_inv_u(Measured::new(0.2_f64, 0.01).unwrap()).unwrap();
    assert!(r.warning.is_none());
    let r = erf_inv::erfc_inv_u(Measured::new(0.01_f64, 0.01).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().input, "q");
    let r = erf_inv::normal_quantile_u(Measured::new(0.98_f64, 0.01).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().input, "p");
    let r = erf_inv::normal_quantile_upper_u(Measured::new(0.02_f64, 0.01).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().input, "q");
    let r = erf_inv::ln_normal_quantile_u(Measured::new(-0.01_f64, 0.01).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().input, "ln_p");
    // A nominal value outside the range is an error, as in the plain call.
    let e = erf_inv::erf_inv_u(Measured::new(1.0_f64, 0.01).unwrap()).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
}

#[test]
fn given_pole_within_two_std_dev_when_u_runs_then_the_only_output_is_unavailable() {
    for x in [-1.01_f64, -0.02, -3.0 + 0.015] {
        let e = gamma::gamma_u(Measured::new(x, 0.01).unwrap()).unwrap_err();
        assert!(matches!(e, UncertainError::Unavailable(_)), "{x}");
        let e = gamma::ln_gamma_u(Measured::new(x, 0.01).unwrap()).unwrap_err();
        assert!(e.to_string().starts_with("unavailable: "), "{x}");
        assert!(gamma::gamma_propagate([x], [0.01], None).is_err());
    }
    assert!(gamma::gamma_u(Measured::new(-1.05_f64, 0.01).unwrap()).is_ok());
    let e = gamma::gamma_u(Measured::new(-1.0_f64, 0.01).unwrap()).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
}

#[test]
fn given_bad_std_dev_or_correlation_when_called_then_error_names_the_problem() {
    for s in [-1.0, f64::NAN, f64::INFINITY] {
        let e = Measured::new(0.5_f64, s).unwrap_err();
        assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
        let e = erf::erf_propagate([0.5_f64], [s], None).unwrap_err();
        assert!(e.to_string().contains("std_dev"));
    }
    let e = erf::erf_propagate([0.5_f64], [0.1], Some([[0.5]])).unwrap_err();
    assert_eq!(
        e.to_string(),
        "correlation matrix has a diagonal other than 1"
    );
    assert!(erf::erf_propagate([0.5_f64], [0.1], Some([[1.0]])).is_ok());
}

#[test]
fn given_exact_input_when_propagate_runs_then_gradient_is_full_and_std_dev_zero() {
    let p = erf::erf_propagate([0.5_f64], [0.0], None).unwrap();
    assert_eq!(p.output.std_dev, 0.0);
    let d = 2.0 / core::f64::consts::PI.sqrt() * (-0.25_f64).exp();
    assert!((p.gradient[0] - d).abs() < 1e-15);
}

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * self.unit().ln()).sqrt() * (2.0 * core::f64::consts::PI * self.unit()).cos()
    }
}

#[test]
fn given_fixed_seed_when_monte_carlo_runs_then_std_dev_agrees_within_five_percent() {
    let t = table();
    let cases = [
        ("erf", 0.4),
        ("erfcx", 0.8),
        ("normal_quantile", 0.3),
        ("ln_gamma", 2.5),
        ("ln_normal_cdf", -1.0),
    ];
    let s = 0.02;
    for (name, x0) in cases {
        let (_, _, plain) = t.iter().find(|e| e.0 == name).unwrap();
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let n: u32 = 20_000;
        let ys: Vec<f64> = (0..n)
            .map(|_| plain(x0 + s * rng.normal()).unwrap())
            .collect();
        let mean = ys.iter().sum::<f64>() / f64::from(n);
        let var = ys.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / f64::from(n - 1);
        let (_, prop, _) = t.iter().find(|e| e.0 == name).unwrap();
        let sd = prop(x0).unwrap().output.std_dev * (s / 0.01);
        assert!(
            (var.sqrt() / sd - 1.0).abs() < 0.05,
            "{name}: {} vs {sd}",
            var.sqrt()
        );
    }
}
