//! `Ei`, `Ein`, `li` oracle replay (mpmath, scipy), identities, input edges and `_u` forms.

use ricemath_special::expint_ei::{
    expint_ei, expint_ei_propagate, expint_ei_scaled, expint_ei_scaled_propagate,
    expint_ei_scaled_u, expint_ei_u, expint_ein, expint_ein_propagate, expint_ein_u, log_integral,
    log_integral_offset, log_integral_offset_propagate, log_integral_offset_u,
    log_integral_propagate, log_integral_u,
};
use ricemath_special::incomplete_gamma::expint_e1;
use ricemath_special::uncertain::Measured;
use ricemath_special::{Error, Float};

fn call<T: Float>(name: &str, x: T) -> Result<T, Error> {
    match name {
        "expint_ein" => expint_ein(x),
        "expint_ei" => expint_ei(x),
        "expint_ei_scaled" => expint_ei_scaled(x),
        "log_integral" => log_integral(x),
        "log_integral_offset" => log_integral_offset(x),
        _ => panic!("unknown function {name}"),
    }
}

#[test]
fn oracle_rows() {
    let num = |s: &str| s.parse::<f64>().unwrap();
    let data = include_str!("data/ei/ei.tsv");
    let mut lines = data.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next().unwrap(),
        "function\tx\terror\to\tpeer\tscale\tk"
    );
    let mut near = 0;
    let (mut count, mut worst) = (0, std::collections::BTreeMap::<String, (f64, f64)>::new());
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let [name, x, error, o, peer, scale, k] = f[..] else {
            panic!("bad row {line:?}");
        };
        let got = call::<f64>(name, num(x));
        match error {
            "-" => {
                let y = got.unwrap_or_else(|e| panic!("{line}: {e:?}"));
                let rel = (y - num(o)).abs() / num(scale);
                let w = worst.entry(name.to_string()).or_insert((0.0, 0.0));
                if rel / f64::EPSILON > w.0 {
                    *w = (rel / f64::EPSILON, num(x));
                }
                if rel > num(k) * f64::EPSILON {
                    eprintln!("LARGE row {line:?}: rel {:e}", rel / f64::EPSILON);
                }
                assert!(
                    rel <= num(k) * f64::EPSILON,
                    "row {line:?}: got {y:e}, rel {rel:e}"
                );
                let p = num(peer);
                if p.is_finite() && num(scale) > 1e-290 {
                    assert!((y - p).abs() <= 1e-6 * y.abs() + 1e-14, "peer {line:?}");
                }
                let near_zero = (name == "expint_ei"
                    && (num(x) - 0.372_507_410_781_366_6).abs() < 1.1e-6)
                    || (name == "log_integral" && (num(x) - 1.451_369_234_883_381).abs() < 1e-5);
                if near_zero {
                    assert!(
                        rel <= 4.0 * f64::EPSILON,
                        "near the zero: {line:?} rel {rel:e}"
                    );
                    near += 1;
                }
                count += 1;
            }
            "-inf" => assert_eq!(got, Ok(f64::NEG_INFINITY), "{line}"),
            "NoValue" => assert!(matches!(got, Err(Error::NoValue { .. })), "{line}"),
            want => {
                let want = want.strip_prefix("InvalidInput:").unwrap();
                assert!(
                    matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                    "{line}"
                );
            }
        }
    }
    assert!(near >= 50, "only {near} rows near a zero");
    assert!(count >= 300, "only {count} value rows");
    eprintln!("worst error in eps and x: {worst:?}");
}

#[test]
fn f32_values() {
    // Route O values rounded to f32: the f32 call is the rounded f64 value.
    for (name, x) in [
        ("expint_ei", 1.0_f32),
        ("expint_ein", -3.0),
        ("log_integral", 100.0),
        ("expint_ei_scaled", 50.0),
    ] {
        let y32 = call::<f32>(name, x).unwrap();
        let y64 = call::<f64>(name, f64::from(x)).unwrap();
        assert_eq!(y32, y64 as f32, "{name}");
    }
    assert!(matches!(expint_ei(100.0_f32), Err(Error::NoValue { .. })));
}

#[test]
fn spot_values() {
    let near = |a: f64, b: f64| assert!((a - b).abs() <= 8.0 * f64::EPSILON * b.abs(), "{a} {b}");
    near(expint_ei(1.0_f64).unwrap(), 1.8951178163559368);
    near(expint_ei(-1.0_f64).unwrap(), -0.21938393439552027);
    near(expint_ein(1.0_f64).unwrap(), 0.79659959929705313);
    near(log_integral(2.0_f64).unwrap(), 1.0451637801174928);
    near(log_integral(1e6_f64).unwrap(), 78627.549159462182);
    near(log_integral_offset(1e6_f64).unwrap(), 78626.503995682064);
}

