//! scratch
use ricemath_special::polylog::*;
#[test]
fn scratch() {
    let mut out = String::new();
    for s in [-0.9, -0.5, 0.5, 2.0] {
        for x in [0.0, 1.0, 2.0, 5.0, 8.0, 10.0, 20.0, 50.0, 100.0] {
            out += &format!("s {s} x {x}: {:?}\n", fermi_dirac(s, x).map_err(|_| "ERR"));
        }
    }
    panic!("{out}");
}
