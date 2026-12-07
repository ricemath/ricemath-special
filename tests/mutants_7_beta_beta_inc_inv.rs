//! scratch
use ricemath_special::{beta, ln_beta};
#[test]
fn explore() {
    for c in [170u64] {
        let mut s = String::new();
        for a in 10u64..=28 {
            let b = c - a;
            let mut n: u128 = 1;
            for i in 0..(a - 1) { n = n * u128::from(c - 2 - i) / u128::from(i + 1); }
            n = n.checked_mul(u128::from(c - 1)).unwrap();
            let r = 1.0 / (n as f64);
            let v = beta(a as f64, b as f64).unwrap();
            let l = ln_beta(a as f64, b as f64).unwrap();
            s += &format!(" a{a}:{}/{}", v.to_bits() as i64 - r.to_bits() as i64, l.to_bits() as i64 - (-(n as f64).ln()).to_bits() as i64);
        }
        println!("f64 c={c}{s}");
    }
    for c in [34u64] {
        let mut s = String::new();
        for a in 9u64..=17 {
            let b = c - a;
            let mut n: u128 = 1;
            for i in 0..(a - 1) { n = n * u128::from(c - 2 - i) / u128::from(i + 1); }
            n *= u128::from(c - 1);
            let r = (1.0 / (n as f64)) as f32;
            let v = beta(a as f32, b as f32).unwrap();
            let l = ln_beta(a as f32, b as f32).unwrap();
            s += &format!(" a{a}:{}/{}", v.to_bits() as i64 - r.to_bits() as i64, l.to_bits() as i64 - ((-(n as f64).ln()) as f32).to_bits() as i64);
        }
        println!("f32 c={c}{s}");
    }
}
