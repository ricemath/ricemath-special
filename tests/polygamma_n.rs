//! Given oracle rows or identities, higher derivatives satisfy their stated bounds.
mod common;

use ricemath_special::polygamma::{digamma, polygamma, trigamma};
use ricemath_special::{Error, Float};

fn replay<T: Float>(data: &str) {
    let mut rows = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let fields: Vec<_> = line.split_whitespace().collect();
        let ["polygamma", n, x, oracle, scale, k, scipy, error] = fields.as_slice() else {
            panic!("invalid row: {line}");
        };
        let n = n.parse().unwrap();
        let x = T::from_f64(x.parse().unwrap());
        let actual = polygamma(n, x);
        match *error {
            "InvalidInput_n" => {
                assert!(matches!(actual, Err(Error::InvalidInput { name: "n", .. })));
            }
            "InvalidInput_x" => {
                assert!(matches!(actual, Err(Error::InvalidInput { name: "x", .. })));
            }
            "NoValue" => assert!(matches!(actual, Err(Error::NoValue { .. }))),
            "-" => {
                let y = actual.unwrap().to_f64();
                let o: f64 = oracle.parse().unwrap();
                let scale: f64 = scale.parse().unwrap();
                let k: f64 = k.parse().unwrap();
                let reference: f64 = scipy.parse().unwrap();
                assert!(y.is_finite() && scale > 0.0 && k >= 16.0);
                assert!(
                    (y - o).abs() <= k * T::EPSILON.to_f64() * scale,
                    "{line}: {y}"
                );
                assert!((reference - o).abs() <= 1e-6 * scale, "route X: {line}");
                assert!((y - reference).abs() <= (1e-6 + k * T::EPSILON.to_f64()) * scale);
            }
            _ => panic!("unknown error: {line}"),
        }
        rows += 1;
    }
    assert_eq!(rows, 30);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/polygamma_n.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/polygamma_n_f32.tsv"));
}

fn recurrence<T: Float>() {
    for (n, name) in [(0, "digamma"), (1, "trigamma")] {
        let report = common::replay::<T, _>(name, |a| polygamma(n, a[0]));
        assert!(report.rows > report.error_rows && report.error_rows > 0);
    }
    for n in [2, 3] {
        for x in [0.5, 3.0, 12.5] {
            let x = T::from_f64(x);
            let p = polygamma(n, x).unwrap();
            let next = polygamma(n, x + T::ONE).unwrap();
            let term = if n == 2 { -T::TWO } else { T::from_f64(6.0) }
                / x.powf(T::from_f64(f64::from(n + 1)));
            assert!(common::close(p, next + term, 256.0));
        }
    }
    assert!(common::close(
        polygamma(2, T::ONE).unwrap(),
        T::from_f64(-2.404_113_806_319_188_5),
        64.0
    ));
}

#[test]
fn identities() {
    recurrence::<f64>();
    recurrence::<f32>();
    for x in [0.5_f64, 1.5, -2.5, 40.0] {
        assert_eq!(
            polygamma(0, x).unwrap().to_bits(),
            digamma(x).unwrap().to_bits()
        );
        assert_eq!(
            polygamma(1, x).unwrap().to_bits(),
            trigamma(x).unwrap().to_bits()
        );
        let x = <f32 as Float>::from_f64(x);
        assert_eq!(
            polygamma(0, x).unwrap().to_bits(),
            digamma(x).unwrap().to_bits()
        );
        assert_eq!(
            polygamma(1, x).unwrap().to_bits(),
            trigamma(x).unwrap().to_bits()
        );
    }
}

#[test]
fn boundaries_and_error_precedence() {
    assert!(matches!(
        polygamma(65, f64::NAN),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        polygamma(u32::MAX, 1.0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    for x in [-0.0, -3.0] {
        assert_eq!(polygamma(2, x), trigamma(x));
    }
    for x in [f64::NAN, f64::NEG_INFINITY] {
        assert!(matches!(
            polygamma(2, x),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
    assert!(matches!(polygamma(2, 1e-300), Err(Error::NoValue { .. })));
    assert!(matches!(
        polygamma(64, 0.001_f32),
        Err(Error::NoValue { .. })
    ));
    // The upper supported order has finite values even when its factorial exceeds f32.
    let a = polygamma(64, 74.0_f32).unwrap();
    let b = polygamma(64, 75.0_f32).unwrap();
    assert!(a.is_finite() && a < b && b < 0.0);
    assert!(polygamma(64, 1e300_f64).unwrap().abs() <= f64::MIN_POSITIVE);
}
