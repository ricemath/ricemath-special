//! Prints J and Y at a few points.
use ricemath_special::bessel_real::bessel_j_nu;

fn main() {
    // x tiny: the series is the first term only
    for x in [1e-6_f64, 1e-3, 0.1] {
        println!("x {x}: {:?}", bessel_j_nu(1.0 / 3.0, x));
    }
}
