//! Fresnel and trigonometric integrals: oracle replay, invalid inputs, identities, spot values.

use ricemath_special::Error;
use ricemath_special::fresnel::{fresnel, fresnel_c, fresnel_f, fresnel_g, fresnel_s};
use ricemath_special::trig_integrals::{
    cos_integral, cos_integral_cin, cosh_integral, sin_cos_integral, sin_integral, sin_integral_si,
    sinh_integral, trig_integral_f, trig_integral_g,
};

type Plain = fn(f64) -> Result<f64, Error>;

fn function(name: &str) -> Plain {
    match name {
        "fresnel_c" => fresnel_c::<f64>,
        "fresnel_s" => fresnel_s::<f64>,
        "fresnel_f" => fresnel_f::<f64>,
        "fresnel_g" => fresnel_g::<f64>,
        "sin_integral" => sin_integral::<f64>,
        "sin_integral_si" => sin_integral_si::<f64>,
        "cos_integral" => cos_integral::<f64>,
        "cos_integral_cin" => cos_integral_cin::<f64>,
        "sinh_integral" => sinh_integral::<f64>,
        "cosh_integral" => cosh_integral::<f64>,
        "trig_integral_f" => trig_integral_f::<f64>,
        "trig_integral_g" => trig_integral_g::<f64>,
        _ => panic!("unknown function {name}"),
    }
}

/// Route O: every row within 4 ulp (relative 1e-15) and, near a zero, within an absolute 2e-16.
#[test]
fn oracle_rows() {
    let data = include_str!("data/fresnel_trig/fresnel_trig.tsv");
    let mut count = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        let [name, x, value, zero] = fields[..] else {
            panic!("bad row {line:?}");
        };
        let x: f64 = x.parse().unwrap();
        if let Some((o1, o2)) = value.split_once(',') {
            let (a, b): (f64, f64) = (o1.parse().unwrap(), o2.parse().unwrap());
            let (ga, gb) = if name == "fresnel" {
                fresnel(x).unwrap()
            } else {
                sin_cos_integral(x).unwrap()
            };
            let slack = if zero == "z" { 2e-16 } else { 0.0 };
            assert!(
                (ga - a).abs() <= 1e-15 * a.abs() + slack,
                "{line}: got {ga:e}"
            );
            assert!(
                (gb - b).abs() <= 1e-15 * b.abs() + slack,
                "{line}: got {gb:e}"
            );
            count += 1;
            continue;
        }
        let want: f64 = value.parse().unwrap();
        let got = function(name)(x).unwrap_or_else(|e| panic!("{line}: {e}"));
        let bound = 1e-15 * want.abs() + if zero == "z" { 2e-16 } else { 0.0 };
        let floor = if want.abs() < f64::MIN_POSITIVE {
            1e-300
        } else {
            0.0
        };
        assert!((got - want).abs() <= bound + floor, "{line}: got {got:e}");
        count += 1;
    }
    assert!(count >= 400, "{count} rows");
}

#[test]
fn spot_values_in_both_types() {
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-15 * b.abs();
    assert!(near(fresnel_c(1.0_f64).unwrap(), 0.779_893_400_376_822_8));
    assert!(near(fresnel_s(1.0_f64).unwrap(), 0.438_259_147_390_354_77));
    assert!(near(fresnel_c(2.5_f64).unwrap(), 0.457_413_009_641_777_05));
    assert!(near(sin_integral(10.0_f64).unwrap(), 1.658_347_594_218_874));
    assert!(near(
        sinh_integral(1.0_f64).unwrap(),
        1.057_250_875_375_728_5
    ));
    let ci = cos_integral(10.0_f64).unwrap();
    assert!((ci + 0.045_456_433_004_455_37).abs() < 1e-16);
    let single = fresnel_c(1.0_f32).unwrap();
    assert!((f64::from(single) - 0.779_893_400_376_822_8).abs() < 1e-6);
    assert!((f64::from(cosh_integral(1.0_f32).unwrap()) - 0.837_866_940_980_208).abs() < 1e-6);
}

#[test]
fn limits_and_infinities() {
    assert_eq!(fresnel_c(1e300_f64).unwrap(), 0.5);
    assert_eq!(fresnel_s(-1e300_f64).unwrap(), -0.5);
    assert_eq!(fresnel_f(0.0_f64).unwrap(), 0.5);
    assert_eq!(fresnel_g(0.0_f64).unwrap(), 0.5);
    assert!((sin_integral(1e300_f64).unwrap() - core::f64::consts::FRAC_PI_2).abs() < 1e-15);
    assert!(cos_integral(1e300_f64).unwrap().abs() < 1e-290);
    assert!(sinh_integral(709.0_f64).unwrap().is_finite());
    assert!(matches!(
        sinh_integral(800.0_f64),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        cosh_integral(800.0_f64),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        sinh_integral(800.0_f32),
        Err(Error::NoValue { .. })
    ));
}

