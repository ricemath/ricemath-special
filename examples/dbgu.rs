//! Example: Tricomi's function `U(0.5, 0.5, 1)` with `hyperu`.

fn main() {
    let u = ricemath_special::hyp1f1::hyperu(0.5, 0.5, 1.0).unwrap();
    assert!((u - 0.757_872_156_141_312_1).abs() < 1e-13);
}
