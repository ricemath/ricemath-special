//! Complex zeta, Hurwitz zeta, Hardy Z, zeta zeros, Stieltjes constants and Dirichlet L-functions:
//! oracle replay (mpmath at 50 digits, `tools/oracle/gen_zeta_complex.py`), identities and errors.
use ricemath_special::Error;
use ricemath_special::uncertain::Measured;
use ricemath_special::zeta_complex::*;

const DATA: &str = include_str!("data/zeta_complex/zeta_complex.tsv");
const CHARS: &str = include_str!("data/zeta_complex/dirichlet_characters.tsv");

struct Row {
    f: String,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    i: [i32; 4],
    re: f64,
    im: f64,
}

fn rows(name: &str) -> Vec<Row> {
    DATA.lines()
        .chain(CHARS.lines())
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| {
            let x: Vec<_> = l.split('\t').collect();
            let n = |i: usize| x[i].parse::<f64>().unwrap();
            let iv = |k: usize| x[k].parse::<i32>().unwrap_or(0);
            Row {
                f: x[0].to_string(),
                i: [iv(1), iv(2), iv(3), iv(4)],
                a: n(1),
                b: n(2),
                c: n(3),
                d: n(4),
                re: n(5),
                im: n(6),
            }
        })
        .filter(|r| r.f == name)
        .collect()
}

/// Largest error relative to `max(1, |expected|)`.
impl Row {
    fn u(&self, k: usize) -> u32 {
        u32::try_from(self.i[k]).unwrap()
    }
}

fn rel(got: (f64, f64), r: &Row) -> f64 {
    let scale = f64::max(1.0, f64::hypot(r.re, r.im));
    f64::hypot(got.0 - r.re, got.1 - r.im) / scale
}

fn report(name: &str, worst: f64, tol: f64) {
    println!("{name}: worst error {worst:e} (limit {tol:e})");
    assert!(worst <= tol, "{name}: {worst:e} > {tol:e}");
}

#[test]
fn zeta_complex_grid() {
    let mut worst = 0.0_f64;
    let rs = rows("zeta_complex");
    assert!(rs.len() > 100);
    for r in &rs {
        let got = zeta_complex(r.a, r.b).unwrap();
        worst = worst.max(rel(got, r));
    }
    report("zeta_complex", worst, 1e-9);
}

#[test]
fn zeta_complex_small_imaginary_part_is_tighter() {
    let mut worst = 0.0_f64;
    for r in rows("zeta_complex").iter().filter(|r| r.b.abs() <= 100.0) {
        worst = worst.max(rel(zeta_complex(r.a, r.b).unwrap(), r));
    }
    report("zeta_complex |im| <= 100", worst, 1e-12);
}

#[test]
fn hurwitz_grid() {
    let mut worst = 0.0_f64;
    for r in &rows("hurwitz_zeta_complex") {
        worst = worst.max(rel(hurwitz_zeta_complex(r.a, r.b, r.c).unwrap(), r));
    }
    report("hurwitz_zeta_complex", worst, 1e-10);
}

#[test]
fn theta_values() {
    let mut worst = 0.0_f64;
    for r in &rows("riemann_siegel_theta") {
        let v = riemann_siegel_theta(r.a).unwrap();
        worst = worst.max((v - r.re).abs() / f64::max(1.0, r.re.abs()));
    }
    report("riemann_siegel_theta", worst, 1e-10);
}

#[test]
fn hardy_values() {
    let mut worst = 0.0_f64;
    for r in rows("hardy_z") {
        let v = hardy_z(r.a).unwrap();
        let e = (v - r.re).abs();
        println!("hardy_z({}) error {e:e}", r.a);
        let lim = if r.a < 1e4 { 1e-9 } else { 5e-8 };
        assert!(e <= lim, "t = {}: {e:e}", r.a);
        worst = worst.max(e);
    }
    report("hardy_z", worst, 5e-8);
}

#[test]
fn gram_points() {
    for r in rows("gram_point") {
        let g = gram_point::<f64>(r.i[0]).unwrap();
        assert!((g - r.re).abs() < 1e-8, "n = {}: {g} vs {}", r.a, r.re);
    }
    assert!(gram_point::<f64>(-2).is_err());
    assert!(gram_point::<f64>(10_002).is_err());
}

