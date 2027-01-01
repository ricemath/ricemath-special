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

#[test]
fn f_quantile_upper_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::f_quantile_upper_u(
        m(0.3, 0.0006),
        m(5.0, 0.01),
        m(8.0, 0.016),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_special::distributions::f_quantile_upper(*a0, *a1, *a2).unwrap()]
    };
    check(
        "f_quantile_upper",
        [0.3, 5.0, 8.0],
        [0.0006, 0.01, 0.016],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::f_quantile_upper(0.3_f64, 5.0_f64, 8.0_f64).unwrap();
    let r = ricemath_special::uncertain_rest::f_quantile_upper_u(
        Measured::exact(0.3_f64),
        Measured::exact(5.0_f64),
        Measured::exact(8.0_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::f_quantile_upper(0.3_f32, 5.0_f32, 8.0_f32).unwrap();
    let r = ricemath_special::uncertain_rest::f_quantile_upper_u(
        Measured::exact(0.3_f32),
        Measured::exact(5.0_f32),
        Measured::exact(8.0_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn binomial_sf_u_agrees_with_monte_carlo() {
    let r =
        ricemath_special::uncertain_rest::binomial_sf_u(m(3.0, 0.0), m(10.0, 0.0), m(0.4, 0.001))
            .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_special::distributions::binomial_sf(*a0, *a1, *a2).unwrap()]
    };
    check(
        "binomial_sf",
        [3.0, 10.0, 0.4],
        [0.0, 0.0, 0.001],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::binomial_sf(3.0_f64, 10.0_f64, 0.4_f64).unwrap();
    let r = ricemath_special::uncertain_rest::binomial_sf_u(
        Measured::exact(3.0_f64),
        Measured::exact(10.0_f64),
        Measured::exact(0.4_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::binomial_sf(3.0_f32, 10.0_f32, 0.4_f32).unwrap();
    let r = ricemath_special::uncertain_rest::binomial_sf_u(
        Measured::exact(3.0_f32),
        Measured::exact(10.0_f32),
        Measured::exact(0.4_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn neg_binomial_cdf_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::neg_binomial_cdf_u(
        m(3.0, 0.0),
        m(4.0, 0.0),
        m(0.5, 0.001),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_special::distributions::neg_binomial_cdf(*a0, *a1, *a2).unwrap()]
    };
    check(
        "neg_binomial_cdf",
        [3.0, 4.0, 0.5],
        [0.0, 0.0, 0.001],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::distributions::neg_binomial_cdf(3.0_f64, 4.0_f64, 0.5_f64).unwrap();
    let r = ricemath_special::uncertain_rest::neg_binomial_cdf_u(
        Measured::exact(3.0_f64),
        Measured::exact(4.0_f64),
        Measured::exact(0.5_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::distributions::neg_binomial_cdf(3.0_f32, 4.0_f32, 0.5_f32).unwrap();
    let r = ricemath_special::uncertain_rest::neg_binomial_cdf_u(
        Measured::exact(3.0_f32),
        Measured::exact(4.0_f32),
        Measured::exact(0.5_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn voigt_profile_dx_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::voigt_profile_dx_u(
        m(0.8, 0.0016),
        m(1.2, 0.0024),
        m(0.7, 0.0014),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_special::faddeeva::voigt_profile_dx(*a0, *a1, *a2).unwrap()]
    };
    check(
        "voigt_profile_dx",
        [0.8, 1.2, 0.7],
        [0.0016, 0.0024, 0.0014],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::faddeeva::voigt_profile_dx(0.8_f64, 1.2_f64, 0.7_f64).unwrap();
    let r = ricemath_special::uncertain_rest::voigt_profile_dx_u(
        Measured::exact(0.8_f64),
        Measured::exact(1.2_f64),
        Measured::exact(0.7_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::faddeeva::voigt_profile_dx(0.8_f32, 1.2_f32, 0.7_f32).unwrap();
    let r = ricemath_special::uncertain_rest::voigt_profile_dx_u(
        Measured::exact(0.8_f32),
        Measured::exact(1.2_f32),
        Measured::exact(0.7_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn voigt_profile_dsigma_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::voigt_profile_dsigma_u(
        m(0.8, 0.0016),
        m(1.2, 0.0024),
        m(0.7, 0.0014),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_special::faddeeva::voigt_profile_dsigma(*a0, *a1, *a2).unwrap()]
    };
    check(
        "voigt_profile_dsigma",
        [0.8, 1.2, 0.7],
        [0.0016, 0.0024, 0.0014],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::faddeeva::voigt_profile_dsigma(0.8_f64, 1.2_f64, 0.7_f64).unwrap();
    let r = ricemath_special::uncertain_rest::voigt_profile_dsigma_u(
        Measured::exact(0.8_f64),
        Measured::exact(1.2_f64),
        Measured::exact(0.7_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::faddeeva::voigt_profile_dsigma(0.8_f32, 1.2_f32, 0.7_f32).unwrap();
    let r = ricemath_special::uncertain_rest::voigt_profile_dsigma_u(
        Measured::exact(0.8_f32),
        Measured::exact(1.2_f32),
        Measured::exact(0.7_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn voigt_profile_dgamma_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::voigt_profile_dgamma_u(
        m(0.8, 0.0016),
        m(1.2, 0.0024),
        m(0.7, 0.0014),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_special::faddeeva::voigt_profile_dgamma(*a0, *a1, *a2).unwrap()]
    };
    check(
        "voigt_profile_dgamma",
        [0.8, 1.2, 0.7],
        [0.0016, 0.0024, 0.0014],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::faddeeva::voigt_profile_dgamma(0.8_f64, 1.2_f64, 0.7_f64).unwrap();
    let r = ricemath_special::uncertain_rest::voigt_profile_dgamma_u(
        Measured::exact(0.8_f64),
        Measured::exact(1.2_f64),
        Measured::exact(0.7_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::faddeeva::voigt_profile_dgamma(0.8_f32, 1.2_f32, 0.7_f32).unwrap();
    let r = ricemath_special::uncertain_rest::voigt_profile_dgamma_u(
        Measured::exact(0.8_f32),
        Measured::exact(1.2_f32),
        Measured::exact(0.7_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn fresnel_f_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::fresnel_f_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::fresnel::fresnel_f(*a0).unwrap()];
    check("fresnel_f", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::fresnel::fresnel_f(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::fresnel_f_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::fresnel::fresnel_f(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::fresnel_f_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn fresnel_g_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::fresnel_g_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::fresnel::fresnel_g(*a0).unwrap()];
    check("fresnel_g", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::fresnel::fresnel_g(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::fresnel_g_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::fresnel::fresnel_g(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::fresnel_g_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn hyp2f1_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::hyp2f1_u(
        m(0.5, 0.001),
        m(1.5, 0.003),
        m(2.5, 0.005),
        m(0.3, 0.0006),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        [ricemath_special::hyp2f1::hyp2f1(*a0, *a1, *a2, *a3).unwrap()]
    };
    check(
        "hyp2f1",
        [0.5, 1.5, 2.5, 0.3],
        [0.001, 0.003, 0.005, 0.0006],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::hyp2f1::hyp2f1(0.5_f64, 1.5_f64, 2.5_f64, 0.3_f64).unwrap();
    let r = ricemath_special::uncertain_rest::hyp2f1_u(
        Measured::exact(0.5_f64),
        Measured::exact(1.5_f64),
        Measured::exact(2.5_f64),
        Measured::exact(0.3_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::hyp2f1::hyp2f1(0.5_f32, 1.5_f32, 2.5_f32, 0.3_f32).unwrap();
    let r = ricemath_special::uncertain_rest::hyp2f1_u(
        Measured::exact(0.5_f32),
        Measured::exact(1.5_f32),
        Measured::exact(2.5_f32),
        Measured::exact(0.3_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn hyp2f1_regularized_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::hyp2f1_regularized_u(
        m(0.5, 0.001),
        m(1.5, 0.003),
        m(2.5, 0.005),
        m(0.3, 0.0006),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        [ricemath_special::hyp2f1::hyp2f1_regularized(*a0, *a1, *a2, *a3).unwrap()]
    };
    check(
        "hyp2f1_regularized",
        [0.5, 1.5, 2.5, 0.3],
        [0.001, 0.003, 0.005, 0.0006],
        f,
        [(r.value, r.std_dev)],
    );
    let p =
        ricemath_special::hyp2f1::hyp2f1_regularized(0.5_f64, 1.5_f64, 2.5_f64, 0.3_f64).unwrap();
    let r = ricemath_special::uncertain_rest::hyp2f1_regularized_u(
        Measured::exact(0.5_f64),
        Measured::exact(1.5_f64),
        Measured::exact(2.5_f64),
        Measured::exact(0.3_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p =
        ricemath_special::hyp2f1::hyp2f1_regularized(0.5_f32, 1.5_f32, 2.5_f32, 0.3_f32).unwrap();
    let r = ricemath_special::uncertain_rest::hyp2f1_regularized_u(
        Measured::exact(0.5_f32),
        Measured::exact(1.5_f32),
        Measured::exact(2.5_f32),
        Measured::exact(0.3_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn lambert_w0_branch_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::lambert_w0_branch_u(m(0.3, 0.0006)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::lambert_w::lambert_w0_branch(*a0).unwrap()];
    check(
        "lambert_w0_branch",
        [0.3],
        [0.0006],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::lambert_w::lambert_w0_branch(0.3_f64).unwrap();
    let r =
        ricemath_special::uncertain_rest::lambert_w0_branch_u(Measured::exact(0.3_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::lambert_w::lambert_w0_branch(0.3_f32).unwrap();
    let r =
        ricemath_special::uncertain_rest::lambert_w0_branch_u(Measured::exact(0.3_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn lambert_wm1_branch_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::lambert_wm1_branch_u(m(0.2, 0.0004)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::lambert_w::lambert_wm1_branch(*a0).unwrap()];
    check(
        "lambert_wm1_branch",
        [0.2],
        [0.0004],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::lambert_w::lambert_wm1_branch(0.2_f64).unwrap();
    let r =
        ricemath_special::uncertain_rest::lambert_wm1_branch_u(Measured::exact(0.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::lambert_w::lambert_wm1_branch(0.2_f32).unwrap();
    let r =
        ricemath_special::uncertain_rest::lambert_wm1_branch_u(Measured::exact(0.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn lambert_w0_prime_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::lambert_w0_prime_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::lambert_w::lambert_w0_prime(*a0).unwrap()];
    check(
        "lambert_w0_prime",
        [1.2],
        [0.0024],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::lambert_w::lambert_w0_prime(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::lambert_w0_prime_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::lambert_w::lambert_w0_prime(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::lambert_w0_prime_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn lambert_wm1_prime_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::lambert_wm1_prime_u(m(-0.2, 0.0004)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::lambert_w::lambert_wm1_prime(*a0).unwrap()];
    check(
        "lambert_wm1_prime",
        [-0.2],
        [0.0004],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::lambert_w::lambert_wm1_prime(-0.2_f64).unwrap();
    let r =
        ricemath_special::uncertain_rest::lambert_wm1_prime_u(Measured::exact(-0.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::lambert_w::lambert_wm1_prime(-0.2_f32).unwrap();
    let r =
        ricemath_special::uncertain_rest::lambert_wm1_prime_u(Measured::exact(-0.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn lambert_w0_prime_branch_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::lambert_w0_prime_branch_u(m(0.3, 0.0006)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::lambert_w::lambert_w0_prime_branch(*a0).unwrap()];
    check(
        "lambert_w0_prime_branch",
        [0.3],
        [0.0006],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::lambert_w::lambert_w0_prime_branch(0.3_f64).unwrap();
    let r = ricemath_special::uncertain_rest::lambert_w0_prime_branch_u(Measured::exact(0.3_f64))
        .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::lambert_w::lambert_w0_prime_branch(0.3_f32).unwrap();
    let r = ricemath_special::uncertain_rest::lambert_w0_prime_branch_u(Measured::exact(0.3_f32))
        .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn lambert_wm1_prime_branch_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::lambert_wm1_prime_branch_u(m(0.2, 0.0004)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::lambert_w::lambert_wm1_prime_branch(*a0).unwrap()];
    check(
        "lambert_wm1_prime_branch",
        [0.2],
        [0.0004],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::lambert_w::lambert_wm1_prime_branch(0.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::lambert_wm1_prime_branch_u(Measured::exact(0.2_f64))
        .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::lambert_w::lambert_wm1_prime_branch(0.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::lambert_wm1_prime_branch_u(Measured::exact(0.2_f32))
        .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn wright_omega_prime_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::wright_omega_prime_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::lambert_w::wright_omega_prime(*a0).unwrap()];
    check(
        "wright_omega_prime",
        [1.2],
        [0.0024],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::lambert_w::wright_omega_prime(1.2_f64).unwrap();
    let r =
        ricemath_special::uncertain_rest::wright_omega_prime_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::lambert_w::wright_omega_prime(1.2_f32).unwrap();
    let r =
        ricemath_special::uncertain_rest::wright_omega_prime_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn fermi_dirac_minus_half_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::fermi_dirac_minus_half_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::polylog::fermi_dirac_minus_half(*a0).unwrap()];
    check(
        "fermi_dirac_minus_half",
        [1.2],
        [0.0024],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::polylog::fermi_dirac_minus_half(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::fermi_dirac_minus_half_u(Measured::exact(1.2_f64))
        .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::polylog::fermi_dirac_minus_half(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::fermi_dirac_minus_half_u(Measured::exact(1.2_f32))
        .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn fermi_dirac_half_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::fermi_dirac_half_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::polylog::fermi_dirac_half(*a0).unwrap()];
    check(
        "fermi_dirac_half",
        [1.2],
        [0.0024],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::polylog::fermi_dirac_half(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::fermi_dirac_half_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::polylog::fermi_dirac_half(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::fermi_dirac_half_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn fermi_dirac_three_halves_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::fermi_dirac_three_halves_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::polylog::fermi_dirac_three_halves(*a0).unwrap()];
    check(
        "fermi_dirac_three_halves",
        [1.2],
        [0.0024],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::polylog::fermi_dirac_three_halves(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::fermi_dirac_three_halves_u(Measured::exact(1.2_f64))
        .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::polylog::fermi_dirac_three_halves(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::fermi_dirac_three_halves_u(Measured::exact(1.2_f32))
        .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn log1mexp_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::log1mexp_u(m(-1.5, 0.003)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::stable::log1mexp(*a0).unwrap()];
    check("log1mexp", [-1.5], [0.003], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::stable::log1mexp(-1.5_f64).unwrap();
    let r = ricemath_special::uncertain_rest::log1mexp_u(Measured::exact(-1.5_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::log1mexp(-1.5_f32).unwrap();
    let r = ricemath_special::uncertain_rest::log1mexp_u(Measured::exact(-1.5_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn logaddexp_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::logaddexp_u(m(1.2, 0.0024), m(0.7, 0.0014)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| [ricemath_special::stable::logaddexp(*a0, *a1)];
    check(
        "logaddexp",
        [1.2, 0.7],
        [0.0024, 0.0014],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::stable::logaddexp(1.2_f64, 0.7_f64);
    let r = ricemath_special::uncertain_rest::logaddexp_u(
        Measured::exact(1.2_f64),
        Measured::exact(0.7_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::logaddexp(1.2_f32, 0.7_f32);
    let r = ricemath_special::uncertain_rest::logaddexp_u(
        Measured::exact(1.2_f32),
        Measured::exact(0.7_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn logsubexp_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::logsubexp_u(m(1.2, 0.0024), m(0.5, 0.001)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| [ricemath_special::stable::logsubexp(*a0, *a1).unwrap()];
    check(
        "logsubexp",
        [1.2, 0.5],
        [0.0024, 0.001],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::stable::logsubexp(1.2_f64, 0.5_f64).unwrap();
    let r = ricemath_special::uncertain_rest::logsubexp_u(
        Measured::exact(1.2_f64),
        Measured::exact(0.5_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::logsubexp(1.2_f32, 0.5_f32).unwrap();
    let r = ricemath_special::uncertain_rest::logsubexp_u(
        Measured::exact(1.2_f32),
        Measured::exact(0.5_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn log_expit_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::log_expit_u(m(0.8, 0.0016)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::stable::log_expit(*a0)];
    check("log_expit", [0.8], [0.0016], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::stable::log_expit(0.8_f64);
    let r = ricemath_special::uncertain_rest::log_expit_u(Measured::exact(0.8_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::log_expit(0.8_f32);
    let r = ricemath_special::uncertain_rest::log_expit_u(Measured::exact(0.8_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn xlog1py_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::xlog1py_u(m(1.5, 0.003), m(0.4, 0.0008)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| [ricemath_special::stable::xlog1py(*a0, *a1)];
    check(
        "xlog1py",
        [1.5, 0.4],
        [0.003, 0.0008],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::stable::xlog1py(1.5_f64, 0.4_f64);
    let r = ricemath_special::uncertain_rest::xlog1py_u(
        Measured::exact(1.5_f64),
        Measured::exact(0.4_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::xlog1py(1.5_f32, 0.4_f32);
    let r = ricemath_special::uncertain_rest::xlog1py_u(
        Measured::exact(1.5_f32),
        Measured::exact(0.4_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn entr_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::entr_u(m(0.3, 0.0006)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::stable::entr(*a0)];
    check("entr", [0.3], [0.0006], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::stable::entr(0.3_f64);
    let r = ricemath_special::uncertain_rest::entr_u(Measured::exact(0.3_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::entr(0.3_f32);
    let r = ricemath_special::uncertain_rest::entr_u(Measured::exact(0.3_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn rel_entr_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::rel_entr_u(m(0.3, 0.0006), m(0.6, 0.0012)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| [ricemath_special::stable::rel_entr(*a0, *a1)];
    check(
        "rel_entr",
        [0.3, 0.6],
        [0.0006, 0.0012],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::stable::rel_entr(0.3_f64, 0.6_f64);
    let r = ricemath_special::uncertain_rest::rel_entr_u(
        Measured::exact(0.3_f64),
        Measured::exact(0.6_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::rel_entr(0.3_f32, 0.6_f32);
    let r = ricemath_special::uncertain_rest::rel_entr_u(
        Measured::exact(0.3_f32),
        Measured::exact(0.6_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn sinc_pi_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::sinc_pi_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::stable::sinc_pi(*a0)];
    check("sinc_pi", [1.2], [0.0024], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::stable::sinc_pi(1.2_f64);
    let r = ricemath_special::uncertain_rest::sinc_pi_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::sinc_pi(1.2_f32);
    let r = ricemath_special::uncertain_rest::sinc_pi_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn cosm1_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::cosm1_u(m(0.8, 0.0016)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::stable::cosm1(*a0)];
    check("cosm1", [0.8], [0.0016], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::stable::cosm1(0.8_f64);
    let r = ricemath_special::uncertain_rest::cosm1_u(Measured::exact(0.8_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::cosm1(0.8_f32);
    let r = ricemath_special::uncertain_rest::cosm1_u(Measured::exact(0.8_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn powm1_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::powm1_u(m(1.5, 0.003), m(0.7, 0.0014)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| [ricemath_special::stable::powm1(*a0, *a1).unwrap()];
    check(
        "powm1",
        [1.5, 0.7],
        [0.003, 0.0014],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::stable::powm1(1.5_f64, 0.7_f64).unwrap();
    let r = ricemath_special::uncertain_rest::powm1_u(
        Measured::exact(1.5_f64),
        Measured::exact(0.7_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::powm1(1.5_f32, 0.7_f32).unwrap();
    let r = ricemath_special::uncertain_rest::powm1_u(
        Measured::exact(1.5_f32),
        Measured::exact(0.7_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn sqrt1pm1_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::sqrt1pm1_u(m(0.4, 0.0008)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::stable::sqrt1pm1(*a0).unwrap()];
    check("sqrt1pm1", [0.4], [0.0008], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::stable::sqrt1pm1(0.4_f64).unwrap();
    let r = ricemath_special::uncertain_rest::sqrt1pm1_u(Measured::exact(0.4_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::sqrt1pm1(0.4_f32).unwrap();
    let r = ricemath_special::uncertain_rest::sqrt1pm1_u(Measured::exact(0.4_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn log1pmx_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::log1pmx_u(m(0.5, 0.001)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::stable::log1pmx(*a0).unwrap()];
    check("log1pmx", [0.5], [0.001], f, [(r.value, r.std_dev)]);
    let p = ricemath_special::stable::log1pmx(0.5_f64).unwrap();
    let r = ricemath_special::uncertain_rest::log1pmx_u(Measured::exact(0.5_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::log1pmx(0.5_f32).unwrap();
    let r = ricemath_special::uncertain_rest::log1pmx_u(Measured::exact(0.5_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn hypot3_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::hypot3_u(m(1.0, 0.002), m(2.0, 0.004), m(3.0, 0.006))
        .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| [ricemath_special::stable::hypot3(*a0, *a1, *a2)];
    check(
        "hypot3",
        [1.0, 2.0, 3.0],
        [0.002, 0.004, 0.006],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::stable::hypot3(1.0_f64, 2.0_f64, 3.0_f64);
    let r = ricemath_special::uncertain_rest::hypot3_u(
        Measured::exact(1.0_f64),
        Measured::exact(2.0_f64),
        Measured::exact(3.0_f64),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::stable::hypot3(1.0_f32, 2.0_f32, 3.0_f32);
    let r = ricemath_special::uncertain_rest::hypot3_u(
        Measured::exact(1.0_f32),
        Measured::exact(2.0_f32),
        Measured::exact(3.0_f32),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn sin_integral_si_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::sin_integral_si_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::trig_integrals::sin_integral_si(*a0).unwrap()];
    check(
        "sin_integral_si",
        [1.2],
        [0.0024],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::trig_integrals::sin_integral_si(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::sin_integral_si_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::trig_integrals::sin_integral_si(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::sin_integral_si_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn cos_integral_cin_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::cos_integral_cin_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::trig_integrals::cos_integral_cin(*a0).unwrap()];
    check(
        "cos_integral_cin",
        [1.2],
        [0.0024],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::trig_integrals::cos_integral_cin(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::cos_integral_cin_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::trig_integrals::cos_integral_cin(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::cos_integral_cin_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn trig_integral_f_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::trig_integral_f_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::trig_integrals::trig_integral_f(*a0).unwrap()];
    check(
        "trig_integral_f",
        [1.2],
        [0.0024],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::trig_integrals::trig_integral_f(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::trig_integral_f_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::trig_integrals::trig_integral_f(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::trig_integral_f_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn faddeeva_w_u_agrees_with_monte_carlo() {
    let r = ricemath_special::faddeeva::faddeeva_w_u(m(0.8, 0.0016), m(0.6, 0.0012)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        let r = ricemath_special::faddeeva::faddeeva_w(*a0, *a1).unwrap();
        [r.0, r.1]
    };
    check(
        "faddeeva_w",
        [0.8, 0.6],
        [0.0016, 0.0012],
        f,
        [(r.0.value, r.0.std_dev), (r.1.value, r.1.std_dev)],
    );
    let p = ricemath_special::faddeeva::faddeeva_w(0.8_f64, 0.6_f64).unwrap();
    let r = ricemath_special::faddeeva::faddeeva_w_u(
        Measured::exact(0.8_f64),
        Measured::exact(0.6_f64),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    let p = ricemath_special::faddeeva::faddeeva_w(0.8_f32, 0.6_f32).unwrap();
    let r = ricemath_special::faddeeva::faddeeva_w_u(
        Measured::exact(0.8_f32),
        Measured::exact(0.6_f32),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
}

#[test]
fn erf_complex_u_agrees_with_monte_carlo() {
    let r = ricemath_special::faddeeva::erf_complex_u(m(0.8, 0.0016), m(0.6, 0.0012)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        let r = ricemath_special::faddeeva::erf_complex(*a0, *a1).unwrap();
        [r.0, r.1]
    };
    check(
        "erf_complex",
        [0.8, 0.6],
        [0.0016, 0.0012],
        f,
        [(r.0.value, r.0.std_dev), (r.1.value, r.1.std_dev)],
    );
    let p = ricemath_special::faddeeva::erf_complex(0.8_f64, 0.6_f64).unwrap();
    let r = ricemath_special::faddeeva::erf_complex_u(
        Measured::exact(0.8_f64),
        Measured::exact(0.6_f64),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    let p = ricemath_special::faddeeva::erf_complex(0.8_f32, 0.6_f32).unwrap();
    let r = ricemath_special::faddeeva::erf_complex_u(
        Measured::exact(0.8_f32),
        Measured::exact(0.6_f32),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
}

#[test]
fn erfc_complex_u_agrees_with_monte_carlo() {
    let r = ricemath_special::faddeeva::erfc_complex_u(m(0.8, 0.0016), m(0.6, 0.0012)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        let r = ricemath_special::faddeeva::erfc_complex(*a0, *a1).unwrap();
        [r.0, r.1]
    };
    check(
        "erfc_complex",
        [0.8, 0.6],
        [0.0016, 0.0012],
        f,
        [(r.0.value, r.0.std_dev), (r.1.value, r.1.std_dev)],
    );
    let p = ricemath_special::faddeeva::erfc_complex(0.8_f64, 0.6_f64).unwrap();
    let r = ricemath_special::faddeeva::erfc_complex_u(
        Measured::exact(0.8_f64),
        Measured::exact(0.6_f64),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    let p = ricemath_special::faddeeva::erfc_complex(0.8_f32, 0.6_f32).unwrap();
    let r = ricemath_special::faddeeva::erfc_complex_u(
        Measured::exact(0.8_f32),
        Measured::exact(0.6_f32),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
}

#[test]
fn erfi_complex_u_agrees_with_monte_carlo() {
    let r = ricemath_special::faddeeva::erfi_complex_u(m(0.8, 0.0016), m(0.6, 0.0012)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        let r = ricemath_special::faddeeva::erfi_complex(*a0, *a1).unwrap();
        [r.0, r.1]
    };
    check(
        "erfi_complex",
        [0.8, 0.6],
        [0.0016, 0.0012],
        f,
        [(r.0.value, r.0.std_dev), (r.1.value, r.1.std_dev)],
    );
    let p = ricemath_special::faddeeva::erfi_complex(0.8_f64, 0.6_f64).unwrap();
    let r = ricemath_special::faddeeva::erfi_complex_u(
        Measured::exact(0.8_f64),
        Measured::exact(0.6_f64),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    let p = ricemath_special::faddeeva::erfi_complex(0.8_f32, 0.6_f32).unwrap();
    let r = ricemath_special::faddeeva::erfi_complex_u(
        Measured::exact(0.8_f32),
        Measured::exact(0.6_f32),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
}

#[test]
fn fresnel_u_agrees_with_monte_carlo() {
    let r = ricemath_special::fresnel::fresnel_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| {
        let r = ricemath_special::fresnel::fresnel(*a0).unwrap();
        [r.0, r.1]
    };
    check(
        "fresnel",
        [1.2],
        [0.0024],
        f,
        [(r.0.value, r.0.std_dev), (r.1.value, r.1.std_dev)],
    );
    let p = ricemath_special::fresnel::fresnel(1.2_f64).unwrap();
    let r = ricemath_special::fresnel::fresnel_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    let p = ricemath_special::fresnel::fresnel(1.2_f32).unwrap();
    let r = ricemath_special::fresnel::fresnel_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
}

#[test]
fn sin_cos_integral_u_agrees_with_monte_carlo() {
    let r = ricemath_special::trig_integrals::sin_cos_integral_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| {
        let r = ricemath_special::trig_integrals::sin_cos_integral(*a0).unwrap();
        [r.0, r.1]
    };
    check(
        "sin_cos_integral",
        [1.2],
        [0.0024],
        f,
        [(r.0.value, r.0.std_dev), (r.1.value, r.1.std_dev)],
    );
    let p = ricemath_special::trig_integrals::sin_cos_integral(1.2_f64).unwrap();
    let r = ricemath_special::trig_integrals::sin_cos_integral_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    let p = ricemath_special::trig_integrals::sin_cos_integral(1.2_f32).unwrap();
    let r = ricemath_special::trig_integrals::sin_cos_integral_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
}

#[test]
fn trig_integral_g_u_agrees_with_monte_carlo() {
    let r = ricemath_special::uncertain_rest::trig_integral_g_u(m(1.2, 0.0024)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_special::trig_integrals::trig_integral_g(*a0).unwrap()];
    check(
        "trig_integral_g",
        [1.2],
        [0.0024],
        f,
        [(r.value, r.std_dev)],
    );
    let p = ricemath_special::trig_integrals::trig_integral_g(1.2_f64).unwrap();
    let r = ricemath_special::uncertain_rest::trig_integral_g_u(Measured::exact(1.2_f64)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let p = ricemath_special::trig_integrals::trig_integral_g(1.2_f32).unwrap();
    let r = ricemath_special::uncertain_rest::trig_integral_g_u(Measured::exact(1.2_f32)).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn zeta_complex_u_agrees_with_monte_carlo() {
    let r = ricemath_special::zeta_complex::zeta_complex_u(m(2.3, 0.0046), m(0.7, 0.0014)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        let r = ricemath_special::zeta_complex::zeta_complex(*a0, *a1).unwrap();
        [r.0, r.1]
    };
    check(
        "zeta_complex",
        [2.3, 0.7],
        [0.0046, 0.0014],
        f,
        [(r.0.value, r.0.std_dev), (r.1.value, r.1.std_dev)],
    );
    let p = ricemath_special::zeta_complex::zeta_complex(2.3_f64, 0.7_f64).unwrap();
    let r = ricemath_special::zeta_complex::zeta_complex_u(
        Measured::exact(2.3_f64),
        Measured::exact(0.7_f64),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    let p = ricemath_special::zeta_complex::zeta_complex(2.3_f32, 0.7_f32).unwrap();
    let r = ricemath_special::zeta_complex::zeta_complex_u(
        Measured::exact(2.3_f32),
        Measured::exact(0.7_f32),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
}

#[test]
fn hurwitz_zeta_complex_u_agrees_with_monte_carlo() {
    let r = ricemath_special::zeta_complex::hurwitz_zeta_complex_u(
        m(2.3, 0.0046),
        m(0.7, 0.0014),
        m(1.2, 0.0024),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        let r = ricemath_special::zeta_complex::hurwitz_zeta_complex(*a0, *a1, *a2).unwrap();
        [r.0, r.1]
    };
    check(
        "hurwitz_zeta_complex",
        [2.3, 0.7, 1.2],
        [0.0046, 0.0014, 0.0024],
        f,
        [(r.0.value, r.0.std_dev), (r.1.value, r.1.std_dev)],
    );
    let p =
        ricemath_special::zeta_complex::hurwitz_zeta_complex(2.3_f64, 0.7_f64, 1.2_f64).unwrap();
    let r = ricemath_special::zeta_complex::hurwitz_zeta_complex_u(
        Measured::exact(2.3_f64),
        Measured::exact(0.7_f64),
        Measured::exact(1.2_f64),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    let p =
        ricemath_special::zeta_complex::hurwitz_zeta_complex(2.3_f32, 0.7_f32, 1.2_f32).unwrap();
    let r = ricemath_special::zeta_complex::hurwitz_zeta_complex_u(
        Measured::exact(2.3_f32),
        Measured::exact(0.7_f32),
        Measured::exact(1.2_f32),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
}

#[test]
fn dirichlet_l_u_agrees_with_monte_carlo() {
    let r = ricemath_special::zeta_complex::dirichlet_l_u(
        m(2.3, 0.0046),
        m(0.7, 0.0014),
        &ricemath_special::zeta_complex::DirichletCharacter::new(4, 3).unwrap(),
    )
    .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        let r = ricemath_special::zeta_complex::dirichlet_l(
            *a0,
            *a1,
            &ricemath_special::zeta_complex::DirichletCharacter::new(4, 3).unwrap(),
        )
        .unwrap();
        [r.0, r.1]
    };
    check(
        "dirichlet_l",
        [2.3, 0.7],
        [0.0046, 0.0014],
        f,
        [(r.0.value, r.0.std_dev), (r.1.value, r.1.std_dev)],
    );
    let p = ricemath_special::zeta_complex::dirichlet_l(
        2.3_f64,
        0.7_f64,
        &ricemath_special::zeta_complex::DirichletCharacter::new(4, 3).unwrap(),
    )
    .unwrap();
    let r = ricemath_special::zeta_complex::dirichlet_l_u(
        Measured::exact(2.3_f64),
        Measured::exact(0.7_f64),
        &ricemath_special::zeta_complex::DirichletCharacter::new(4, 3).unwrap(),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
    let p = ricemath_special::zeta_complex::dirichlet_l(
        2.3_f32,
        0.7_f32,
        &ricemath_special::zeta_complex::DirichletCharacter::new(4, 3).unwrap(),
    )
    .unwrap();
    let r = ricemath_special::zeta_complex::dirichlet_l_u(
        Measured::exact(2.3_f32),
        Measured::exact(0.7_f32),
        &ricemath_special::zeta_complex::DirichletCharacter::new(4, 3).unwrap(),
    )
    .unwrap();
    assert_eq!(r.0.value.to_bits(), p.0.to_bits());
    assert_eq!(r.0.std_dev, 0.0);
    assert_eq!(r.1.value.to_bits(), p.1.to_bits());
    assert_eq!(r.1.std_dev, 0.0);
}
