//! Faddeeva function, complex error functions and Voigt profile: oracle replay (mpmath), symmetry, the
//! unit area, the limits sigma = 0 and gamma = 0, derivative checks and errors.
use ricemath_special::faddeeva::*;
use ricemath_special::uncertain::Measured;
use ricemath_special::{Error, Float};

type Pair<T> = Result<(T, T), Error>;

fn call<T: Float>(name: &str, a: [T; 3]) -> Pair<T> {
    let one = |r: Result<T, Error>| r.map(|v| (v, T::ZERO));
    match name {
        "faddeeva_w" => faddeeva_w(a[0], a[1]),
        "erf_complex" => erf_complex(a[0], a[1]),
        "erfc_complex" => erfc_complex(a[0], a[1]),
        "erfi_complex" => erfi_complex(a[0], a[1]),
        "voigt_profile" => one(voigt_profile(a[0], a[1], a[2])),
        "voigt_profile_dx" => one(voigt_profile_dx(a[0], a[1], a[2])),
        "voigt_profile_dsigma" => one(voigt_profile_dsigma(a[0], a[1], a[2])),
        "voigt_profile_dgamma" => one(voigt_profile_dgamma(a[0], a[1], a[2])),
        "voigt_profile_u" => {
            let m = |v: T, k: f64| Measured::new(v, T::from_f64(k * v.to_f64().abs())).unwrap();
            let x = Measured::new(a[0], T::from_f64(0.01)).unwrap();
            let r = voigt_profile_u(x, m(a[1], 0.01), m(a[2], 0.01)).expect("measured call");
            Ok((r.std_dev, T::ZERO)) // the data column o1 is the std_dev
        }
        _ => panic!("unknown function {name}"),
    }
}

fn replay<T: Float>(data: &str) {
    let (mut checked, mut novalue, mut bad) = (0, 0, Vec::new());
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9, "{line}");
        let num = |i: usize| f[i].parse::<f64>().unwrap_or(0.0);
        let arg = |i: usize| T::from_f64(num(i));
        let got = call(f[0], [arg(1), arg(2), arg(3)]);
        match (f[4], got) {
            ("NoValue", Err(Error::NoValue { .. })) => novalue += 1,
            ("-", Ok((a, b))) => {
                let bound = num(8) * T::EPSILON.to_f64() * num(7);
                let two = f[6] != "-";
                let err = if two {
                    (a.to_f64() - num(5)).hypot(b.to_f64() - num(6))
                } else {
                    (a.to_f64() - num(5)).abs()
                };
                if err > bound {
                    bad.push(format!(
                        "{line} -> {a} {b} (error {err:e}, bound {bound:e})"
                    ));
                }
                checked += 1;
            }
            (_, got) => bad.push(format!("{line}: {got:?}")),
        }
    }
    assert!(checked > 500 && novalue > 0, "{checked} {novalue}");
    assert!(
        bad.is_empty(),
        "{} bad of {checked}:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn given_mpmath_table_when_f64_replayed_then_every_row_is_within_its_bound() {
    replay::<f64>(include_str!("data/faddeeva/faddeeva.tsv"));
}

#[test]
fn given_mpmath_table_when_f32_replayed_then_every_row_is_within_its_bound() {
    replay::<f32>(include_str!("data/faddeeva/faddeeva_f32.tsv"));
}

#[test]
fn given_points_when_reflected_then_w_of_minus_conj_is_conj_of_w() {
    for (x, y) in [
        (0.3_f64, 0.2),
        (2.5, 1e-9),
        (7.0, 0.5),
        (1.0, 3.0),
        (9.0, 2.0),
        (0.9, -0.4),
    ] {
        let (a, b) = faddeeva_w(x, y).unwrap();
        let (c, d) = faddeeva_w(-x, y).unwrap();
        assert!(
            (a - c).abs() <= 1e-14 * a.hypot(b) && (b + d).abs() <= 1e-14 * a.hypot(b),
            "{x} {y}"
        );
    }
}

