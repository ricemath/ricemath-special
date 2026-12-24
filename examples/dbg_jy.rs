//! Prints J and Y of real order at a few points.
use ricemath_special::bessel_real::bessel_jy_nu;

fn main() {
    for (nu, x) in [(0.5_f64, 1.0_f64), (1.0 / 3.0, 2.0), (-1.5, 0.7)] {
        println!("nu {nu} x {x}: {:?}", bessel_jy_nu(nu, x));
    }
}
