//! Part 3 uncertain forms: incomplete gamma, gamma inverses, polygamma family, Struve.
//! It replays the rows of `tests/data/uncertain_reference.tsv` (mpmath at 60 digits) and checks
//! bits, exact inputs, warnings, poles, correlation and a fixed-seed Monte Carlo run.

use ricemath_special::gamma_inv::{
    gamma_p_inv, gamma_p_inv_propagate, gamma_p_inv_u, gamma_q_inv, gamma_q_inv_propagate,
    gamma_q_inv_u,
};
use ricemath_special::incomplete_gamma::{
    gamma_p, gamma_p_propagate, gamma_p_u, gamma_q, gamma_q_propagate, gamma_q_u,
};
use ricemath_special::polygamma::{
    digamma, digamma_propagate, digamma_u, dilog, dilog_propagate, dilog_u, dirichlet_eta,
    dirichlet_eta_propagate, dirichlet_eta_u, hurwitz_zeta, hurwitz_zeta_propagate, hurwitz_zeta_u,
    polygamma, polygamma_propagate, polygamma_u, trigamma, trigamma_propagate, trigamma_u, zeta,
    zeta_propagate, zeta_u, zetac, zetac_propagate, zetac_u,
};
use ricemath_special::struve::{
    struve_h0, struve_h0_propagate, struve_h0_u, struve_h1, struve_h1_propagate, struve_h1_u,
    struve_l0, struve_l0_propagate, struve_l0_u, struve_l1, struve_l1_propagate, struve_l1_u,
};
use ricemath_special::uncertain::{Measured, UncertainError, WarningKind};

type Out = Option<(f64, f64, Vec<f64>)>;

/// Value of the propagate form, the plain result and the gradient, with exact inputs.
fn run(name: &str, x: &[f64]) -> Out {
    macro_rules! one {
        ($prop:ident, $plain:ident) => {{
            let &[a] = x else { return None };
            let p = $prop([a], [0.0], None).ok()?;
            Some((p.output.value, $plain(a).ok()?, p.gradient.to_vec()))
        }};
    }
    macro_rules! two {
        ($prop:ident, $plain:ident) => {{
            let &[a, b] = x else { return None };
            let p = $prop([a, b], [0.0; 2], None).ok()?;
            Some((p.output.value, $plain(a, b).ok()?, p.gradient.to_vec()))
        }};
    }
    match name {
        "gamma_p" => two!(gamma_p_propagate, gamma_p),
        "gamma_q" => two!(gamma_q_propagate, gamma_q),
        "gamma_p_inv" => two!(gamma_p_inv_propagate, gamma_p_inv),
        "gamma_q_inv" => two!(gamma_q_inv_propagate, gamma_q_inv),
        "hurwitz_zeta" => two!(hurwitz_zeta_propagate, hurwitz_zeta),
        "digamma" => one!(digamma_propagate, digamma),
        "trigamma" => one!(trigamma_propagate, trigamma),
        "zeta" => one!(zeta_propagate, zeta),
        "zetac" => one!(zetac_propagate, zetac),
        "dilog" => one!(dilog_propagate, dilog),
        "dirichlet_eta" => one!(dirichlet_eta_propagate, dirichlet_eta),
        "struve_h0" => one!(struve_h0_propagate, struve_h0),
        "struve_h1" => one!(struve_h1_propagate, struve_h1),
        "struve_l0" => one!(struve_l0_propagate, struve_l0),
        "struve_l1" => one!(struve_l1_propagate, struve_l1),
        "polygamma" => {
            let &[n, v] = x else { return None };
            let order = (0..=64_u32).find(|&i| f64::from(i).to_bits() == n.to_bits())?;
            let p = polygamma_propagate(order, [v], [0.0], None).ok()?;
            Some((
                p.output.value,
                polygamma(order, v).ok()?,
                vec![0.0, p.gradient[0]],
            ))
        }
        _ => None,
    }
}

fn nums(s: &str) -> Vec<Option<f64>> {
    s.split('|').map(|t| t.parse().ok()).collect()
}

// Given the part 3 rows, when replayed, then values equal the plain bits and each derivative
// agrees with mpmath at 1e-9 relative.
#[test]
fn reference_replay_part3() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/uncertain_reference.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let mut n = 0;
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = l.split('\t').collect();
        let (Some(&name), Some(&xs), Some(&vs), Some(&ds)) =
            (c.first(), c.get(1), c.get(2), c.get(3))
        else {
            continue;
        };
        let base = name.trim_end_matches("_propagate").trim_end_matches("_u");
        let x: Vec<f64> = nums(xs).into_iter().flatten().collect();
        let known = [
            "gamma_p",
            "gamma_q",
            "gamma_p_inv",
            "gamma_q_inv",
            "hurwitz_zeta",
            "digamma",
            "trigamma",
            "zeta",
            "zetac",
            "dilog",
            "dirichlet_eta",
            "struve_h0",
            "struve_h1",
            "struve_l0",
            "struve_l1",
            "polygamma",
        ];
        if !known.contains(&base) || name != format!("{base}_propagate") {
            continue;
        }
        let (value, plain, grad) = run(base, &x).unwrap_or_else(|| panic!("no result: {l}"));
        let want: f64 = vs.parse().unwrap();
        assert!((value - want).abs() <= 1e-9 * want.abs() + 1e-300, "{l}");
        assert_eq!(value.to_bits(), plain.to_bits(), "{l}");
        for (g, d) in grad.iter().zip(nums(ds)) {
            if let Some(d) = d {
                assert!((g - d).abs() <= 1e-9 * d.abs() + 1e-12, "{l}: {g} vs {d}");
            }
        }
        n += 1;
    }
    assert!(n >= 80, "{n} rows");
}

