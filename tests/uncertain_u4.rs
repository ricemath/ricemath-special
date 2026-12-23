//! Part 2 uncertain forms: incomplete beta, `beta_inc_inv`, `expint_en`.
//! It replays the rows of `tests/data/uncertain_reference.tsv` that have a `|` in the input
//! column and a three-part or a one-live-input derivative (mpmath at 60 digits), and checks
//! bits, exact inputs, warnings, correlation and a fixed-seed Monte Carlo run.

use ricemath_special::beta_inc_inv::{beta_inc_inv, beta_inc_inv_propagate, beta_inc_inv_u};
use ricemath_special::incomplete_beta::{
    beta_inc, beta_inc_c, beta_inc_c_propagate, beta_inc_c_u, beta_inc_propagate, beta_inc_u,
    binomial_cdf, binomial_cdf_propagate, binomial_cdf_u, f_cdf, f_cdf_propagate, f_cdf_u, f_sf,
    f_sf_propagate, student_t_cdf, student_t_cdf_propagate, student_t_cdf_u,
};
use ricemath_special::incomplete_gamma::{
    expint_e1, expint_e1_propagate, expint_e1_u, expint_en, expint_en_propagate, expint_en_u,
};
use ricemath_special::uncertain::{Measured, UncertainError, WarningKind};

/// Value bits and gradient of a function by name, with exact inputs.
fn run(name: &str, x: &[f64]) -> Option<(f64, f64, Vec<f64>)> {
    let z3 = [0.0; 3];
    let z2 = [0.0; 2];
    match (name, x) {
        ("beta_inc", &[a, b, c]) => {
            let p = beta_inc_propagate([a, b, c], z3, None).ok()?;
            Some((p.output.value, beta_inc(a, b, c).ok()?, p.gradient.to_vec()))
        }
        ("beta_inc_c", &[a, b, c]) => {
            let p = beta_inc_c_propagate([a, b, c], z3, None).ok()?;
            Some((
                p.output.value,
                beta_inc_c(a, b, c).ok()?,
                p.gradient.to_vec(),
            ))
        }
        ("f_cdf", &[a, b, c]) => {
            let p = f_cdf_propagate([a, b, c], z3, None).ok()?;
            Some((p.output.value, f_cdf(a, b, c).ok()?, p.gradient.to_vec()))
        }
        ("f_sf", &[a, b, c]) => {
            let p = f_sf_propagate([a, b, c], z3, None).ok()?;
            Some((p.output.value, f_sf(a, b, c).ok()?, p.gradient.to_vec()))
        }
        ("beta_inc_inv", &[a, b, c]) => {
            let p = beta_inc_inv_propagate([a, b, c], z3, None).ok()?;
            Some((
                p.output.value,
                beta_inc_inv(a, b, c).ok()?,
                p.gradient.to_vec(),
            ))
        }
        ("student_t_cdf", &[a, b]) => {
            let p = student_t_cdf_propagate([a, b], z2, None).ok()?;
            Some((
                p.output.value,
                student_t_cdf(a, b).ok()?,
                p.gradient.to_vec(),
            ))
        }
        ("binomial_cdf", &[k, n, p]) => {
            let r = binomial_cdf_propagate(k, n, [p], [0.0], None).ok()?;
            Some((
                r.output.value,
                binomial_cdf(k, n, p).ok()?,
                vec![0.0, 0.0, r.gradient[0]],
            ))
        }
        ("expint_en", &[n, x]) => {
            let order = (0..=20_u32).find(|&i| f64::from(i).to_bits() == n.to_bits())?;
            let r = expint_en_propagate(order, [x], [0.0], None).ok()?;
            Some((
                r.output.value,
                expint_en(order, x).ok()?,
                vec![0.0, r.gradient[0]],
            ))
        }
        _ => None,
    }
}

fn nums(s: &str) -> Vec<Option<f64>> {
    s.split('|').map(|t| t.parse().ok()).collect()
}

// Given the part 2 rows, when replayed, then values equal the plain bits and each derivative
// agrees with mpmath at 1e-9 relative.
#[test]
fn reference_replay_part2() {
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
        let Some((value, plain, grad)) = run(base, &x) else {
            continue;
        };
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
    assert!(n >= 100, "{n} rows");
}

