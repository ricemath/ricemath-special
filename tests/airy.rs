//! Airy functions: oracle replay (mpmath, scipy), the Wronskian, scaled forms, zeros and errors.
use ricemath_special::airy::*;
use ricemath_special::{Error, Float};

fn call<T: Float>(name: &str, x: T) -> Result<T, Error> {
    match name {
        "airy_ai" => airy_ai(x),
        "airy_aip" => airy_aip(x),
        "airy_bi" => airy_bi(x),
        "airy_bip" => airy_bip(x),
        "airy_aie" => airy_aie(x),
        "airy_aipe" => airy_aipe(x),
        "airy_bie" => airy_bie(x),
        "airy_bipe" => airy_bipe(x),
        "airy" => airy(x).map(|v| v.0),
        "airy_scaled" => airy_scaled(x).map(|v| v.0),
        _ if name.ends_with("_zeros") => {
            let mut out = vec![T::ZERO; format!("{:.0}", x.to_f64()).parse::<usize>().unwrap()];
            match name {
                "airy_ai_zeros" => airy_ai_zeros(&mut out)?,
                "airy_aip_zeros" => airy_aip_zeros(&mut out)?,
                "airy_bi_zeros" => airy_bi_zeros(&mut out)?,
                _ => airy_bip_zeros(&mut out)?,
            }
            Ok(out[out.len() - 1])
        }
        _ => panic!("unknown function {name}"),
    }
}

fn replay<T: Float>(data: &str) {
    let (mut checked, mut bad) = (0, Vec::new());
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 7, "{line}");
        let num = |i: usize| f[i].parse::<f64>().unwrap();
        let x = T::from_f64(num(1));
        match (f[2], call(f[0], x)) {
            ("InvalidInput:x", Err(Error::InvalidInput { name: "x", .. }))
            | ("NoValue", Err(Error::NoValue { .. })) => (),
            ("-", Ok(y)) => {
                let bound = num(6) * T::EPSILON.to_f64() * num(5);
                let ok_o = (y.to_f64() - num(3)).abs() <= bound;
                let ok_x =
                    num(4).is_nan() || (y.to_f64() - num(4)).abs() <= bound.max(1e-8 * num(5));
                if !(ok_o && ok_x) {
                    bad.push(format!("{line} -> {y} (bound {bound:e})"));
                }
                checked += 1;
            }
            (_, got) => bad.push(format!("{line}: {got:?}")),
        }
    }
    assert!(checked > 150);
    assert!(
        bad.is_empty(),
        "{} bad of {checked}:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/airy/airy.tsv"));
    replay::<f32>(include_str!("data/airy/airy_f32.tsv"));
}

#[test]
fn wronskian_over_the_range_and_at_the_changeover() {
    for x in [
        -1e5, -1000.0, -50.0, -9.001, -9.0, -8.999, -2.5, -0.3, 0.0, 0.3, 2.5, 8.999, 9.0, 9.001,
        20.0, 50.0,
    ] {
        let (ai, aip, bi, bip) = airy(x).unwrap();
        let w = ai * bip - aip * bi;
        let scale = (ai * bip).abs() + (aip * bi).abs();
        let err = (w - 1.0 / core::f64::consts::PI).abs();
        assert!(
            err <= 200.0 * f64::EPSILON * scale.max(1.0 / core::f64::consts::PI),
            "x = {x}: {w}"
        );
    }
}

#[test]
fn all_four_call_matches_the_single_calls() {
    for x in [-30.0_f64, -1.0, 0.0, 1.5, 12.0] {
        let (a, b, c, d) = airy(x).unwrap();
        assert_eq!(a, airy_ai(x).unwrap());
        assert_eq!(b, airy_aip(x).unwrap());
        assert_eq!(c, airy_bi(x).unwrap());
        assert_eq!(d, airy_bip(x).unwrap());
    }
    let (a, b, c, d) = airy_scaled(3.0_f64).unwrap();
    assert_eq!(a, airy_aie(3.0).unwrap());
    assert_eq!(b, airy_aipe(3.0).unwrap());
    assert_eq!(c, airy_bie(3.0).unwrap());
    assert_eq!(d, airy_bipe(3.0).unwrap());
}

#[test]
fn scaled_forms_do_not_underflow_or_overflow() {
    let big = 1e6_f64;
    let aie = airy_aie(big).unwrap();
    let bie = airy_bie(big).unwrap();
    let q = big.powf(0.25) * core::f64::consts::PI.sqrt();
    assert!((aie - 0.5 / q).abs() < 1e-9 * aie);
    assert!((bie - 1.0 / q).abs() < 1e-9 * bie);
    assert_eq!(airy_ai(big).unwrap(), 0.0);
    assert!(matches!(airy_bi(big), Err(Error::NoValue { .. })));
}

fn check_zeros(kind: &str, f: fn(&mut [f64]) -> Result<(), Error>) {
    let n = 60;
    let mut out = vec![0.0_f64; n];
    f(&mut out).unwrap();
    let mut expect = Vec::new();
    for line in include_str!("data/airy/zeros.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let c: Vec<_> = line.split('\t').collect();
        if c[0] == kind {
            expect.push(c[2].parse::<f64>().unwrap());
        }
    }
    assert_eq!(expect.len(), n);
    for (k, (got, want)) in out.iter().zip(&expect).enumerate() {
        assert!(
            (got - want).abs() <= 8.0 * f64::EPSILON * want.abs(),
            "{kind} {k}: {got} {want}"
        );
    }
}

#[test]
fn zeros_match_mpmath() {
    check_zeros("ai", airy_ai_zeros);
    check_zeros("aip", airy_aip_zeros);
    check_zeros("bi", airy_bi_zeros);
    check_zeros("bip", airy_bip_zeros);
}

#[test]
fn zeros_are_zeros_of_the_function() {
    let mut z = [0.0_f64; 20];
    airy_ai_zeros(&mut z).unwrap();
    for x in z {
        assert!(airy_ai(x).unwrap().abs() < 1e-14);
    }
    airy_bip_zeros(&mut z).unwrap();
    for x in z {
        assert!(airy_bip(x).unwrap().abs() < 1e-13);
    }
    let mut f = [0.0_f32; 5];
    airy_aip_zeros(&mut f).unwrap();
    assert!((f[0] + 1.018_793).abs() < 1e-6);
}

#[test]
fn invalid_inputs_give_errors() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            airy_ai(x),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            airy(x),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
    assert!(matches!(
        airy_bie(-0.5_f64),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        airy_scaled(-1.0_f64),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    let mut out = vec![0.0_f64; 100_001];
    assert!(matches!(
        airy_ai_zeros(&mut out),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let mut empty: [f64; 0] = [];
    assert_eq!(airy_bi_zeros(&mut empty), Ok(()));
}
