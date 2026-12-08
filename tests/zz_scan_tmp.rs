//! temporary scan
use ricemath_special::erf::erf;
use ricemath_special::{gamma_p, gamma_q};
#[test]
fn scan() {
    let mut out = String::new();
    for k in 1..=20000u32 {
        let x = f64::from(k) / 20000.0;
        out += &format!("erf {k} {:x}\n", erf(x).unwrap().to_bits());
    }
    for ai in 1..=16u32 {
        let a = f64::from(ai) / 16.0;
        for k in 1..=400u32 {
            let x = f64::from(k) / 64.0;
            out += &format!(
                "g {ai} {k} {:x} {:x}\n",
                gamma_p(a, x).unwrap().to_bits(),
                gamma_q(a, x).unwrap().to_bits()
            );
        }
    }
    std::fs::write("target/scan_out.txt", out).unwrap();
}
