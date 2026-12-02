//! Zeta-family oracle replay, identities and input edges.

use ricemath_special::polygamma::{hurwitz_zeta, polygamma, zeta, zetac};
use ricemath_special::{Error, Float};

/// Replay every row against route O, route X and named errors.
fn replay<T: Float>(data: &str) {
    let num = |field: &str| field.parse::<f64>().unwrap();
    let mut lines = data.lines().filter(|l| !l.starts_with('#'));
    let header = lines.next().unwrap();
    assert_eq!(header, "function\ta1\ta2\terror\to\tx\tscale\tk");
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let [function, a1, a2, error, o, x, scale, k] = fields[..] else {
            panic!("bad row {line:?}");
        };
        let got: Result<T, Error> = match function {
            "hurwitz_zeta" => hurwitz_zeta(T::from_f64(num(a1)), T::from_f64(num(a2))),
            "zeta" => zeta(T::from_f64(num(a1))),
            "zetac" => zetac(T::from_f64(num(a1))),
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
    replay::<f64>(include_str!("data/zeta.tsv"));
    replay::<f32>(include_str!("data/zeta_f32.tsv"));
}

/// Given both float types, the defining identities agree within 64 epsilon units.
fn identities<T: Float>() {
    let close = |a: T, b: T| assert!((a - b).abs() <= T::from_f64(64.0) * T::EPSILON * b.abs());
    close(zeta(T::TWO).unwrap(), T::PI * T::PI / T::from_f64(6.0));
    close(zeta(-T::ONE).unwrap(), -T::ONE / T::from_f64(12.0));
    assert_eq!(zeta(-T::TWO).unwrap(), T::ZERO);
    for s in [1.1, 2.0, 3.0, 5.0].map(T::from_f64) {
        close(hurwitz_zeta(s, T::ONE).unwrap(), zeta(s).unwrap());
        for q in [0.125, 0.5, 1.0, 7.5].map(T::from_f64) {
            close(
                hurwitz_zeta(s, q).unwrap() - hurwitz_zeta(s, q + T::ONE).unwrap(),
                q.powf(-s),
            );
            close(
                polygamma(2, q).unwrap(),
                -T::TWO * hurwitz_zeta(T::from_f64(3.0), q).unwrap(),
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
fn input_edges() {
    assert!(matches!(
        hurwitz_zeta(0.5, f64::NAN),
        Err(Error::InvalidInput { name: "s", .. })
    ));
    assert!(matches!(
        hurwitz_zeta(2.0, f64::from_bits(1)),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(zeta(-301.0_f64), Err(Error::NoValue { .. })));
    assert_eq!(zeta(-1000.0_f64).unwrap(), 0.0);
    assert!(zetac(100.0_f32).unwrap() > 0.0);
}

#[test]
fn finite_extremes() {
    for s in [f64::MAX, 1e10] {
        assert_eq!(zeta(s).unwrap(), 1.0);
        assert_eq!(zetac(s).unwrap(), 0.0);
    }
    let tiny_negative = zeta(-1e-12_f64).unwrap();
    assert!((tiny_negative + 0.5).abs() < 1e-12);
    assert_eq!(zeta(-f64::from_bits(1)).unwrap(), -0.5);
    assert!(hurwitz_zeta(2.0_f64, 1e300).unwrap() > 0.0);
    for s in [1.0 - f64::EPSILON, 1.0 + f64::EPSILON] {
        assert!(((s - 1.0) * zeta(s).unwrap() - 1.0).abs() < 8.0 * f64::EPSILON);
    }
}
