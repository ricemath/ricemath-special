//! scratch
use ricemath_special::{beta, beta_inc_inv, ln_beta};
#[test]
fn explore() {
    for a in [1.0f64, 2.0, 3.0, 0.5, 10.0, 20.0, 85.0] {
        let b = 170.0 - a;
        println!("f64 a={a} b={b} lnb={:e} beta={:e} ref1={:e}", ln_beta(a,b).unwrap(), beta(a,b).unwrap(), -(169.0f64).ln());
    }
    for a in [1.0f32, 2.0, 3.0, 0.5, 10.0, 17.0] {
        let b = 34.0 - a;
        println!("f32 a={a} b={b} lnb={:e} beta={:e} ref1={:e}", ln_beta(a,b).unwrap(), beta(a,b).unwrap(), -(33.0f32).ln());
    }
    let p = 2f64.powi(-500);
    println!("{:?} {:e}", beta_inc_inv(0.5f64, 1.0, p), 2f64.powi(-1000));
    let p = 2f32.powi(-60);
    println!("{:?} {:e}", beta_inc_inv(0.5f32, 1.0, p), 2f32.powi(-120));
}
