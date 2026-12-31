// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Fixed-seed Monte Carlo checks for all requested uncertainty forms.
use ricemath_special::uncertain::Measured;
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}
fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M],
    got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        assert!(
            (got[j].1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}",
            got[j].1
        );
    }
}
fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn airy_ai_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::airy_ai_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::airy::airy_ai(*a0).unwrap()];
    check("airy_ai", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::airy::airy_ai(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::airy_ai_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::airy::airy_ai(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::airy_ai_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn airy_aip_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::airy_aip_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::airy::airy_aip(*a0).unwrap()];
    check("airy_aip", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::airy::airy_aip(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::airy_aip_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::airy::airy_aip(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::airy_aip_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn airy_bi_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::airy_bi_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::airy::airy_bi(*a0).unwrap()];
    check("airy_bi", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::airy::airy_bi(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::airy_bi_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::airy::airy_bi(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::airy_bi_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn airy_bip_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::airy_bip_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::airy::airy_bip(*a0).unwrap()];
    check("airy_bip", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::airy::airy_bip(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::airy_bip_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::airy::airy_bip(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::airy_bip_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn airy_aie_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::airy_aie_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::airy::airy_aie(*a0).unwrap()];
    check("airy_aie", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::airy::airy_aie(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::airy_aie_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::airy::airy_aie(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::airy_aie_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn airy_aipe_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::airy_aipe_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::airy::airy_aipe(*a0).unwrap()];
    check("airy_aipe", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::airy::airy_aipe(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::airy_aipe_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::airy::airy_aipe(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::airy_aipe_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn airy_bie_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::airy_bie_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::airy::airy_bie(*a0).unwrap()];
    check("airy_bie", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::airy::airy_bie(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::airy_bie_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::airy::airy_bie(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::airy_bie_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn airy_bipe_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::airy_bipe_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::airy::airy_bipe(*a0).unwrap()];
    check("airy_bipe", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::airy::airy_bipe(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::airy_bipe_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::airy::airy_bipe(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::airy_bipe_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn airy_u_agrees_with_monte_carlo() {
    let r = ricemath_special::airy::airy_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| {
        let r = ricemath_special::airy::airy(*a0).unwrap();
        [r.0, r.1, r.2, r.3]
    };
    check(
        "airy",
        [1.2],
        [0.0024],
        f,
        [
            (r.0.value, r.0.std_dev),
            (r.1.value, r.1.std_dev),
            (r.2.value, r.2.std_dev),
            (r.3.value, r.3.std_dev),
        ],
    );
    let p = ricemath_special::airy::airy(1.2_f64).unwrap();
    let r = ricemath_special::airy::airy_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    assert_eq!(r.2.value.to_bits(), p.2.to_bits());
    assert_eq!(r.2.std_dev, 0.0);
    assert_eq!(r.3.value.to_bits(), p.3.to_bits());
    assert_eq!(r.3.std_dev, 0.0);
    let p = ricemath_special::airy::airy(1.2_f32).unwrap();
    let r = ricemath_special::airy::airy_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    assert_eq!(r.2.value.to_bits(), p.2.to_bits());
    assert_eq!(r.2.std_dev, 0.0);
    assert_eq!(r.3.value.to_bits(), p.3.to_bits());
    assert_eq!(r.3.std_dev, 0.0);
}

#[test]
fn airy_scaled_u_agrees_with_monte_carlo() {
    let r = ricemath_special::airy::airy_scaled_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| {
        let r = ricemath_special::airy::airy_scaled(*a0).unwrap();
        [r.0, r.1, r.2, r.3]
    };
    check(
        "airy_scaled",
        [1.2],
        [0.0024],
        f,
        [
            (r.0.value, r.0.std_dev),
            (r.1.value, r.1.std_dev),
            (r.2.value, r.2.std_dev),
            (r.3.value, r.3.std_dev),
        ],
    );
    let p = ricemath_special::airy::airy_scaled(1.2_f64).unwrap();
    let r = ricemath_special::airy::airy_scaled_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    assert_eq!(r.2.value.to_bits(), p.2.to_bits());
    assert_eq!(r.2.std_dev, 0.0);
    assert_eq!(r.3.value.to_bits(), p.3.to_bits());
    assert_eq!(r.3.std_dev, 0.0);
    let p = ricemath_special::airy::airy_scaled(1.2_f32).unwrap();
    let r = ricemath_special::airy::airy_scaled_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    assert_eq!(r.2.value.to_bits(), p.2.to_bits());
    assert_eq!(r.2.std_dev, 0.0);
    assert_eq!(r.3.value.to_bits(), p.3.to_bits());
    assert_eq!(r.3.std_dev, 0.0);
}

#[test]
fn bessel_jn_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_jn_u(2, m(1.2, 0.0024)).unwrap();
    let f = |[a1]: &[f64; 1]| [ricemath_special::bessel::bessel_jn(2, *a1).unwrap()];
    check("bessel_jn", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_jn(2, 1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_jn_u(2, Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_jn(2, 1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_jn_u(2, Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_j0_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_j0_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::bessel::bessel_j0(*a0).unwrap()];
    check("bessel_j0", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_j0(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_j0_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_j0(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_j0_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_j1_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_j1_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::bessel::bessel_j1(*a0).unwrap()];
    check("bessel_j1", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_j1(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_j1_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_j1(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_j1_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_yn_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_yn_u(2, m(1.2, 0.0024)).unwrap();
    let f = |[a1]: &[f64; 1]| [ricemath_special::bessel::bessel_yn(2, *a1).unwrap()];
    check("bessel_yn", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_yn(2, 1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_yn_u(2, Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_yn(2, 1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_yn_u(2, Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_y0_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_y0_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::bessel::bessel_y0(*a0).unwrap()];
    check("bessel_y0", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_y0(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_y0_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_y0(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_y0_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_y1_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_y1_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::bessel::bessel_y1(*a0).unwrap()];
    check("bessel_y1", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_y1(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_y1_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_y1(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_y1_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_in_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_in_u(2, m(1.2, 0.0024)).unwrap();
    let f = |[a1]: &[f64; 1]| [ricemath_special::bessel::bessel_in(2, *a1).unwrap()];
    check("bessel_in", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_in(2, 1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_in_u(2, Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_in(2, 1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_in_u(2, Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_ine_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_ine_u(2, m(1.2, 0.0024)).unwrap();
    let f = |[a1]: &[f64; 1]| [ricemath_special::bessel::bessel_ine(2, *a1).unwrap()];
    check("bessel_ine", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_ine(2, 1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_ine_u(2, Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_ine(2, 1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_ine_u(2, Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_i0_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_i0_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::bessel::bessel_i0(*a0).unwrap()];
    check("bessel_i0", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_i0(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_i0_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_i0(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_i0_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_i1_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_i1_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::bessel::bessel_i1(*a0).unwrap()];
    check("bessel_i1", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_i1(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_i1_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_i1(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_i1_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_i0e_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_i0e_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::bessel::bessel_i0e(*a0).unwrap()];
    check("bessel_i0e", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_i0e(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_i0e_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_i0e(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_i0e_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_i1e_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_i1e_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::bessel::bessel_i1e(*a0).unwrap()];
    check("bessel_i1e", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_i1e(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_i1e_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_i1e(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_i1e_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_kn_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_kn_u(2, m(1.2, 0.0024)).unwrap();
    let f = |[a1]: &[f64; 1]| [ricemath_special::bessel::bessel_kn(2, *a1).unwrap()];
    check("bessel_kn", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_kn(2, 1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_kn_u(2, Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_kn(2, 1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_kn_u(2, Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_kne_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_kne_u(2, m(1.2, 0.0024)).unwrap();
    let f = |[a1]: &[f64; 1]| [ricemath_special::bessel::bessel_kne(2, *a1).unwrap()];
    check("bessel_kne", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_kne(2, 1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_kne_u(2, Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_kne(2, 1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_kne_u(2, Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_k0_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_k0_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::bessel::bessel_k0(*a0).unwrap()];
    check("bessel_k0", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_k0(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_k0_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_k0(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_k0_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_k1_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_k1_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::bessel::bessel_k1(*a0).unwrap()];
    check("bessel_k1", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_k1(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_k1_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_k1(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_k1_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_k0e_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_k0e_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::bessel::bessel_k0e(*a0).unwrap()];
    check("bessel_k0e", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_k0e(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_k0e_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_k0e(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_k0e_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_k1e_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::bessel_k1e_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::bessel::bessel_k1e(*a0).unwrap()];
    check("bessel_k1e", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::bessel::bessel_k1e(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_k1e_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::bessel_k1e(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::bessel_k1e_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn spherical_bessel_j_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::spherical_bessel_j_u(2, m(1.2, 0.0024)).unwrap();
    let f = |[a1]: &[f64; 1]| [ricemath_special::bessel::spherical_bessel_j(2, *a1).unwrap()];
    check(
        "spherical_bessel_j",
        [1.2],
        [0.0024],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::bessel::spherical_bessel_j(2, 1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::spherical_bessel_j_u(2, Measured::exact(1.2_f64))
        .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::spherical_bessel_j(2, 1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::spherical_bessel_j_u(2, Measured::exact(1.2_f32))
        .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn spherical_bessel_y_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::spherical_bessel_y_u(2, m(1.2, 0.0024)).unwrap();
    let f = |[a1]: &[f64; 1]| [ricemath_special::bessel::spherical_bessel_y(2, *a1).unwrap()];
    check(
        "spherical_bessel_y",
        [1.2],
        [0.0024],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::bessel::spherical_bessel_y(2, 1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::spherical_bessel_y_u(2, Measured::exact(1.2_f64))
        .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::bessel::spherical_bessel_y(2, 1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::spherical_bessel_y_u(2, Measured::exact(1.2_f32))
        .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bessel_ik_nu_u_agrees_with_monte_carlo() {
    let r = ricemath_special::bessel_real::bessel_ik_nu_u(0.5, m(1.2, 0.0024)).unwrap();
    let f = |[a1]: &[f64; 1]| {
        let r = ricemath_special::bessel_real::bessel_ik_nu(0.5, *a1).unwrap();
        [r.0, r.1]
    };
    check(
        "bessel_ik_nu",
        [1.2],
        [0.0024],
        f,
        [(r.0.value, r.0.std_dev), (r.1.value, r.1.std_dev)],
    );
    let p = ricemath_special::bessel_real::bessel_ik_nu(0.5_f64, 1.2_f64).unwrap();
    let r =
        ricemath_special::bessel_real::bessel_ik_nu_u(0.5_f64, Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    let p = ricemath_special::bessel_real::bessel_ik_nu(0.5_f32, 1.2_f32).unwrap();
    let r =
        ricemath_special::bessel_real::bessel_ik_nu_u(0.5_f32, Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
}

#[test]
fn bessel_jy_nu_u_agrees_with_monte_carlo() {
    let r = ricemath_special::bessel_real::bessel_jy_nu_u(0.5, m(1.2, 0.0024)).unwrap();
    let f = |[a1]: &[f64; 1]| {
        let r = ricemath_special::bessel_real::bessel_jy_nu(0.5, *a1).unwrap();
        [r.0, r.1]
    };
    check(
        "bessel_jy_nu",
        [1.2],
        [0.0024],
        f,
        [(r.0.value, r.0.std_dev), (r.1.value, r.1.std_dev)],
    );
    let p = ricemath_special::bessel_real::bessel_jy_nu(0.5_f64, 1.2_f64).unwrap();
    let r =
        ricemath_special::bessel_real::bessel_jy_nu_u(0.5_f64, Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    let p = ricemath_special::bessel_real::bessel_jy_nu(0.5_f32, 1.2_f32).unwrap();
    let r =
        ricemath_special::bessel_real::bessel_jy_nu_u(0.5_f32, Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
}

#[test]
fn chi2_cdf_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::chi2_cdf_u(m(3.0, 0.006), m(4.0, 0.008)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| [ricemath_special::distributions::chi2_cdf(*a0, *a1).unwrap()];
    check(
        "chi2_cdf",
        [3.0, 4.0],
        [0.006, 0.008],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::chi2_cdf(3.0_f64, 4.0_f64).unwrap();
    let r = ricemath_special::uncertain_rest::chi2_cdf_u(
        Measured::exact(3.0_f64),
        Measured::exact(4.0_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::chi2_cdf(3.0_f32, 4.0_f32).unwrap();
    let r = ricemath_special::uncertain_rest::chi2_cdf_u(
        Measured::exact(3.0_f32),
        Measured::exact(4.0_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn chi2_sf_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::chi2_sf_u(m(3.0, 0.006), m(4.0, 0.008)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| [ricemath_special::distributions::chi2_sf(*a0, *a1).unwrap()];
    check(
        "chi2_sf",
        [3.0, 4.0],
        [0.006, 0.008],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::chi2_sf(3.0_f64, 4.0_f64).unwrap();
    let r = ricemath_special::uncertain_rest::chi2_sf_u(
        Measured::exact(3.0_f64),
        Measured::exact(4.0_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::chi2_sf(3.0_f32, 4.0_f32).unwrap();
    let r = ricemath_special::uncertain_rest::chi2_sf_u(
        Measured::exact(3.0_f32),
        Measured::exact(4.0_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn chi_square_quantile_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::chi_square_quantile_u(m(0.3, 0.0006), m(4.0, 0.008))
        .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_special::distributions::chi_square_quantile(*a0, *a1).unwrap()]
    };
    check(
        "chi_square_quantile",
        [0.3, 4.0],
        [0.0006, 0.008],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::chi_square_quantile(0.3_f64, 4.0_f64).unwrap();
    let r = ricemath_special::uncertain_rest::chi_square_quantile_u(
        Measured::exact(0.3_f64),
        Measured::exact(4.0_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::chi_square_quantile(0.3_f32, 4.0_f32).unwrap();
    let r = ricemath_special::uncertain_rest::chi_square_quantile_u(
        Measured::exact(0.3_f32),
        Measured::exact(4.0_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn chi_square_quantile_upper_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::chi_square_quantile_upper_u(
        m(0.3, 0.0006),
        m(4.0, 0.008),
    )
    .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_special::distributions::chi_square_quantile_upper(*a0, *a1).unwrap()]
    };
    check(
        "chi_square_quantile_upper",
        [0.3, 4.0],
        [0.0006, 0.008],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::chi_square_quantile_upper(0.3_f64, 4.0_f64).unwrap();
    let r = ricemath_special::uncertain_rest::chi_square_quantile_upper_u(
        Measured::exact(0.3_f64),
        Measured::exact(4.0_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::chi_square_quantile_upper(0.3_f32, 4.0_f32).unwrap();
    let r = ricemath_special::uncertain_rest::chi_square_quantile_upper_u(
        Measured::exact(0.3_f32),
        Measured::exact(4.0_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn gamma_dist_cdf_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::gamma_dist_cdf_u(
        m(3.0, 0.006),
        m(2.5, 0.005),
        m(1.5, 0.003),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_special::distributions::gamma_dist_cdf(*a0, *a1, *a2).unwrap()]
    };
    check(
        "gamma_dist_cdf",
        [3.0, 2.5, 1.5],
        [0.006, 0.005, 0.003],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::gamma_dist_cdf(3.0_f64, 2.5_f64, 1.5_f64).unwrap();
    let r = ricemath_special::uncertain_rest::gamma_dist_cdf_u(
        Measured::exact(3.0_f64),
        Measured::exact(2.5_f64),
        Measured::exact(1.5_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::gamma_dist_cdf(3.0_f32, 2.5_f32, 1.5_f32).unwrap();
    let r = ricemath_special::uncertain_rest::gamma_dist_cdf_u(
        Measured::exact(3.0_f32),
        Measured::exact(2.5_f32),
        Measured::exact(1.5_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn gamma_dist_sf_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::gamma_dist_sf_u(
        m(3.0, 0.006),
        m(2.5, 0.005),
        m(1.5, 0.003),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_special::distributions::gamma_dist_sf(*a0, *a1, *a2).unwrap()]
    };
    check(
        "gamma_dist_sf",
        [3.0, 2.5, 1.5],
        [0.006, 0.005, 0.003],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::gamma_dist_sf(3.0_f64, 2.5_f64, 1.5_f64).unwrap();
    let r = ricemath_special::uncertain_rest::gamma_dist_sf_u(
        Measured::exact(3.0_f64),
        Measured::exact(2.5_f64),
        Measured::exact(1.5_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::gamma_dist_sf(3.0_f32, 2.5_f32, 1.5_f32).unwrap();
    let r = ricemath_special::uncertain_rest::gamma_dist_sf_u(
        Measured::exact(3.0_f32),
        Measured::exact(2.5_f32),
        Measured::exact(1.5_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn gamma_dist_quantile_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::gamma_dist_quantile_u(
        m(0.3, 0.0006),
        m(2.5, 0.005),
        m(1.5, 0.003),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_special::distributions::gamma_dist_quantile(*a0, *a1, *a2).unwrap()]
    };
    check(
        "gamma_dist_quantile",
        [0.3, 2.5, 1.5],
        [0.0006, 0.005, 0.003],
        f,
        [(r.value, r.std_dev)],
    );
    let p =
        ricemath_special::distributions::gamma_dist_quantile(0.3_f64, 2.5_f64, 1.5_f64).unwrap();
    let r = ricemath_special::uncertain_rest::gamma_dist_quantile_u(
        Measured::exact(0.3_f64),
        Measured::exact(2.5_f64),
        Measured::exact(1.5_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p =
        ricemath_special::distributions::gamma_dist_quantile(0.3_f32, 2.5_f32, 1.5_f32).unwrap();
    let r = ricemath_special::uncertain_rest::gamma_dist_quantile_u(
        Measured::exact(0.3_f32),
        Measured::exact(2.5_f32),
        Measured::exact(1.5_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn poisson_cdf_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::poisson_cdf_u(m(3.0, 0.0), m(2.5, 0.005)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| [ricemath_special::distributions::poisson_cdf(*a0, *a1).unwrap()];
    check(
        "poisson_cdf",
        [3.0, 2.5],
        [0.0, 0.005],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::poisson_cdf(3.0_f64, 2.5_f64).unwrap();
    let r = ricemath_special::uncertain_rest::poisson_cdf_u(
        Measured::exact(3.0_f64),
        Measured::exact(2.5_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::poisson_cdf(3.0_f32, 2.5_f32).unwrap();
    let r = ricemath_special::uncertain_rest::poisson_cdf_u(
        Measured::exact(3.0_f32),
        Measured::exact(2.5_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn poisson_sf_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::poisson_sf_u(m(3.0, 0.0), m(2.5, 0.005)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| [ricemath_special::distributions::poisson_sf(*a0, *a1).unwrap()];
    check(
        "poisson_sf",
        [3.0, 2.5],
        [0.0, 0.005],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::poisson_sf(3.0_f64, 2.5_f64).unwrap();
    let r = ricemath_special::uncertain_rest::poisson_sf_u(
        Measured::exact(3.0_f64),
        Measured::exact(2.5_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::poisson_sf(3.0_f32, 2.5_f32).unwrap();
    let r = ricemath_special::uncertain_rest::poisson_sf_u(
        Measured::exact(3.0_f32),
        Measured::exact(2.5_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn student_t_sf_u_agrees_with_monte_carlo() {
    let r =
        ricemath_special::uncertain_rest::student_t_sf_u(m(1.2, 0.0024), m(8.0, 0.016)).unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_special::distributions::student_t_sf(*a0, *a1).unwrap()];
    check(
        "student_t_sf",
        [1.2, 8.0],
        [0.0024, 0.016],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::student_t_sf(1.2_f64, 8.0_f64).unwrap();
    let r = ricemath_special::uncertain_rest::student_t_sf_u(
        Measured::exact(1.2_f64),
        Measured::exact(8.0_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::student_t_sf(1.2_f32, 8.0_f32).unwrap();
    let r = ricemath_special::uncertain_rest::student_t_sf_u(
        Measured::exact(1.2_f32),
        Measured::exact(8.0_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn student_t_ppf_u_agrees_with_monte_carlo() {
    let r =
        ricemath_special::uncertain_rest::student_t_ppf_u(m(0.8, 0.0016), m(8.0, 0.016)).unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_special::distributions::student_t_ppf(*a0, *a1).unwrap()];
    check(
        "student_t_ppf",
        [0.8, 8.0],
        [0.0016, 0.016],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::student_t_ppf(0.8_f64, 8.0_f64).unwrap();
    let r = ricemath_special::uncertain_rest::student_t_ppf_u(
        Measured::exact(0.8_f64),
        Measured::exact(8.0_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::student_t_ppf(0.8_f32, 8.0_f32).unwrap();
    let r = ricemath_special::uncertain_rest::student_t_ppf_u(
        Measured::exact(0.8_f32),
        Measured::exact(8.0_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn student_t_two_sided_quantile_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::student_t_two_sided_quantile_u(
        m(0.8, 0.0016),
        m(8.0, 0.016),
    )
    .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_special::distributions::student_t_two_sided_quantile(*a0, *a1).unwrap()]
    };
    check(
        "student_t_two_sided_quantile",
        [0.8, 8.0],
        [0.0016, 0.016],
        f,
        [(r.value, r.std_dev)],
    );
    let p =
        ricemath_special::distributions::student_t_two_sided_quantile(0.8_f64, 8.0_f64).unwrap();
    let r = ricemath_special::uncertain_rest::student_t_two_sided_quantile_u(
        Measured::exact(0.8_f64),
        Measured::exact(8.0_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p =
        ricemath_special::distributions::student_t_two_sided_quantile(0.8_f32, 8.0_f32).unwrap();
    let r = ricemath_special::uncertain_rest::student_t_two_sided_quantile_u(
        Measured::exact(0.8_f32),
        Measured::exact(8.0_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn f_quantile_u_agrees_with_monte_carlo() {
    let r =
        ricemath_special::uncertain_rest::f_quantile_u(m(0.3, 0.0006), m(5.0, 0.01), m(8.0, 0.016))
            .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_special::distributions::f_quantile(*a0, *a1, *a2).unwrap()]
    };
    check(
        "f_quantile",
        [0.3, 5.0, 8.0],
        [0.0006, 0.01, 0.016],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::f_quantile(0.3_f64, 5.0_f64, 8.0_f64).unwrap();
    let r = ricemath_special::uncertain_rest::f_quantile_u(
        Measured::exact(0.3_f64),
        Measured::exact(5.0_f64),
        Measured::exact(8.0_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::f_quantile(0.3_f32, 5.0_f32, 8.0_f32).unwrap();
    let r = ricemath_special::uncertain_rest::f_quantile_u(
        Measured::exact(0.3_f32),
        Measured::exact(5.0_f32),
        Measured::exact(8.0_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}
