//! Struve functions: oracle replay (mpmath, scipy) and route P identities, for both float types.
use ricemath_special::struve::{struve_h0, struve_h1, struve_l0, struve_l1};
use ricemath_special::{Error, Float};

fn replay<T: Float>(data: &str) {
    let mut checked = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 7);
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let x = T::from_f64(n(1));
        let got = match f[0] {
            "struve_h0" => struve_h0(x),
            "struve_h1" => struve_h1(x),
            "struve_l0" => struve_l0(x),
            "struve_l1" => struve_l1(x),
            _ => panic!("unknown function"),
        };
        match (f[2], got) {
            ("InvalidInput:x", Err(Error::InvalidInput { name: "x", .. }))
            | ("NoValue", Err(Error::NoValue { .. })) => (),
            ("-", Ok(y)) => {
                let bound = n(6) * T::EPSILON.to_f64() * n(5);
                assert!((y.to_f64() - n(3)).abs() <= bound, "O: {line}: {y}");
                assert!((y.to_f64() - n(4)).abs() <= bound, "X: {line}: {y}");
                checked += 1;
            }
            (_, got) => panic!("{line}: {got:?}"),
        }
    }
    assert!(checked > 100);
}

#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/struve/struve.tsv"));
    replay::<f32>(include_str!("data/struve/struve_f32.tsv"));
}

#[test]
fn route_p() {
    for x in [0.3, 1.0, 7.0, 35.0, 37.0, 50.0_f64] {
        // parity
        assert_eq!(struve_h0(-x).unwrap(), -struve_h0(x).unwrap());
        assert_eq!(struve_h1(-x).unwrap(), struve_h1(x).unwrap());
        assert_eq!(struve_l0(-x).unwrap(), -struve_l0(x).unwrap());
        assert_eq!(struve_l1(-x).unwrap(), struve_l1(x).unwrap());
    }
    // Recurrence H0' = 2/pi - H1, by a central difference.
    for x in [0.5, 3.0, 10.0, 30.0_f64] {
        let h = 1e-5;
        let d = (struve_h0(x + h).unwrap() - struve_h0(x - h).unwrap()) / (2.0 * h);
        let want = 2.0 / core::f64::consts::PI - struve_h1(x).unwrap();
        assert!((d - want).abs() < 1e-8, "x = {x}");
    }
    // Continuity across the method switch at 36.
    let (a, b) = (
        struve_h0(36.0_f64).unwrap(),
        struve_h0(36.0_f64 + 1e-9).unwrap(),
    );
    assert!((a - b).abs() < 1e-8);
    assert!(struve_l0(800.0_f64).is_err());
    assert!(struve_l1(f64::NAN).is_err());
}