// Given exact inputs, when the _u form runs, then std_dev is 0 and the bits equal the plain call.
#[test]
fn exact_inputs_give_zero_std_dev() {
    let m = Measured::exact;
    let r = beta_inc_u(m(2.0_f64), m(3.0), m(0.4)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    assert_eq!(
        r.value.to_bits(),
        beta_inc(2.0_f64, 3.0, 0.4).unwrap().to_bits()
    );
    let r = beta_inc_c_u(m(2.0_f64), m(3.0), m(0.4)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let r = student_t_cdf_u(m(5.0_f64), m(1.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let r = f_cdf_u(m(4.0_f64), m(6.0), m(2.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let r = binomial_cdf_u(3.0_f64, 10.0, m(0.3)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let r = beta_inc_inv_u(m(2.0_f64), m(3.0), m(0.4)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let r = expint_en_u(2, m(1.5_f64)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let r = expint_e1_u(m(1.5_f64)).unwrap();
    assert_eq!(r.value.to_bits(), expint_e1(1.5_f64).unwrap().to_bits());
}

// Given an f32 call, when it runs, then the value has the bits of the plain f32 result.
#[test]
fn f32_value_bits() {
    let r = beta_inc_u(
        Measured::new(2.0_f32, 0.01).unwrap(),
        Measured::new(3.0, 0.01).unwrap(),
        Measured::new(0.4, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        beta_inc(2.0_f32, 3.0, 0.4).unwrap().to_bits()
    );
}

// Given x within 2 standard deviations of 1 (or p of 0), when the _u form runs, then the full
// result has the near_limit warning that names the input.
#[test]
fn near_limit_names_input() {
    let r = beta_inc_u(
        Measured::exact(2.0_f64),
        Measured::exact(3.0),
        Measured::new(0.99, 0.01).unwrap(),
    )
    .unwrap();
    let w = r.warning.unwrap();
    assert_eq!(w.kind, WarningKind::NearLimit);
    assert_eq!(w.input, "x");
    let r = binomial_cdf_u(3.0_f64, 10.0, Measured::new(0.01, 0.01).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().input, "p");
    let r = expint_e1_u(Measured::new(0.01_f64, 0.01).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().input, "x");
}

// Given a bad std_dev or a bad correlation matrix, when run, then an error is returned.
#[test]
fn bad_std_dev_and_correlation() {
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    let bad = [[1.0, 2.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let e = beta_inc_propagate([2.0_f64, 3.0, 0.4], [0.1; 3], Some(bad));
    assert!(matches!(e, Err(UncertainError::BadCorrelation { .. })));
    assert!(e.is_err());
    assert!(binomial_cdf_propagate(3.0_f64, 10.0, [0.3], [0.1], Some([[2.0]])).is_err());
    assert!(expint_e1_propagate([1.0_f64], [0.1], Some([[0.5]])).is_err());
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
    let mut g = Rng(12345);
    let n = 20_000;
    let (mut s1, mut s2, mut s3, mut s4, mut s5) = (vec![], vec![], vec![], vec![], vec![]);
    for _ in 0..n {
        let (z1, z2, z3) = (g.normal(), g.normal(), g.normal());
        // linked a and b: correlation 0.8
        let (a, b) = (2.5 + 0.02 * z1, 3.5 + 0.02 * (0.8 * z1 + 0.6 * z2));
        s1.push(beta_inc(a, b, 0.3 + 0.005 * z3).unwrap());
        s2.push(student_t_cdf(5.0 + 0.1 * z1, 1.3 + 0.02 * z2).unwrap());
        s3.push(f_cdf(4.0 + 0.05 * z1, 6.0 + 0.05 * z2, 2.0 + 0.02 * z3).unwrap());
        s4.push(beta_inc_inv(2.5 + 0.02 * z1, 3.5 + 0.02 * z2, 0.3 + 0.005 * z3).unwrap());
        s5.push(expint_en(2, 1.5 + 0.05 * z1).unwrap());
    }
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let c = [[1.0, 0.8, 0.0], [0.8, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let r1 = beta_inc_propagate([2.5, 3.5, 0.3], [0.02, 0.02, 0.005], Some(c)).unwrap();
    let r2 = student_t_cdf_u(m(5.0, 0.1), m(1.3, 0.02)).unwrap();
    let r3 = f_cdf_u(m(4.0, 0.05), m(6.0, 0.05), m(2.0, 0.02)).unwrap();
    let r4 = beta_inc_inv_u(m(2.5, 0.02), m(3.5, 0.02), m(0.3, 0.005)).unwrap();
    let r5 = expint_en_u(2, m(1.5, 0.05)).unwrap();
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