#[test]
fn first_zero_and_200_zeros() {
    let z1 = zeta_zero::<f64>(1).unwrap();
    assert!((z1 - 14.134_725_141_734_694).abs() < 1e-10);
    let rs = rows("zeta_zero");
    assert_eq!(rs.len(), 200);
    let mut worst = 0.0_f64;
    for r in &rs {
        let z = zeta_zero::<f64>(r.u(0)).unwrap();
        worst = worst.max((z - r.re).abs());
        assert!((z - r.re).abs() < 1e-7, "n = {}: {z} vs {}", r.a, r.re);
    }
    println!("zeta_zero worst error {worst:e}");
}

#[test]
fn zeros_are_increasing_through_the_failures_of_grams_law() {
    let mut prev = 0.0;
    for n in 118..=140 {
        let z = zeta_zero::<f64>(n).unwrap();
        assert!(z > prev, "n = {n}");
        assert!(hardy_z(z).unwrap().abs() < 1e-8);
        prev = z;
    }
}

#[test]
fn stieltjes_values() {
    let g0 = stieltjes_gamma::<f64>(0).unwrap();
    assert!((g0 - 0.577_215_664_901_533).abs() < 1e-15);
    let g1 = stieltjes_gamma::<f64>(1).unwrap();
    assert!((g1 + 0.072_815_845_483_676_7).abs() < 1e-15);
    for r in rows("stieltjes_gamma") {
        let v = stieltjes_gamma::<f64>(r.u(0)).unwrap();
        assert!(
            (v - r.re).abs() <= 1e-15 * f64::max(1.0, r.re.abs()),
            "k = {}",
            r.a
        );
    }
    assert!(stieltjes_gamma::<f64>(21).is_err());
}

#[test]
fn dirichlet_values_and_properties() {
    for r in rows("dirichlet_value") {
        let chi = DirichletCharacter::new(r.u(0), r.u(1)).unwrap();
        let v = chi.value::<f64>(r.u(2));
        assert!(
            f64::hypot(v.0 - r.re, v.1 - r.im) < 1e-14,
            "q={} n={} m={}",
            r.a,
            r.b,
            r.c
        );
    }
    for r in rows("dirichlet_props") {
        let chi = DirichletCharacter::new(r.u(0), r.u(1)).unwrap();
        let (order, cond) = (r.u(2), r.u(3));
        assert_eq!(chi.order(), order, "order q={} n={}", r.a, r.b);
        assert_eq!(chi.conductor(), cond, "conductor q={} n={}", r.a, r.b);
        assert_eq!(chi.is_even(), r.re > 0.5, "even q={} n={}", r.a, r.b);
        assert_eq!(
            chi.is_principal(),
            r.im > 0.5,
            "principal q={} n={}",
            r.a,
            r.b
        );
    }
}

#[test]
fn dirichlet_l_grid() {
    let mut worst = 0.0_f64;
    for r in rows("dirichlet_l") {
        let chi = DirichletCharacter::new(r.u(0), r.u(1)).unwrap();
        let got = dirichlet_l(r.c, r.d, &chi).unwrap();
        let e = rel(
            got,
            &Row {
                f: String::new(),
                i: [0; 4],
                a: 0.0,
                b: 0.0,
                c: 0.0,
                d: 0.0,
                re: r.re,
                im: r.im,
            },
        );
        assert!(e < 1e-9, "q={} n={} s={}+{}i: {e:e}", r.a, r.b, r.c, r.d);
        worst = worst.max(e);
    }
    report("dirichlet_l", worst, 1e-9);
}

#[test]
fn catalan_and_pi_over_four() {
    let chi4 = DirichletCharacter::new(4, 3).unwrap();
    let (l2, i2) = dirichlet_l(2.0_f64, 0.0, &chi4).unwrap();
    assert!((l2 - 0.915_965_594_177_219).abs() < 1e-14 && i2.abs() < 1e-14);
    let (l1, i1) = dirichlet_l(1.0_f64, 0.0, &chi4).unwrap();
    assert!((l1 - core::f64::consts::FRAC_PI_4).abs() < 1e-14 && i1.abs() < 1e-14);
}

#[test]
fn conrey_chi4_and_principal() {
    let chi = DirichletCharacter::new(4, 3).unwrap();
    assert_eq!(chi.value::<f64>(3), (-1.0, 0.0));
    assert_eq!(chi.value::<f64>(2), (0.0, 0.0));
    assert!(!chi.is_even() && chi.order() == 2 && chi.conductor() == 4 && !chi.is_principal());
    let p = DirichletCharacter::new(12, 1).unwrap();
    assert!(p.is_principal() && p.is_even() && p.order() == 1 && p.conductor() == 1);
}