// Given exact inputs, when a _u form runs, then std_dev is 0 and the bits equal the plain call.
#[test]
fn exact_inputs_give_zero_std_dev() {
    let m = Measured::exact;
    let r = gamma_p_u(m(2.0_f64), m(1.5)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    assert_eq!(r.value.to_bits(), gamma_p(2.0_f64, 1.5).unwrap().to_bits());
    assert_eq!(gamma_q_u(m(2.0_f64), m(1.5)).unwrap().std_dev, 0.0);
    let r = gamma_p_inv_u(m(2.0_f64), m(0.4)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    assert_eq!(
        r.value.to_bits(),
        gamma_p_inv(2.0_f64, 0.4).unwrap().to_bits()
    );
    assert_eq!(gamma_q_inv_u(m(2.0_f64), m(0.4)).unwrap().std_dev, 0.0);
    assert_eq!(digamma_u(m(1.5_f64)).unwrap().std_dev, 0.0);
    assert_eq!(trigamma_u(m(1.5_f64)).unwrap().std_dev, 0.0);
    assert_eq!(polygamma_u(3, m(1.5_f64)).unwrap().std_dev, 0.0);
    assert_eq!(hurwitz_zeta_u(m(2.0_f64), m(1.5)).unwrap().std_dev, 0.0);
    assert_eq!(zeta_u(m(2.0_f64)).unwrap().std_dev, 0.0);
    assert_eq!(zetac_u(m(2.0_f64)).unwrap().std_dev, 0.0);
    assert_eq!(dilog_u(m(0.5_f64)).unwrap().std_dev, 0.0);
    assert_eq!(dirichlet_eta_u(m(2.0_f64)).unwrap().std_dev, 0.0);
    assert_eq!(struve_h0_u(m(1.5_f64)).unwrap().std_dev, 0.0);
    assert_eq!(struve_h1_u(m(1.5_f64)).unwrap().std_dev, 0.0);
    assert_eq!(struve_l0_u(m(1.5_f64)).unwrap().std_dev, 0.0);
    assert_eq!(struve_l1_u(m(1.5_f64)).unwrap().std_dev, 0.0);
    // The infinite slope of dilog at 1 is not used when the input is exact.
    let r = dilog_u(m(1.0_f64)).unwrap();
    assert_eq!(r.value.to_bits(), dilog(1.0_f64).unwrap().to_bits());
}

// Given an f32 call, when it runs, then the value has the bits of the plain f32 result.
#[test]
fn f32_value_bits() {
    let m = |v: f32| Measured::new(v, 0.01).unwrap();
    let r = gamma_p_u(m(2.0), m(1.5)).unwrap();
    assert_eq!(r.value.to_bits(), gamma_p(2.0_f32, 1.5).unwrap().to_bits());
    assert!(r.std_dev > 0.0);
    let r = struve_h0_u(m(1.5)).unwrap();
    assert_eq!(r.value.to_bits(), struve_h0(1.5_f32).unwrap().to_bits());
    let r = digamma_u(m(1.5)).unwrap();
    assert_eq!(r.value.to_bits(), digamma(1.5_f32).unwrap().to_bits());
    let r = zeta_u(m(2.5)).unwrap();
    assert_eq!(r.value.to_bits(), zeta(2.5_f32).unwrap().to_bits());
}

// Given an input within 2 standard deviations of its limit, when a _u form runs, then the
// result has the near_limit warning that names the input.
#[test]
fn near_limit_names_input() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let w = gamma_p_u(m(2.0, 0.01), m(0.01, 0.01))
        .unwrap()
        .warning
        .unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "x"));
    assert_eq!(
        gamma_q_u(m(0.01, 0.01), m(1.0, 0.0))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "a"
    );
    assert_eq!(
        gamma_p_inv_u(m(2.0, 0.0), m(0.99, 0.01))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "p"
    );
    assert_eq!(
        gamma_q_inv_u(m(2.0, 0.0), m(0.01, 0.01))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "q"
    );
    assert_eq!(dilog_u(m(0.99, 0.01)).unwrap().warning.unwrap().input, "x");
    assert_eq!(
        hurwitz_zeta_u(m(1.02, 0.01), m(1.5, 0.0))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "s"
    );
    assert_eq!(
        hurwitz_zeta_u(m(2.0, 0.0), m(0.01, 0.01))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "q"
    );
    assert_eq!(
        polygamma_u(2, m(0.01, 0.01))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "x"
    );
    assert!(struve_h0_u(m(0.01, 0.01)).unwrap().warning.is_none());
}

