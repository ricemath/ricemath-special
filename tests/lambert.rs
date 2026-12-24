//! Lambert W oracle replay, the defining identity and input edges.

use ricemath_special::lambert::{lambert_w_m1, lambert_w0};
use ricemath_special::{Error, Float};

/// Replay every row against route O, route X and named errors.
fn replay<T: Float>(data: &str) {
    let num = |field: &str| field.parse::<f64>().unwrap();
    let mut lines = data.lines().filter(|l| !l.starts_with('#'));
    let header = lines.next().unwrap();
    assert_eq!(header, "function\ta1\ta2\terror\to\tx\tscale\tk");
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let [function, a1, _, error, o, x, scale, k] = fields[..] else {
            panic!("bad row {line:?}");
        };
        let arg = T::from_f64(num(a1));
        let got: Result<T, Error> = match function {
            "lambert_w0" => lambert_w0(arg),
            "lambert_w_m1" => lambert_w_m1(arg),
            _ => panic!("unknown function {function}"),
        };
        let passes = match (error.strip_prefix("InvalidInput:"), got) {
            (Some(want), Err(Error::InvalidInput { name, .. })) => name == want,
            (None, Err(Error::NoValue { .. })) => error == "NoValue",
            (None, Ok(y)) if error == "-" => {
                let (y, o, x) = (y.to_f64(), num(o), num(x));
                let bound = num(k) * T::EPSILON.to_f64() * num(scale);
                (y - o).abs() <= bound && (y - x).abs() <= bound + (x - o).abs()
            }
            _ => false,
        };
        assert!(passes, "failed row {line:?}");
    }
}

#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/lambert/lambert.tsv"));
    replay::<f32>(include_str!("data/lambert/lambert_f32.tsv"));
}

/// Route P: `w exp(w) = x` within 64 eps of `|x|` away from the branch point, the branches
/// order and the special values.
fn identities<T: Float>() {
    let tol = |x: T| 64.0 * T::EPSILON.to_f64() * x.to_f64().abs();
    for x in [-0.3, -0.1, -1e-4, 1e-4, 0.2, 1.0, 5.0, 40.0, 1e6].map(T::from_f64) {
        let w = lambert_w0(x).unwrap();
        assert!((w * w.exp() - x).to_f64().abs() <= tol(x) * (1.0 + w.to_f64().abs()));
    }
    for x in [-0.36, -0.3, -0.1, -1e-3, -1e-20].map(T::from_f64) {
        let w = lambert_w_m1(x).unwrap();
        assert!(w <= -T::ONE, "x = {x}");
        assert!((w * w.exp() - x).to_f64().abs() <= tol(x) * (1.0 + w.to_f64().abs()));
        assert!(lambert_w0(x).unwrap() >= -T::ONE);
    }
    let e_inv = T::from_f64(core::f64::consts::E.recip());
    assert_eq!(lambert_w0(T::ZERO).unwrap().to_f64(), 0.0);
    let one = lambert_w0(T::from_f64(core::f64::consts::E)).unwrap();
    assert!((one - T::ONE).abs() <= T::EPSILON * T::TWO);
    let near = 4.0 * T::EPSILON.to_f64().sqrt();
    assert!((lambert_w0(-e_inv).unwrap().to_f64() + 1.0).abs() <= near);
    assert!((lambert_w_m1(-e_inv).unwrap().to_f64() + 1.0).abs() <= near);
}

/// A sweep over both branches: no step limit is reached and the residual of `w exp(w) = x` is small.
fn sweep<T: Float>() {
    for i in 1..2000_u32 {
        let t = f64::from(i) / 2000.0;
        let low = T::from_f64(-0.367_879 * t);
        let w = lambert_w_m1(low).unwrap();
        let r = (w * w.exp() - low).to_f64().abs();
        assert!(
            r <= 64.0 * T::EPSILON.to_f64() * low.to_f64().abs(),
            "x = {low}"
        );
        let x = T::from_f64(-0.367_879 + t * 40.0 * t);
        let w = lambert_w0(x).unwrap();
        let r = (w * w.exp() - x).to_f64().abs();
        assert!(
            r <= 64.0 * T::EPSILON.to_f64() * x.to_f64().abs() * (1.0 + w.to_f64().abs()),
            "x = {x}"
        );
    }
}

#[test]
fn route_p_sweep() {
    sweep::<f64>();
    sweep::<f32>();
}

#[test]
fn route_p() {
    identities::<f64>();
    identities::<f32>();
}

#[test]
fn input_edges() {
    assert!(matches!(
        lambert_w0(-0.368_f64),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        lambert_w0(f32::INFINITY),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(lambert_w_m1(0.0_f64), Err(Error::NoValue { .. })));
    assert!(matches!(
        lambert_w_m1(1.0_f32),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(lambert_w0(f64::MAX).is_ok());
    assert!(lambert_w0(f32::MAX).is_ok());
    assert!(lambert_w_m1(-f64::MIN_POSITIVE).is_ok());
}
