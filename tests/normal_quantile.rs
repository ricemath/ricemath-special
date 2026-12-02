//! Independent oracle replay and defining identities for normal quantiles.
use ricemath_special::erf_inv::{ln_normal_quantile, normal_quantile, normal_quantile_upper};
use ricemath_special::erfcx::{ln_normal_cdf, normal_cdf};
use ricemath_special::{Error, Float};

fn replay<T: Float>(data: &str) {
    let num = |s: &str| s.parse::<f64>().unwrap();
    let mut lines = data.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next().unwrap(),
        "function\ta1\terror\to\tx\tscale\tk\tkx"
    );
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, a, error, o, x, scale, k, kx] = fields[..] else {
            panic!("bad row {line}")
        };
        let a = T::from_f64(num(a));
        let got = match function {
            "normal_quantile" => normal_quantile(a),
            "normal_quantile_upper" => normal_quantile_upper(a),
            "ln_normal_quantile" => ln_normal_quantile(a),
            _ => panic!("unknown function {function}"),
        };
        let passes = match got {
            Err(Error::InvalidInput { name, .. }) => {
                error.strip_prefix("InvalidInput:") == Some(name)
            }
            Err(Error::NoValue { .. }) => error == "NoValue",
            Ok(y) if error == "-" => {
                let bound = num(k) * T::EPSILON.to_f64() * num(scale);
                (y.to_f64() - num(o)).abs() <= bound
                    && (y.to_f64() - num(x)).abs() <= num(kx) * T::EPSILON.to_f64() * num(scale)
            }
            _ => false,
        };
        assert!(passes, "{line}: {got:?}");
    }
}

/// Given generated tables, when all APIs run, then both independent routes and errors agree.
#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/normal_quantile.tsv"));
    replay::<f32>(include_str!("data/normal_quantile_f32.tsv"));
}

fn identities<T: Float>() {
    let close = |a: T, b: T| assert!((a - b).abs() <= T::from_f64(256.0) * T::EPSILON * b.abs());
    let mut previous = -T::INFINITY;
    for p in [1e-30, 1e-6, 0.1, 0.25, 0.5, 0.75, 0.99].map(T::from_f64) {
        let x = normal_quantile(p).unwrap();
        assert!(x > previous);
        previous = x;
        close(normal_cdf(x).unwrap(), p);
        assert_eq!(
            normal_quantile_upper(p).unwrap().to_f64().to_bits(),
            (-x).to_f64().to_bits()
        );
    }
    for y in [-1e5, -1000.0, -100.0, -1.0, -0.1].map(T::from_f64) {
        close(ln_normal_cdf(ln_normal_quantile(y).unwrap()).unwrap(), y);
    }
    assert_eq!(normal_quantile(T::HALF).unwrap(), T::ZERO);
    let extreme = ln_normal_quantile(-T::MAX).unwrap();
    close(extreme / T::MAX.sqrt(), -T::TWO.sqrt());
}

/// Given both float types, when composed with the CDF, then inverses, symmetry and order hold.
#[test]
fn route_p() {
    identities::<f64>();
    identities::<f32>();
}
