//! Prints gamma and J at a few points.
use ricemath_special::gamma::gamma;

fn main() {
    for a in [1.0 + 1.0 / 3.0, 1.0 + 2.0 / 3.0, 2.0 / 3.0, 1.5] {
        println!("{a}: {:?} pow {:?}", gamma(a), 0.05_f64.powf(1.0 / 3.0));
    }
}