#[test]
fn route_p_identities() {
    for x in [0.1_f64, 0.7, 1.5, 3.0, 12.0, 30.0] {
        // 6.2.6 and 6.2.7: Ei(-x) = -E1(x) and Ei(x) = -Ein(-x) + ln x + gamma.
        assert_eq!(expint_ei(-x).unwrap(), -expint_e1(x).unwrap());
        let lhs = expint_ei(x).unwrap();
        let rhs = -expint_ein(-x).unwrap() + x.ln() + 0.577_215_664_901_532_9;
        assert!(
            (lhs - rhs).abs() <= 64.0 * f64::EPSILON * lhs.abs().max(1.0),
            "{x}"
        );
        // scaled form
        let s = expint_ei_scaled(x).unwrap();
        assert!((s - lhs * (-x).exp()).abs() <= 16.0 * f64::EPSILON * s.abs());
    }
    // li(x) = Ei(ln x), and the offset
    for x in [0.3_f64, 5.0, 100.0, 1e5] {
        let (a, b) = (log_integral(x).unwrap(), expint_ei(x.ln()).unwrap());
        assert!((a - b).abs() <= 64.0 * f64::EPSILON * a.abs(), "{x}");
    }
    for x in [2.5_f64, 3.0, 50.0] {
        let d = log_integral(x).unwrap() - log_integral(2.0).unwrap();
        assert!((log_integral_offset(x).unwrap() - d).abs() <= 64.0 * f64::EPSILON * d.abs());
    }
    // zero of Ei and of li: sign changes
    assert!(expint_ei(0.3725_f64).unwrap() < 0.0 && expint_ei(0.3726_f64).unwrap() > 0.0);
    assert!(log_integral(1.4513_f64).unwrap() < 0.0 && log_integral(1.4514_f64).unwrap() > 0.0);
    // large arguments do not overflow in the scaled form; the slope check dEin/dx at 0
    let big = expint_ei_scaled(1e300_f64).unwrap();
    assert!((big * 1e300 - 1.0).abs() < 1e-15);
    let neg = expint_ei_scaled(-1e300_f64).unwrap();
    assert!((neg * -1e300 - 1.0).abs() < 1e-15, "{neg}");
    assert!((expint_ei_scaled(-1000.0_f64).unwrap() * -1000.0 - 1.0).abs() < 2e-3);
}

#[test]
fn input_edges() {
    assert_eq!(expint_ei(0.0_f64), Ok(f64::NEG_INFINITY));
    assert_eq!(expint_ein(0.0_f64), Ok(0.0));
    assert_eq!(log_integral(0.0_f64), Ok(0.0));
    assert_eq!(log_integral(1.0_f64), Ok(f64::NEG_INFINITY));
    assert_eq!(log_integral_offset(2.0_f64), Ok(0.0));
    for f in [
        expint_ei::<f64>,
        expint_ein,
        expint_ei_scaled,
        log_integral,
        log_integral_offset,
    ] {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(f(bad), Err(Error::InvalidInput { name: "x", .. })));
        }
    }
    assert!(matches!(
        log_integral(-1.0_f64),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        log_integral_offset(1.5_f64),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(expint_ei(800.0_f64), Err(Error::NoValue { .. })));
    assert!(matches!(expint_ein(-800.0_f64), Err(Error::NoValue { .. })));
}

#[test]
fn uncertainty_forms() {
    let m = |x: f64| Measured::new(x, 0.01).unwrap();
    let sd = |r: ricemath_special::uncertain::Uncertain<f64>| r.std_dev;
    let close = |a: f64, b: f64| assert!((a - b).abs() <= 1e-12 * b.abs(), "{a} {b}");
    close(sd(expint_ei_u(m(1.0)).unwrap()), 0.01 * 1.0_f64.exp());
    close(
        sd(expint_ein_u(m(1.0)).unwrap()),
        0.01 * (1.0 - (-1.0_f64).exp()).abs(),
    );
    close(sd(log_integral_u(m(100.0)).unwrap()), 0.01 / 100.0_f64.ln());
    close(
        sd(log_integral_offset_u(m(100.0)).unwrap()),
        0.01 / 100.0_f64.ln(),
    );
    let s = expint_ei_scaled(5.0_f64).unwrap();
    close(
        sd(expint_ei_scaled_u(m(5.0)).unwrap()),
        0.01 * (0.2 - s).abs(),
    );
    assert!(expint_ei_u(m(0.0)).is_err());
    assert!(log_integral_u(m(1.0)).is_err());
    assert!(expint_ei_u(Measured::new(f64::NAN, 0.0).unwrap()).is_err());
    let g = expint_ein_propagate([2.0_f64], [0.0], None)
        .unwrap()
        .gradient[0];
    close(g, (1.0 - (-2.0_f64).exp()) / 2.0);
    assert!(
        (expint_ein_propagate([0.0_f64], [0.0], None)
            .unwrap()
            .gradient[0]
            - 1.0)
            .abs()
            < 1e-15
    );
    assert!(
        expint_ei_propagate([2.0_f64], [0.1], None)
            .unwrap()
            .output
            .std_dev
            > 0.0
    );
    assert!(expint_ei_scaled_propagate([2.0_f64], [0.0], None).is_ok());
    assert!(log_integral_propagate([5.0_f64], [0.0], None).is_ok());
    assert!(log_integral_offset_propagate([5.0_f64], [0.0], None).is_ok());
}
