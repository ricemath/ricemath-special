//! Independent oracle replay and route P identities, for both float types.
use ricemath_special::erfcx::{erfi, ln_erfc, ln_normal_cdf, normal_cdf};
use ricemath_special::{Error, Float};
fn replay<T: Float>(data: &str) {
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 7);
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let x = T::from_f64(n(1));
        let got = match f[0] {
            "erfi" => erfi(x),
            "ln_erfc" => ln_erfc(x),
            "normal_cdf" => normal_cdf(x),
            "ln_normal_cdf" => ln_normal_cdf(x),
            _ => panic!("unknown function"),
        };
        match (f[2], got) {
            ("InvalidInput:x", Err(Error::InvalidInput { name: "x", .. }))
            | ("NoValue", Err(Error::NoValue { .. })) => (),
            ("-", Ok(y)) => {
                // Absolute rounding dominates relative error below the normal range.
                let subnormal = T::MIN_POSITIVE.to_f64() * T::EPSILON.to_f64();
                let bound = n(6) * T::EPSILON.to_f64() * n(5) + subnormal;
                assert!((y.to_f64() - n(3)).abs() <= bound, "O: {line}: {y}");
                assert!((y.to_f64() - n(4)).abs() <= bound, "X: {line}: {y}");
            }
            (_, got) => panic!("{line}: {got:?}"),
        }
    }
}
#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/erfi_normal.tsv"));
    replay::<f32>(include_str!("data/erfi_normal_f32.tsv"));
}
fn properties<T: Float>() {
    let close =
        |a: T, b: T| assert!((a - b).abs() <= T::from_f64(8.0) * T::EPSILON * b.abs().max(T::ONE));
    for x in [0.0, 0.1, 0.5, 1.5, 6.0, 8.0].map(T::from_f64) {
        assert_eq!(erfi(-x).unwrap(), -erfi(x).unwrap());
        close(normal_cdf(x).unwrap() + normal_cdf(-x).unwrap(), T::ONE);
    }
    for x in [-40.0, -1.5, -0.3, 0.0, 0.49, 0.5, 1.5, 6.0, 26.0].map(T::from_f64) {
        let tail = ricemath_special::erf::erfc(x).unwrap();
        if tail.to_f64() >= 1e-300 {
            close(ln_erfc(x).unwrap(), tail.ln());
        }
    }
    // -i erf(ix): powers of i turn every term of the erf series positive.
    let x = T::from_f64(0.1);
    let (mut term, mut sum) = (x, x);
    for n in 1..12 {
        term = term * x * x / T::from_f64(f64::from(n));
        sum = sum + term / T::from_f64(f64::from(2 * n + 1));
    }
    close(erfi(x).unwrap(), T::FRAC_2_SQRT_PI * sum);
    close(ln_normal_cdf(T::ZERO).unwrap(), -T::TWO.ln());
}
#[test]
fn route_p() {
    assert!(erfi(26.7_f64).is_ok());
    assert!(erfi(9.5_f32).is_ok());
    properties::<f64>();
    properties::<f32>();
}