// Given a nominal point at or within 2 standard deviations of a pole or an infinite slope, when a
// _u form runs, then the output is unavailable (an error: these functions have one output).
#[test]
fn poles_and_infinite_slopes_are_unavailable() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    assert!(matches!(
        digamma_u(m(-1.01, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        trigamma_u(m(0.01, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        zeta_u(m(1.01, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        zetac_u(m(0.99, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        dilog_u(m(1.0, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        gamma_p_u(m(0.5, 0.01), m(0.0, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
    // Far from the pole the result is normal.
    assert!(zeta_u(m(1.5, 0.01)).unwrap().std_dev > 0.0);
    // The plain error is kept at the pole itself.
    assert!(matches!(
        digamma_u(m(0.0, 0.01)),
        Err(UncertainError::Plain(_))
    ));
    // Exact inputs never use the slope.
    assert_eq!(gamma_p_u(m(0.5, 0.0), m(0.0, 0.0)).unwrap().std_dev, 0.0);
}

// Given a bad std_dev or a bad correlation matrix, when run, then an error is returned.
#[test]
fn bad_std_dev_and_correlation() {
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    let bad = [[1.0, 2.0], [2.0, 1.0]];
    let e = gamma_p_propagate([2.0_f64, 1.5], [0.1; 2], Some(bad));
    assert!(matches!(e, Err(UncertainError::BadCorrelation { .. })));
    assert!(
        hurwitz_zeta_propagate([2.0_f64, 1.5], [0.1; 2], Some([[1.0, 0.5], [0.4, 1.0]])).is_err()
    );
    assert!(digamma_propagate([1.5_f64], [0.1], Some([[0.5]])).is_err());
    assert!(polygamma_propagate(3, [1.5_f64], [0.1], Some([[2.0]])).is_err());
    assert!(struve_l0_propagate([1.5_f64], [-0.1], None).is_err());
}

// Given an exact input, when `_propagate` runs, then the gradient still holds its derivative.
#[test]
fn gradient_of_exact_inputs_is_full() {
    let p = gamma_p_propagate([2.0_f64, 1.5], [0.0, 0.0], None).unwrap();
    assert!(p.gradient[0] != 0.0 && p.gradient[1] > 0.0);
    let p = gamma_p_propagate([2.0_f64, 1.5], [0.0, 0.1], None).unwrap();
    assert!((p.output.std_dev - 0.1 * p.gradient[1]).abs() < 1e-15);
}

struct Rng(u64);

impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (u, v) = (self.unit(), self.unit());
        (-2.0 * u.ln()).sqrt() * (2.0 * core::f64::consts::PI * v).cos()
    }
}

fn sd(v: &[f64]) -> f64 {
    let len = f64::from(u32::try_from(v.len()).unwrap_or(1));
    let m = v.iter().sum::<f64>() / len;
    (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (len - 1.0)).sqrt()
}

// Given a fixed seed, when five functions run 20000 times with sampled inputs, then the
// std_dev of the _u form is within 5 percent of the sampled one (one case has linked inputs).
#[test]
fn monte_carlo_agrees() {
    let mut g = Rng(777);
    let n = 20_000;
    let (mut s1, mut s2, mut s3, mut s4, mut s5) = (vec![], vec![], vec![], vec![], vec![]);
    for _ in 0..n {
        let (z1, z2) = (g.normal(), g.normal());
        // linked a and x: correlation 0.8
        let (a, x) = (2.5 + 0.03 * z1, 1.5 + 0.03 * (0.8 * z1 + 0.6 * z2));
        s1.push(gamma_p(a, x).unwrap());
        s2.push(gamma_q_inv(2.5 + 0.03 * z1, 0.3 + 0.01 * z2).unwrap());
        s3.push(hurwitz_zeta(2.5 + 0.03 * z1, 1.5 + 0.03 * z2).unwrap());
        s4.push(dirichlet_eta(0.5 + 0.03 * z1).unwrap());
        s5.push(struve_h1(2.5 + 0.1 * z1).unwrap());
    }
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let c = [[1.0, 0.8], [0.8, 1.0]];
    let r1 = gamma_p_propagate([2.5, 1.5], [0.03, 0.03], Some(c)).unwrap();
    let r2 = gamma_q_inv_u(m(2.5, 0.03), m(0.3, 0.01)).unwrap();
    let r3 = hurwitz_zeta_u(m(2.5, 0.03), m(1.5, 0.03)).unwrap();
    let r4 = dirichlet_eta_u(m(0.5, 0.03)).unwrap();
    let r5 = struve_h1_u(m(2.5, 0.1)).unwrap();
    for (got, sample) in [
        (r1.output.std_dev, sd(&s1)),
        (r2.std_dev, sd(&s2)),
        (r3.std_dev, sd(&s3)),
        (r4.std_dev, sd(&s4)),
        (r5.std_dev, sd(&s5)),
    ] {
        assert!((got / sample - 1.0).abs() < 0.05, "{got} vs {sample}");
    }
}
