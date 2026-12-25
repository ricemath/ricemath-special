//! Example: Tricomi's function `U(0.5, 0.5, 1)` with `hyperu`.

fn main() {
    let r = ricemath_special::hyp1f1::hyperu(0.5, 0.5, 1.0);
    println!("{r:?}");
}
