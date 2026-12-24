//! Bessel functions: oracle replay (mpmath, scipy), Wronskians, parity, fill and errors.
use ricemath_special::bessel::*;
use ricemath_special::{Error, Float};

fn call<T: Float>(name: &str, n: i32, x: T) -> Result<T, Error> {
    let u = u32::try_from(n.max(0)).unwrap_or(0);
    let fill = |f: fn(T, &mut [T]) -> Result<(), Error>| {
        let mut out = vec![T::ZERO; u as usize + 1];
        f(x, &mut out)?;
        Ok(out[u as usize])
    };
    match name {
        "bessel_j0" => bessel_j0(x),
        "bessel_j1" => bessel_j1(x),
        "bessel_y0" => bessel_y0(x),
        "bessel_y1" => bessel_y1(x),
        "bessel_i0" => bessel_i0(x),
        "bessel_i1" => bessel_i1(x),
        "bessel_i0e" => bessel_i0e(x),
        "bessel_i1e" => bessel_i1e(x),
        "bessel_k0" => bessel_k0(x),
        "bessel_k1" => bessel_k1(x),
        "bessel_k0e" => bessel_k0e(x),
        "bessel_k1e" => bessel_k1e(x),
        "bessel_jn" => bessel_jn(n, x),
        "bessel_yn" => bessel_yn(n, x),
        "bessel_in" => bessel_in(n, x),
        "bessel_ine" => bessel_ine(n, x),
        "bessel_kn" => bessel_kn(n, x),
        "bessel_kne" => bessel_kne(n, x),
        "spherical_bessel_j" => spherical_bessel_j(u, x),
        "spherical_bessel_y" => spherical_bessel_y(u, x),
        "bessel_j_fill" => fill(bessel_j_fill),
        "bessel_y_fill" => fill(bessel_y_fill),
        "bessel_i_fill" => fill(bessel_i_fill),
        "bessel_ie_fill" => fill(bessel_ie_fill),
        "bessel_k_fill" => fill(bessel_k_fill),
        "bessel_ke_fill" => fill(bessel_ke_fill),
        _ => panic!("unknown function {name}"),
    }
}

fn replay<T: Float>(data: &str) {
    let (mut checked, mut bad) = (0, Vec::new());
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "{line}");
        let num = |i: usize| f[i].parse::<f64>().unwrap();
        let (n, x) = (f[1].parse::<i32>().unwrap(), T::from_f64(num(2)));
        let got = call(f[0], n, x);
        match (f[3], got) {
            ("InvalidInput:x", Err(Error::InvalidInput { name: "x", .. }))
            | ("NoValue", Err(Error::NoValue { .. })) => (),
            ("-", Ok(y)) => {
                let bound = num(7) * T::EPSILON.to_f64() * num(6);
                let ok_o = (y.to_f64() - num(4)).abs() <= bound;
                let ok_x = (y.to_f64() - num(5)).abs() <= bound.max(1e-9 * num(6));
                if !(ok_o && ok_x) {
                    bad.push(format!("{line} -> {y} (bound {bound:e})"));
                }
                checked += 1;
            }
            (_, got) => bad.push(format!("{line}: {got:?}")),
        }
    }
    assert!(checked > 200);
    assert!(
        bad.is_empty(),
        "{} bad of {checked}:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/bessel/bessel.tsv"));
    replay::<f32>(include_str!("data/bessel/bessel_f32.tsv"));
}

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * a.abs().max(b.abs())
}

#[test]
fn wronskians() {
    let pi = core::f64::consts::PI;
    for n in [0, 1, 2, 5, 12, 40] {
        for x in [0.05, 0.7, 3.0, 11.0, 24.0, 26.0, 60.0, 300.0] {
            let w = bessel_jn(n + 1, x).unwrap() * bessel_yn(n, x).unwrap()
                - bessel_jn(n, x).unwrap() * bessel_yn(n + 1, x).unwrap();
            // The terms cancel: the bound is relative to the largest product.
            let scale = (bessel_jn(n + 1, x).unwrap() * bessel_yn(n, x).unwrap()).abs()
                + (bessel_jn(n, x).unwrap() * bessel_yn(n + 1, x).unwrap()).abs();
            assert!(
                (w - 2.0 / (pi * x)).abs() <= 1e-13 * scale.max(2.0 / (pi * x)),
                "J,Y n={n} x={x}: {w}"
            );
            let w = bessel_in(n, x.min(300.0)).unwrap_or(0.0);
            let _ = w;
        }
        for x in [0.05, 0.7, 3.0, 11.0, 24.0, 26.0, 60.0, 300.0] {
            // Scaled: Ie(n) Ke(n+1) + Ie(n+1) Ke(n) = 1/x.
            let w = bessel_ine(n, x).unwrap() * bessel_kne(n + 1, x).unwrap()
                + bessel_ine(n + 1, x).unwrap() * bessel_kne(n, x).unwrap();
            assert!(close(w, 1.0 / x, 1e-13), "I,K n={n} x={x}: {w}");
        }
    }
    let w = bessel_in(3, 2.0_f64).unwrap() * bessel_kn(4, 2.0).unwrap()
        + bessel_in(4, 2.0_f64).unwrap() * bessel_kn(3, 2.0).unwrap();
    assert!(close(w, 0.5, 1e-14));
}

