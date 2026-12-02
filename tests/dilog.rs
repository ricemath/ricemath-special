//! Given generated oracle rows, both float types satisfy routes O, X and P.

use ricemath_special::polygamma::{dilog, dirichlet_eta};
use ricemath_special::{Error, Float};

/// Replay every row against route O, route X and named errors.
fn replay<T: Float>(data: &str) {
    let num = |field: &str| field.parse::<f64>().unwrap();
    let mut lines = data.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next().unwrap(), "function\ta1\terror\to\tx\tscale\tk");
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let [function, a1, error, o, x, scale, k] = fields[..] else {
            panic!("bad row {line:?}");
        };
        let got: Result<T, Error> = match function {
            "dilog" => dilog(T::from_f64(num(a1))),
            "dirichlet_eta" => dirichlet_eta(T::from_f64(num(a1))),
            _ => panic!("unknown function {function}"),
        };
        let passes = match (error.strip_prefix("InvalidInput:"), got) {
            (Some(want), Err(Error::InvalidInput { name, .. })) => name == want,
            (None, Err(Error::NoValue { .. })) => error == "NoValue",
            (None, Ok(y)) if error == "-" => {
                let (y, o, x) = (y.to_f64(), num(o), num(x));
                let bound = num(k) * T::EPSILON.to_f64() * num(scale);
                (y - o).abs() <= bound
                    && (!x.is_finite() || (y - x).abs() <= bound + 1e-6 * num(scale))
            }
            _ => false,
        };
        assert!(passes, "failed row {line:?}");
    }
}

#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/dilog.tsv"));
    replay::<f32>(include_str!("data/dilog_f32.tsv"));
}

/// Given finite arguments, functional equations hold for both float types.
fn identities<T: Float>() {
    let close = |a: T, b: T| {
        assert!((a - b).abs() <= T::from_f64(64.0) * T::EPSILON * b.abs());
    };
    let sixth = T::PI * T::PI / T::from_f64(6.0);
    close(dilog(T::ONE).unwrap(), sixth);
    close(dilog(-T::ONE).unwrap(), -sixth / T::TWO);
    assert_eq!(dirichlet_eta(-T::TWO).unwrap(), T::ZERO);
    for x in [0.01, 0.25, 0.5, 0.75, 0.99].map(T::from_f64) {
        close(
            dilog(x).unwrap() + dilog(T::ONE - x).unwrap(),
            sixth - x.ln() * (-x).ln_1p(),
        );
        let positive = dilog(x).unwrap();
        let negative = dilog(-x).unwrap();
        let square = dilog(x * x).unwrap() / T::TWO;
        // Scale the residual by its operands because opposite signs cancel.
        assert!(
            (positive + negative - square).abs()
                <= T::from_f64(64.0)
                    * T::EPSILON
                    * (positive.abs() + negative.abs() + square.abs())
        );
    }
}

#[test]
fn route_p() {
    identities::<f64>();
    identities::<f32>();
}

#[test]
fn input_edges() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            dilog(x),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            dirichlet_eta(x),
            Err(Error::InvalidInput { name: "s", .. })
        ));
    }
    assert!(dilog(-f64::MAX).unwrap().is_finite());
    assert!(dilog(-f32::MAX).unwrap().is_finite());
    assert_eq!(dilog(f64::from_bits(1)).unwrap(), f64::from_bits(1));
    assert_eq!(dirichlet_eta(f64::MAX).unwrap(), 1.0);
    assert_eq!(dirichlet_eta(-1000.0_f64).unwrap(), 0.0);
    assert!(matches!(
        dirichlet_eta(-1001.0_f64),
        Err(Error::NoValue { .. })
    ));
    for s in [1.0 - f64::EPSILON, 1.0 + f64::EPSILON] {
        assert!((dirichlet_eta(s).unwrap() - libm::log(2.0)).abs() < 8.0 * f64::EPSILON);
    }
}
