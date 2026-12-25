//! Example: Tricomi's function `U(0.5, 0.5, 1)` with `hyperu`, and a map of the refused points.

fn main() {
    let r = ricemath_special::hyp1f1::hyperu(0.5, 0.5, 1.0);
    println!("{r:?}");
    if std::env::args().count() > 1 {
        // For each a and b: the largest x of a grid at which `hyperu` gives a number.
        for a in [
            0.25, 0.5, 1.5, 2.5, 5.5, 10.5, 25.5, -0.5, -2.5, -10.5, -25.5,
        ] {
            let mut row = String::new();
            for b in [-29.5, -10.5, -2.5, -0.5, 0.3, 0.5, 1.5, 2.5, 10.5, 29.5] {
                let mut last = 0.0;
                for i in 0..30 {
                    let x = 0.05 * 1.45_f64.powi(i);
                    if x <= 700.0 && ricemath_special::hyp1f1::hyperu(a, b, x).is_ok() {
                        last = x;
                    }
                }
                row.push_str(&format!(" {last:8.2}"));
            }
            println!("a={a:6}: {row}");
        }
    }
}