#[test]
fn parity_and_negative_order() {
    for x in [0.5, 3.0, 40.0_f64] {
        for n in [0, 1, 2, 3, 7] {
            let s = if n % 2 == 0 { 1.0 } else { -1.0 };
            assert_eq!(bessel_jn(n, -x).unwrap(), s * bessel_jn(n, x).unwrap());
            assert_eq!(bessel_jn(-n, x).unwrap(), s * bessel_jn(n, x).unwrap());
            assert_eq!(bessel_yn(-n, x).unwrap(), s * bessel_yn(n, x).unwrap());
            assert_eq!(bessel_in(n, -x).unwrap(), s * bessel_in(n, x).unwrap());
            assert_eq!(bessel_in(-n, x).unwrap(), bessel_in(n, x).unwrap());
            assert_eq!(bessel_kn(-n, x).unwrap(), bessel_kn(n, x).unwrap());
            let u = u32::try_from(n).unwrap();
            assert_eq!(
                spherical_bessel_j(u, -x).unwrap(),
                s * spherical_bessel_j(u, x).unwrap()
            );
        }
    }
}

#[test]
fn fill_agrees_with_single_calls() {
    for x in [0.3, 4.0, 30.0, 90.0_f64] {
        let mut out = [0.0_f64; 70];
        bessel_j_fill(x, &mut out).unwrap();
        for (n, v) in out.iter().enumerate() {
            let w = bessel_jn(i32::try_from(n).unwrap(), x).unwrap();
            assert!(
                (v - w).abs() <= 1e-13 * (w.abs() + 0.1 / x.sqrt()),
                "J n={n} x={x}"
            );
        }
        bessel_i_fill(x.min(60.0), &mut out).unwrap();
        for (n, v) in out.iter().enumerate() {
            let w = bessel_in(i32::try_from(n).unwrap(), x.min(60.0)).unwrap();
            assert!(close(*v, w, 1e-13), "I n={n} x={x}");
        }
    }
    let mut empty: [f64; 0] = [];
    assert!(bessel_j_fill(1.0, &mut empty).is_ok());
}

#[test]
fn invalid_inputs() {
    assert!(matches!(
        bessel_jn(100_001, 1.0_f64),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        bessel_jn(-100_001, 1.0_f64),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        bessel_jn(1, f64::NAN),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        bessel_in(1, f64::INFINITY),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        bessel_yn(1, -1.0_f64),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        bessel_kn(1, -1.0_f64),
        Err(Error::InvalidInput { name: "x", .. })
    ));
}

#[test]
fn invalid_x_for_y_and_k() {
    assert!(matches!(bessel_y0(0.0_f64), Err(Error::NoValue { .. })));
    assert!(matches!(bessel_k0(0.0_f64), Err(Error::NoValue { .. })));
    assert!(matches!(bessel_i0(800.0_f64), Err(Error::NoValue { .. })));
    assert!(matches!(
        bessel_kn(300, 0.01_f64),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn invalid_inputs_more() {
    assert!(matches!(
        spherical_bessel_j(100_001, 1.0_f64),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        spherical_bessel_y(1, -1.0_f64),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    let mut out = vec![0.0_f64; 100_002];
    assert!(matches!(
        bessel_j_fill(1.0, &mut out),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        bessel_k_fill(0.0, &mut out[..3]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn limits_and_zero() {
    assert_eq!(bessel_j0(0.0_f64).unwrap(), 1.0);
    assert_eq!(bessel_jn(3, 0.0_f64).unwrap(), 0.0);
    assert!(bessel_ine(0, 1e300_f64).unwrap() > 0.0);
    assert!(bessel_kne(0, 1e300_f64).unwrap() > 0.0);
    assert_eq!(bessel_k0(1e5_f64).unwrap(), 0.0);
}
