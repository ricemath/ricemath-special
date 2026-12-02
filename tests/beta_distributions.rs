//! Given distribution oracle rows, replay O/X and independent route P identities.
use ricemath_special::incomplete_beta::{binomial_cdf, f_cdf, f_sf, student_t_cdf};
use ricemath_special::{Error, Float};
fn replay<T: Float>(data: &str) {
    let mut rows = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let fields: Vec<_> = line.split_whitespace().collect();
        let [function, a, b, c, oracle, scale, k, scipy, error] = fields.as_slice() else {
            panic!("invalid row: {line}");
        };
        let [a, b, c] = [a, b, c].map(|s| T::from_f64(s.parse().unwrap()));
        let actual = match *function {
            "student_t_cdf" => student_t_cdf(a, b),
            "f_cdf" => f_cdf(a, b, c),
            "f_sf" => f_sf(a, b, c),
            "binomial_cdf" => binomial_cdf(a, b, c),
            _ => panic!("unknown function: {line}"),
        };
        if *error == "-" {
            let y = actual.unwrap().to_f64();
            let o: f64 = oracle.parse().unwrap();
            let scale: f64 = scale.parse().unwrap();
            let k: f64 = k.parse().unwrap();
            let reference: f64 = scipy.parse().unwrap();
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!(y.is_finite() && scale >= 0.0 && k >= 16.0);
            assert!((y - o).abs() <= bound, "{line}: {y}");
            assert!((reference - o).abs() <= 1e-6 * scale, "route X: {line}");
            assert!((y - reference).abs() <= bound + 1e-6 * scale);
        } else {
            let expected = error.strip_prefix("InvalidInput_").unwrap();
            assert!(matches!(actual, Err(Error::InvalidInput { name, .. }) if name == expected));
        }
        rows += 1;
    }
    assert_eq!(rows, 32);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/beta_distributions.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/beta_distributions_f32.tsv"));
}
fn properties<T: Float>() {
    let bound = 64.0 * T::EPSILON.to_f64();
    assert_eq!(binomial_cdf(T::ZERO, T::ZERO, T::ZERO), Ok(T::ONE));
    for t in [-100.0, -2.0, -1e-10, 0.0, 0.5, 2.0, 100.0] {
        let t = T::from_f64(t);
        let expected = 0.5 + libm::atan(t.to_f64()) / core::f64::consts::PI;
        assert!((student_t_cdf(T::ONE, t).unwrap().to_f64() - expected).abs() <= bound);
        let expected = T::HALF + t / (T::TWO * (T::TWO + t * t).sqrt());
        assert!(
            (student_t_cdf(T::TWO, t).unwrap() - expected)
                .abs()
                .to_f64()
                <= bound
        );
        for df in [T::HALF, T::from_f64(10.0)] {
            let sum = student_t_cdf(df, t).unwrap() + student_t_cdf(df, -t).unwrap();
            assert!((sum - T::ONE).abs().to_f64() <= bound);
        }
    }
    for x in [T::ZERO, T::HALF, T::ONE, T::from_f64(1e6), T::MAX] {
        let sum = f_cdf(T::from_f64(10.0), T::from_f64(3.0), x).unwrap()
            + f_sf(T::from_f64(10.0), T::from_f64(3.0), x).unwrap();
        assert!((sum - T::ONE).abs().to_f64() <= bound);
    }
    for n in [T::ONE, T::from_f64(10.0), T::from_f64(1000.0)] {
        for p in [
            T::ZERO,
            T::from_f64(1e-12),
            T::HALF,
            T::from_f64(0.99),
            T::ONE,
        ] {
            let y = binomial_cdf(n - T::ONE, n, p).unwrap();
            assert!((y - (T::ONE - p.powf(n))).abs().to_f64() <= bound);
        }
    }
    assert_eq!(student_t_cdf(T::ONE, -T::MAX), Ok(T::ZERO));
    assert_eq!(student_t_cdf(T::ONE, T::MAX), Ok(T::ONE));
}
#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}
