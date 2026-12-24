//! Lambert W and Wright omega: oracle replay (mpmath, scipy), identities, branch-point forms and errors.
use ricemath_special::lambert_w::*;
use ricemath_special::uncertain::Measured;
use ricemath_special::{Error, Float};

fn call<T: Float>(name: &str, x: T) -> Result<T, Error> {
    match name {
        "lambert_w0" => lambert_w0(x),
        "lambert_wm1" => lambert_wm1(x),
        "wright_omega" => wright_omega(x),
        "lambert_w0_prime" => lambert_w0_prime(x),
        "lambert_wm1_prime" => lambert_wm1_prime(x),
        "wright_omega_prime" => wright_omega_prime(x),
        "lambert_w0_branch" => lambert_w0_branch(x),
        "lambert_wm1_branch" => lambert_wm1_branch(x),
        "lambert_w0_prime_branch" => lambert_w0_prime_branch(x),
        "lambert_wm1_prime_branch" => lambert_wm1_prime_branch(x),
        "lambert_w0_u" | "lambert_wm1_u" | "wright_omega_u" => {
            let m = Measured::new(x, T::from_f64(0.01)).unwrap();
            let r = match name {
                "lambert_w0_u" => lambert_w0_u(m),
                "lambert_wm1_u" => lambert_wm1_u(m),
                _ => wright_omega_u(m),
            };
            Ok(r.expect("measured call").std_dev) // the data column o is the std_dev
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
            | ("InvalidInput:p", Err(Error::InvalidInput { name: "p", .. }))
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
    assert!(checked > 100, "{checked}");
    assert!(
        bad.is_empty(),
        "{} bad of {checked}:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/lambert_w/lambert_w.tsv"));
    replay::<f32>(include_str!("data/lambert_w/lambert_w_f32.tsv"));
}

#[test]
fn defining_equation_within_the_condition() {
    for x in [
        -0.36, -0.3, -0.1, -1e-3, 1e-8, 0.1, 1.0, 5.0, 100.0, 1e6, 1e100,
    ] {
        let w = lambert_w0(x).unwrap();
        let back = w * w.exp();
        let cond = w.abs() + 2.0;
        assert!(
            (back - x).abs() <= 8.0 * f64::EPSILON * x.abs() * cond,
            "x = {x}"
        );
    }
    for x in [-0.36, -0.3, -0.1, -1e-3, -1e-30] {
        let w = lambert_wm1(x).unwrap();
        assert!(w <= -1.0);
        let cond = w.abs() + 2.0;
        assert!(
            (w * w.exp() - x).abs() <= 8.0 * f64::EPSILON * x.abs() * cond,
            "x = {x}"
        );
    }
}

#[test]
fn special_values() {
    assert_eq!(lambert_w0(0.0_f64).unwrap(), 0.0);
    assert!((lambert_w0(core::f64::consts::E).unwrap() - 1.0).abs() <= 2.0 * f64::EPSILON);
    assert_eq!(lambert_w0_branch(0.0_f64).unwrap(), -1.0);
    assert_eq!(lambert_wm1_branch(0.0_f64).unwrap(), -1.0);
    assert_eq!(lambert_w0_prime(0.0_f64).unwrap(), 1.0);
}

#[test]
fn omega_at_1000_is_finite_and_correct() {
    let w = wright_omega(1000.0_f64).unwrap();
    assert!(w.is_finite());
    assert!((w + w.ln() - 1000.0).abs() <= 1e-12);
    assert!((wright_omega(1.0_f64).unwrap() - 1.0).abs() <= 2.0 * f64::EPSILON);
    // omega(ln x) = W0(x)
    for x in [0.3_f64, 1.0, 7.0, 90.0] {
        let a = wright_omega(x.ln()).unwrap();
        let b = lambert_w0(x).unwrap();
        assert!((a - b).abs() <= 16.0 * f64::EPSILON * b);
    }
}

#[test]
fn branch_point_forms_agree_and_keep_digits() {
    for p in [1e-3_f64, 0.01, 0.05, 0.2, 0.5, 2.0] {
        let x = p - 0.367_879_441_171_442_33;
        let (a, b) = (lambert_w0_branch(p).unwrap(), lambert_w0(x).unwrap());
        assert!((a - b).abs() <= 1e-12 * b.abs(), "p = {p}");
    }
    // closer than the float x can say: W + 1 = sqrt(2 e p) to leading order
    let p = 1e-20_f64;
    let u = lambert_w0_branch(p).unwrap() + 1.0;
    let q = (2.0 * core::f64::consts::E * p).sqrt();
    assert!((u - q).abs() < 1e-6 * q);
    assert!(lambert_wm1_branch(p).unwrap() + 1.0 < 0.0);
}

#[test]
fn derivatives_match_difference_quotients() {
    let h = 1e-6;
    for x in [-0.3_f64, 0.5, 2.0, 30.0] {
        let d = lambert_w0_prime(x).unwrap();
        let q = (lambert_w0(x + h).unwrap() - lambert_w0(x - h).unwrap()) / (2.0 * h);
        assert!((d - q).abs() <= 1e-6 * d.abs(), "x = {x}");
    }
    for x in [-0.3_f64, -0.1] {
        let d = lambert_wm1_prime(x).unwrap();
        let q = (lambert_wm1(x + h).unwrap() - lambert_wm1(x - h).unwrap()) / (2.0 * h);
        assert!((d - q).abs() <= 1e-6 * d.abs(), "x = {x}");
    }
    for x in [-3.0_f64, 0.0, 4.0] {
        let d = wright_omega_prime(x).unwrap();
        let q = (wright_omega(x + h).unwrap() - wright_omega(x - h).unwrap()) / (2.0 * h);
        assert!((d - q).abs() <= 1e-8, "x = {x}");
    }
}

#[test]
fn invalid_input_for_each_limited_argument() {
    assert!(matches!(
        lambert_w0(-0.4_f64),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        lambert_w0(f64::NAN),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        lambert_wm1(0.5_f64),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        lambert_wm1(-0.5_f64),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(lambert_wm1(0.0_f64), Err(Error::NoValue { .. })));
    assert!(matches!(
        wright_omega(f64::INFINITY),
        Err(Error::InvalidInput { name: "x", .. })
    ));
}

#[test]
fn invalid_input_for_each_branch_argument() {
    assert!(matches!(
        lambert_w0_branch(-1e-3_f64),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        lambert_wm1_branch(0.4_f64),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        lambert_w0_prime_branch(0.0_f64),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        lambert_w0_prime(-0.367_879_441_171_442_33_f64),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn measured_forms() {
    let r = lambert_w0_u(Measured::new(1.0_f64, 0.01).unwrap()).unwrap();
    assert_eq!(r.value.to_bits(), lambert_w0(1.0_f64).unwrap().to_bits());
    let d = lambert_w0_prime(1.0_f64).unwrap();
    assert!((r.std_dev - 0.01 * d).abs() <= 1e-15);
    let r = lambert_wm1_u(Measured::new(-0.2_f64, 0.001).unwrap()).unwrap();
    assert!((r.std_dev - 0.001 * lambert_wm1_prime(-0.2_f64).unwrap().abs()).abs() <= 1e-15);
    let r = wright_omega_u(Measured::new(2.0_f64, 0.01).unwrap()).unwrap();
    assert!((r.std_dev - 0.01 * wright_omega_prime(2.0_f64).unwrap()).abs() <= 1e-15);
}

#[test]
fn measured_error_is_below_the_documented_bound() {
    // The documented bound is 8 eps relative (the table bound is 64 eps); print the worst per function.
    let mut worst = std::collections::BTreeMap::<String, f64>::new();
    let data = include_str!("data/lambert_w/lambert_w.tsv");
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        if f[2] != "-" {
            continue;
        }
        let (x, o): (f64, f64) = (f[1].parse().unwrap(), f[3].parse().unwrap());
        let y = call(f[0], x).unwrap();
        let ratio = (y - o).abs() / (o.abs() * f64::EPSILON);
        let e = worst.entry(f[0].to_string()).or_insert(0.0);
        *e = e.max(ratio);
    }
    for (name, ratio) in &worst {
        println!("{name}: {ratio:.2} eps");
        assert!(*ratio <= 8.0, "{name}: {ratio}");
    }
}