#[test]
fn principal_l_is_zeta_times_euler_factors() {
    let p = DirichletCharacter::new(6, 1).unwrap();
    let s = (2.0_f64, 3.0);
    let (zr, zi) = zeta_complex(s.0, s.1).unwrap();
    // (1 - 2^-s)(1 - 3^-s) zeta(s)
    let f = |b: f64| {
        let m = b.powf(-s.0);
        (1.0 - m * (s.1 * b.ln()).cos(), m * (s.1 * b.ln()).sin())
    };
    let (a, b) = (f(2.0), f(3.0));
    let ab = (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    let want = (ab.0 * zr - ab.1 * zi, ab.0 * zi + ab.1 * zr);
    let got = dirichlet_l(s.0, s.1, &p).unwrap();
    assert!(f64::hypot(got.0 - want.0, got.1 - want.1) < 1e-12);
}

#[test]
fn functional_equation_and_trivial_zeros() {
    assert_eq!(zeta_complex(-2.0_f64, 0.0).unwrap(), (0.0, 0.0));
    let (m1, _) = zeta_complex(-1.0_f64, 0.0).unwrap();
    assert!((m1 + 1.0 / 12.0).abs() < 1e-14);
    let (h, _) = zeta_complex(0.0_f64, 0.0).unwrap();
    assert!((h + 0.5).abs() < 1e-14);
}

#[test]
fn f32_and_uncertainty() {
    let (re, _) = zeta_complex(2.0_f32, 0.0).unwrap();
    assert!((re - 1.644_934).abs() < 1e-5);
    let m = Measured::new(100.0_f64, 0.01).unwrap();
    let u = hardy_z_u(m).unwrap();
    assert_eq!(u.value.to_bits(), hardy_z(100.0_f64).unwrap().to_bits());
    assert!(u.std_dev > 0.0);
    let th = riemann_siegel_theta_u(m).unwrap();
    assert_eq!(
        th.value.to_bits(),
        riemann_siegel_theta(100.0_f64).unwrap().to_bits()
    );
    assert!(
        (th.std_dev - 0.01 * 0.5 * (100.0_f64 / (2.0 * core::f64::consts::PI)).ln()).abs() < 1e-4
    );
}

fn bad<R>(e: &Result<R, Error>) -> bool {
    matches!(*e, Err(Error::InvalidInput { .. }))
}

#[test]
fn invalid_inputs_of_the_zeta_functions() {
    assert!(matches!(
        zeta_complex(1.0_f64, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert!(bad(&zeta_complex(f64::NAN, 0.0)));
    assert!(bad(&zeta_complex(0.5_f64, 1.0e4 + 1.0)));
    assert!(bad(&zeta_complex(300.0_f64, 0.0)));
    assert!(bad(&hurwitz_zeta_complex(2.0_f64, 0.0, 0.0)));
    assert!(bad(&hurwitz_zeta_complex(2.0_f64, 0.0, -1.0)));
    assert!(bad(&hurwitz_zeta_complex(-1.0_f64, 0.0, 1.0)));
    assert!(bad(&riemann_siegel_theta(1.0e6 + 1.0)));
    assert!(bad(&hardy_z(f64::INFINITY)));
    assert!(bad(&hardy_z(1.0e6 + 1.0)));
}

#[test]
fn invalid_inputs_of_the_zero_and_character_functions() {
    assert!(bad(&zeta_zero::<f64>(0)));
    assert!(bad(&zeta_zero::<f64>(10_001)));
    assert!(bad(&stieltjes_gamma::<f64>(21)));
    assert!(DirichletCharacter::new(0, 1).is_err());
    assert!(DirichletCharacter::new(1001, 1).is_err());
    assert!(DirichletCharacter::new(8, 2).is_err());
    assert!(DirichletCharacter::new(8, 0).is_err());
    let chi = DirichletCharacter::new(5, 2).unwrap();
    assert!(bad(&dirichlet_l(-1.0_f64, 0.0, &chi)));
    assert!(bad(&dirichlet_l(0.5_f64, 2000.0, &chi)));
    let p = DirichletCharacter::new(5, 1).unwrap();
    assert!(matches!(
        dirichlet_l(1.0_f64, 0.0, &p),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn psi_series_has_no_trouble_at_the_removable_points() {
    // Z across t where p = 1/4 and 3/4: sqrt(t / 2 pi) = N + 1/4 gives t = 2 pi (N + 1/4)^2.
    let tp = |x: f64| 2.0 * core::f64::consts::PI * x * x;
    for t in [tp(40.25), tp(40.75), tp(41.25)] {
        let z = hardy_z(t).unwrap();
        assert!(z.is_finite());
        let lo = hardy_z(t - 1e-6).unwrap();
        assert!((z - lo).abs() < 1e-3);
    }
}
