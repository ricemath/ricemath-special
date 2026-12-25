//! Given the ends of the guaranteed region, the functions of `polylog` give finite values with the
//! leading behaviour: `F_s(x) ~ x^(s+1) / Gamma(s+2)` for a large `x` and `e^x` for a very negative `x`.

use ricemath_special::polygamma::zeta;
use ricemath_special::polylog::{fermi_dirac, polylog};

#[test]
fn large_positive_argument() {
    let y = fermi_dirac(30.0_f64, 1e5).unwrap();
    // 1e5^31 / 31! with 31! = 8.222838654177922e33.
    let lead = 1e5_f64.powf(31.0) / 8.222_838_654_177_922e33;
    assert!((y / lead - 1.0).abs() < 1e-9, "{y} vs {lead}");
}

#[test]
fn very_negative_argument() {
    let y = fermi_dirac(2.0_f64, -700.0).unwrap();
    assert!((y / (-700.0_f64).exp() - 1.0).abs() < 1e-12);
}

#[test]
fn huge_negative_polylog() {
    let y = polylog(1.5_f64, -1e300).unwrap();
    let l = 1e300_f64.ln();
    // Li_s(-x) ~ -ln(x)^s / Gamma(s+1) for large x, Gamma(2.5) = 1.329340388179137.
    let lead = -l.powf(1.5) / 1.329_340_388_179_137;
    assert!((y / lead - 1.0).abs() < 1e-3, "{y} vs {lead}");
}

#[test]
fn polylog_at_one_is_zeta() {
    assert_eq!(polylog(2.5_f64, 1.0).unwrap(), zeta(2.5_f64).unwrap());
}
