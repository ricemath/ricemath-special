//! Independent oracle replay and route P for real binomial and log rising factorial.
use ricemath_special::gamma_ratio::{binomial, ln_binomial, ln_pochhammer, pochhammer};
use ricemath_special::{Error, Float};

fn replay<T: Float>(data: &str) {
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, a, b, error, o, x, scale, k] = fields[..] else {
            panic!("bad row {line}");
        };
        let num = |s: &str| s.parse::<f64>().unwrap();
        let (a, b) = (T::from_f64(num(a)), T::from_f64(num(b)));
        let got = match function {
            "binomial" => binomial(a, b),
            "ln_binomial" => ln_binomial(a, b),
            "ln_pochhammer" => ln_pochhammer(a, b),
            _ => panic!("unknown function {function}"),
        };
        let passes = match got {
            Err(Error::InvalidInput { name, .. }) => error == format!("InvalidInput:{name}"),
            Err(Error::NoValue { .. }) => error == "NoValue",
            Ok(y) if error == "-" => {
                let (y, o, x) = (y.to_f64(), num(o), num(x));
                let bound = num(k) * T::EPSILON.to_f64() * num(scale);
                (y - o).abs() <= bound && (y - x).abs() <= bound.max(1e-6 * num(scale))
            }
            _ => false,
        };
        assert!(passes, "failed {line}: {got:?}");
    }
}

#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/binomial.tsv"));
    replay::<f32>(include_str!("data/binomial_f32.tsv"));
}

fn identities<T: Float>() {
    let close = |a: T, b: T, units: f64| {
        assert!(
            (a - b).abs() <= T::from_f64(units) * T::EPSILON * a.abs().max(T::ONE),
            "{a} != {b}"
        );
    };
    for n in [0.5, 3.0, 10.0, 52.5].map(T::from_f64) {
        for k in [T::ZERO, T::from_f64(0.25), n / T::TWO] {
            let a = binomial(n, k).unwrap();
            close(a, binomial(n, n - k).unwrap(), 16.0);
            close(a, ln_binomial(n, k).unwrap().exp(), 128.0);
        }
        assert_eq!(binomial(n, n).unwrap(), T::ONE);
        assert_eq!(ln_binomial(n, n).unwrap(), T::ZERO);
    }
    for x in [0.001, 0.5, 7.0, 10000.0].map(T::from_f64) {
        for n in [T::ZERO, T::HALF, T::TWO] {
            close(
                ln_pochhammer(x, n).unwrap(),
                pochhammer(x, n).unwrap().ln(),
                128.0,
            );
        }
    }
}

#[test]
fn route_p() {
    identities::<f64>();
    identities::<f32>();
}

#[test]
fn pascal_integer_values() {
    for n in 2..=30 {
        for k in 1..n {
            let (n, k) = (f64::from(n), f64::from(k));
            assert_eq!(
                binomial(n, k).unwrap(),
                binomial(n - 1.0, k - 1.0).unwrap() + binomial(n - 1.0, k).unwrap()
            );
        }
    }
}

#[test]
fn input_edges() {
    assert_eq!(binomial(-0.5_f64, 0.0).unwrap(), 1.0);
    assert!(binomial(-0.5_f64, -0.25).unwrap() > 0.0);
    for (x, n) in [(f64::from_bits(1), 1.0), (1e300, 1e-10)] {
        let y = ln_pochhammer(x, n).unwrap();
        let expected = if n == 1.0 { x.ln() } else { n * x.ln() };
        assert!((y - expected).abs() <= 32.0 * f64::EPSILON * expected.abs());
    }
    assert_eq!(ln_pochhammer(f32::from_bits(1), -0.0).unwrap(), 0.0);
    assert!(ln_pochhammer(f32::from_bits(1), 1.0).unwrap().is_finite());
    assert!(matches!(
        binomial(f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        ln_pochhammer(0.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "x", .. })
    ));
}
