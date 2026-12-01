//! Given complement oracle rows and identities, both float types meet their bounds.
mod common;

use ricemath_special::incomplete_beta::{beta_inc, beta_inc_c};
use ricemath_special::{Error, Float};

fn replay<T: Float>(data: &str, expected_rows: usize) {
    let mut rows = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let fields: Vec<_> = line.split_whitespace().collect();
        let ["beta_inc_c", a, b, x, oracle, scale, k, scipy, error] = fields.as_slice() else {
            panic!("invalid row: {line}");
        };
        let actual = beta_inc_c(
            T::from_f64(a.parse().unwrap()),
            T::from_f64(b.parse().unwrap()),
            T::from_f64(x.parse().unwrap()),
        );
        match *error {
            "InvalidInput_a" => {
                assert!(matches!(actual, Err(Error::InvalidInput { name: "a", .. })));
            }
            "InvalidInput_b" => {
                assert!(matches!(actual, Err(Error::InvalidInput { name: "b", .. })));
            }
            "InvalidInput_x" => {
                assert!(matches!(actual, Err(Error::InvalidInput { name: "x", .. })));
            }
            "-" => {
                let y = actual.unwrap().to_f64();
                let o: f64 = oracle.parse().unwrap();
                let scale: f64 = scale.parse().unwrap();
                let k: f64 = k.parse().unwrap();
                let reference: f64 = scipy.parse().unwrap();
                assert!(y.is_finite() && scale >= 0.0 && k >= 16.0);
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
    assert_eq!(rows, expected_rows);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/beta_inc_c.tsv"), 46);
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/beta_inc_c_f32.tsv"), 44);
}

fn properties<T: Float>() {
    for (a, b) in [
        (0.5, 0.5),
        (2.0, 3.0),
        (10.0, 0.001),
        (0.001, 5.0),
        (50.0, 50.0),
        (200.0, 10.0),
    ] {
        let (a, b) = (T::from_f64(a), T::from_f64(b));
        for x in [T::HALF, T::from_f64(0.25)] {
            let q = beta_inc_c(a, b, x).unwrap();
            assert!(common::close(q, beta_inc(b, a, T::ONE - x).unwrap(), 64.0));
            let p = beta_inc(a, b, x).unwrap();
            if p >= T::from_f64(0.25) && q >= T::from_f64(0.25) {
                assert!(common::close(p + q, T::ONE, 4.0));
            }
        }
        assert_eq!(beta_inc_c(a, b, T::ZERO), Ok(T::ONE));
        assert_eq!(beta_inc_c(a, b, T::ONE), Ok(T::ZERO));
    }
    let x = T::from_f64(0.9);
    let tail = T::ONE - x;
    assert!(common::close(
        beta_inc_c(T::ONE, T::from_f64(3.0), x).unwrap(),
        tail * tail * tail,
        64.0
    ));
}

#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn existing_beta_inc_rows() {
    let f64_rows = common::replay::<f64, _>("beta_inc", |a| beta_inc(a[0], a[1], a[2]));
    let f32_rows = common::replay::<f32, _>("beta_inc", |a| beta_inc(a[0], a[1], a[2]));
    assert_eq!((f64_rows.rows, f64_rows.error_rows), (1112, 15));
    assert_eq!((f32_rows.rows, f32_rows.error_rows), (756, 15));
}

#[test]
fn input_check_precedence_and_exact_midpoint() {
    assert!(matches!(
        beta_inc_c(0.0, -1.0, f64::NAN),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        beta_inc_c(1.0, -1.0, 1.0),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        beta_inc_c(0.0, 1.0, 0.0),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            beta_inc_c(1.0, 1.0, v),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
    assert_eq!(beta_inc_c(50.0_f64, 50.0, 0.5), Ok(0.5));
    assert_eq!(beta_inc_c(50.0_f32, 50.0, 0.5), Ok(0.5));
}