#[test]
fn given_lower_half_plane_when_overflow_then_no_value() {
    assert!(faddeeva_w(0.0_f64, -26.0).is_ok());
    assert!(matches!(
        faddeeva_w(0.0_f64, -30.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        erf_complex(0.0_f64, 30.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn given_erf_family_when_related_then_the_identities_hold() {
    for (x, y) in [(0.4, 0.3), (1.2, -0.8), (-2.0, 0.5), (0.0, 2.0)] {
        let (a, b) = erf_complex(x, y).unwrap();
        let (na, nb) = erf_complex(-x, -y).unwrap();
        assert!((a + na).abs() < 1e-15 && (b + nb).abs() < 1e-15);
        let (c, d) = erfc_complex(x, y).unwrap();
        assert!((a + c - 1.0).abs() < 1e-14 && (b + d).abs() < 1e-14);
        // erfi(z) = -i erf(i z)
        let (e, f) = erfi_complex(x, y).unwrap();
        let (g, h) = erf_complex(-y, x).unwrap();
        assert!((e - h).abs() < 1e-14 && (f + g).abs() < 1e-14);
    }
    let (r, _) = erf_complex(0.5_f64, 0.0).unwrap();
    assert!((r - ricemath_special::erf(0.5_f64).unwrap()).abs() < 1e-15);
}

#[test]
fn given_widths_when_zero_then_the_profile_is_lorentz_or_gaussian() {
    let pi = core::f64::consts::PI;
    let l = voigt_profile(0.7_f64, 0.0, 0.4).unwrap();
    assert!((l - 0.4 / (pi * (0.49 + 0.16))).abs() < 1e-16);
    let g = voigt_profile(0.7_f64, 0.5, 0.0).unwrap();
    assert!((g - (-0.49_f64 / 0.5).exp() / (0.5 * (2.0 * pi).sqrt())).abs() < 1e-15);
    // sigma -> 0 is continuous
    let s = voigt_profile(0.7_f64, 1e-9, 0.4).unwrap();
    assert!((s - l).abs() < 1e-12 * l);
}

#[test]
fn given_the_profile_when_integrated_then_the_area_is_one() {
    // x = c tan(theta), midpoint rule in theta: the integrand is smooth and periodic after the map.
    for (s, g) in [(1.0_f64, 1.0), (0.1, 2.0), (3.0, 0.05), (0.0, 1.0)] {
        let c = s.max(g);
        let n = 20_000;
        let mut area = 0.0;
        for i in 0..n {
            let th = core::f64::consts::PI * ((f64::from(i) + 0.5) / f64::from(n) - 0.5);
            let x = c * th.tan();
            area += voigt_profile(x, s, g).unwrap() * c / (th.cos() * th.cos());
        }
        area *= core::f64::consts::PI / f64::from(n);
        assert!((area - 1.0).abs() < 1e-7, "{s} {g} {area}");
    }
}

#[test]
fn given_the_profile_when_differentiated_numerically_then_the_derivatives_agree() {
    let (x, s, g) = (0.8_f64, 0.6, 0.3);
    let h = 1e-6;
    let fd = |a: f64, b: f64, c: f64| {
        (voigt_profile(x + a * h, s + b * h, g + c * h).unwrap()
            - voigt_profile(x - a * h, s - b * h, g - c * h).unwrap())
            / (2.0 * h)
    };
    let d = [
        voigt_profile_dx(x, s, g).unwrap(),
        voigt_profile_dsigma(x, s, g).unwrap(),
        voigt_profile_dgamma(x, s, g).unwrap(),
    ];
    for (i, got) in d.iter().enumerate() {
        let want = fd(f64::from(i == 0), f64::from(i == 1), f64::from(i == 2));
        assert!((got - want).abs() < 1e-8, "{i}: {got} {want}");
    }
}

#[test]
fn given_measured_inputs_when_u_then_the_value_is_the_plain_value_and_the_sd_is_positive() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = voigt_profile_u(m(0.5, 0.01), m(1.0, 0.0), m(0.5, 0.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        voigt_profile(0.5_f64, 1.0, 0.5).unwrap().to_bits()
    );
    let want = voigt_profile_dx(0.5_f64, 1.0, 0.5).unwrap().abs() * 0.01;
    assert!((r.std_dev - want).abs() < 1e-12);
}

#[test]
fn given_an_invalid_argument_when_called_then_the_error_names_it() {
    let bad = |r: Result<f64, Error>, n: &str| {
        assert!(
            matches!(r, Err(Error::InvalidInput { name, .. }) if name == n),
            "{n}: {r:?}"
        );
    };
    bad(voigt_profile(f64::NAN, 1.0, 1.0), "x");
    bad(voigt_profile(0.0, -1.0, 1.0), "sigma");
    bad(voigt_profile(0.0, f64::INFINITY, 1.0), "sigma");
    bad(voigt_profile(0.0, 1.0, -1.0), "gamma");
    bad(voigt_profile_dx(0.0, 1.0, f64::NAN), "gamma");
    bad(voigt_profile_dsigma(f64::INFINITY, 1.0, 1.0), "x");
    bad(voigt_profile_dgamma(0.0, -0.5, 1.0), "sigma");
    assert!(matches!(
        voigt_profile(1.0_f64, 0.0, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        faddeeva_w(f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "re", .. })
    ));
    assert!(matches!(
        faddeeva_w(0.0, f64::INFINITY),
        Err(Error::InvalidInput { name: "im", .. })
    ));
    assert!(matches!(
        erf_complex(f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "re", .. })
    ));
    assert!(matches!(
        erfc_complex(0.0, f64::NAN),
        Err(Error::InvalidInput { name: "im", .. })
    ));
    assert!(matches!(
        erfi_complex(f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "re", .. })
    ));
}

#[test]
fn given_the_f64_table_when_measured_then_the_documented_bound_holds() {
    // The largest error in units of eps * scale per function; the documented bound is 40.
    let data = include_str!("data/faddeeva/faddeeva.tsv");
    let mut worst: Vec<(String, f64)> = Vec::new();
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let num = |i: usize| f[i].parse::<f64>().unwrap_or(0.0);
        if f[4] != "-" {
            continue;
        }
        let (a, b) = call(f[0], [num(1), num(2), num(3)]).unwrap();
        let err = if f[6] == "-" {
            (a - num(5)).abs()
        } else {
            (a - num(5)).hypot(b - num(6))
        };
        let units = err / (f64::EPSILON * num(7));
        match worst.iter_mut().find(|(n, _)| n == f[0]) {
            Some(w) => w.1 = w.1.max(units),
            None => worst.push((f[0].to_string(), units)),
        }
    }
    for (name, units) in &worst {
        eprintln!("{name}: {units:.2} eps");
        assert!(*units <= 40.0, "{name}: {units}");
    }
}