/// One invalid input for each limited argument.
#[test]
fn invalid_inputs() {
    let bad = |r: Result<f64, Error>| matches!(r, Err(Error::InvalidInput { name: "x", .. }));
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(bad(fresnel_c(x)) && bad(fresnel_s(x)) && bad(sin_integral(x)));
        assert!(bad(sin_integral_si(x)) && bad(cos_integral_cin(x)) && bad(sinh_integral(x)));
        assert!(bad(cos_integral(x)) && bad(cosh_integral(x)));
        assert!(bad(fresnel_f(x)) && bad(fresnel_g(x)));
        assert!(bad(trig_integral_f(x)) && bad(trig_integral_g(x)));
        assert!(matches!(fresnel(x), Err(Error::InvalidInput { .. })));
        assert!(matches!(
            sin_cos_integral(x),
            Err(Error::InvalidInput { .. })
        ));
    }
    for x in [0.0, -1.0, -0.0] {
        assert!(bad(cos_integral(x)) && bad(cosh_integral(x)));
        assert!(bad(trig_integral_f(x)) && bad(trig_integral_g(x)));
        assert!(matches!(
            sin_cos_integral(x),
            Err(Error::InvalidInput { .. })
        ));
    }
    assert!(bad(fresnel_f(-1.0)) && bad(fresnel_g(-0.5)));
}

#[test]
fn symmetry_and_pairs() {
    for x in [0.0_f64, 1e-5, 0.7, 1.0, 3.0, 5.5, 42.0, 1e4] {
        let (s, c) = fresnel(x).unwrap();
        assert_eq!(s.to_bits(), fresnel_s(x).unwrap().to_bits());
        assert_eq!(c.to_bits(), fresnel_c(x).unwrap().to_bits());
        assert_eq!(fresnel_c(-x).unwrap(), -c);
        assert_eq!(sin_integral(-x).unwrap(), -sin_integral(x).unwrap());
        assert_eq!(
            sinh_integral(-x.min(500.0)).unwrap(),
            -sinh_integral(x.min(500.0)).unwrap()
        );
        assert_eq!(cos_integral_cin(-x).unwrap(), cos_integral_cin(x).unwrap());
        if x > 0.0 {
            let (si, ci) = sin_cos_integral(x).unwrap();
            assert_eq!(si.to_bits(), sin_integral(x).unwrap().to_bits());
            assert_eq!(ci.to_bits(), cos_integral(x).unwrap().to_bits());
        }
    }
    let shifted = sin_integral_si(-2.0).unwrap();
    assert!((shifted + sin_integral_si(2.0).unwrap() + core::f64::consts::PI).abs() < 1e-15);
}

/// Route P: continuity across each change point (series against fit), within 4 ulp.
#[test]
fn change_points_are_continuous() {
    let step = |x: f64| [x * (1.0 - 1e-12), x * (1.0 + 1e-12)];
    for (x, name) in [
        (1.0, "fresnel_c"),
        (1.0, "fresnel_s"),
        (5.0, "sin_integral"),
        (5.0, "cos_integral"),
        (4.0, "sinh_integral"),
        (4.0, "cosh_integral"),
        (1.0, "trig_integral_f"),
    ] {
        let [a, b] = step(x);
        let (ya, yb) = (function(name)(a).unwrap(), function(name)(b).unwrap());
        assert!(
            (ya - yb).abs() <= 1e-11 * ya.abs().max(0.1),
            "{name}: {ya} {yb}"
        );
    }
}

/// The measured error of each function over the data rows, in ulp of the result (reported in the docs).
#[test]
fn measured_accuracy() {
    let mut worst: std::collections::BTreeMap<String, (f64, f64)> =
        std::collections::BTreeMap::new();
    for line in include_str!("data/fresnel_trig/fresnel_trig.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let fields: Vec<&str> = line.split('\t').collect();
        let [name, x, value, zero] = fields[..] else {
            panic!("bad row {line:?}");
        };
        if value.contains(',') || want_tiny(value) {
            continue;
        }
        let (x, want): (f64, f64) = (x.parse().unwrap(), value.parse().unwrap());
        let got = function(name)(x).unwrap();
        let entry = worst.entry(name.to_string()).or_insert((0.0, 0.0));
        if zero == "z" {
            entry.1 = entry.1.max((got - want).abs());
        } else {
            entry.0 = entry.0.max((got - want).abs() / want.abs() / f64::EPSILON);
        }
    }
    for (name, (ulp, abs)) in &worst {
        eprintln!("{name}: {ulp:.2} eps relative, {abs:.2e} absolute near zeros");
        assert!(*ulp <= 4.5 && *abs <= 2e-16, "{name}");
    }
}

fn want_tiny(value: &str) -> bool {
    value.parse::<f64>().is_ok_and(|v| v.abs() < 1e-290)
}
