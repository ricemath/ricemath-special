//! scratch
use ricemath_special::{beta, ln_beta};
#[test]
fn explore() {
    for c in [170u64, 169, 171] {
        let mut s = String::new();
        for a in 1u64..=9 {
            let b = c - a;
            // N = (c-1) * C(c-2, a-1)
            let mut n: u128 = 1;
            for i in 0..(a - 1) { n = n * u128::from(c - 2 - i) / u128::from(i + 1); }
            n *= u128::from(c - 1);
            let r = 1.0 / (n as f64);
            let v = beta(a as f64, b as f64).unwrap();
            let l = ln_beta(a as f64, b as f64).unwrap();
            s += &format!(" a{a}:{}/{}", v.to_bits() as i64 - r.to_bits() as i64, l.to_bits() as i64 - (-(n as f64).ln()).to_bits() as i64);
        }
        println!("f64 c={c}{s}");
    }
    for c in [34u64, 33, 35] {
        let mut s = String::new();
        for a in 1u64..=8 {
            let b = c - a;
            let mut n: u128 = 1;
            for i in 0..(a - 1) { n = n * u128::from(c - 2 - i) / u128::from(i + 1); }
            n *= u128::from(c - 1);
            let r = 1.0 / (n as f32);
            let v = beta(a as f32, b as f32).unwrap();
            let l = ln_beta(a as f32, b as f32).unwrap();
            s += &format!(" a{a}:{}/{}", v.to_bits() as i64 - r.to_bits() as i64, l.to_bits() as i64 - (-(n as f32).ln()).to_bits() as i64);
        }
        println!("f32 c={c}{s}");
    }
}
