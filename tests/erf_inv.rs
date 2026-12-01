//! Replay of every `erf_inv` and `erfc_inv` fixture row (routes O, X and P) and the route P identities.

mod common;

use ricemath_special::erf::erfc;

#[test]
fn measure_forward_round_trip() {
    // scipy float64 roots from values.tsv, to see how many eps the crate erfc misses q.
    let rows = [
        (1e-300_f64, 26.209469960516124_f64),
        (1e-20, 6.601580622355143),
        (0.01, 1.8213863677184496),
        (0.1, 1.163087153676674),
        (0.5, 0.4769362762044699),
    ];
    for (q, x) in rows {
        let y = erfc(x).unwrap();
        let units = (y - q).abs() / (f64::EPSILON * q.abs());
        eprintln!("q={q:e} x={x:.16e} erfc={y:e} units={units:.3}");
        // Neighbors.
        let bits = x.to_bits();
        for d in [-2_i64, -1, 1, 2] {
            let xn = f64::from_bits(bits.wrapping_add(d as u64));
            let yn = erfc(xn).unwrap();
            let un = (yn - q).abs() / (f64::EPSILON * q.abs());
            eprintln!("  d={d} x={xn:.16e} erfc={yn:e} units={un:.3}");
        }
    }
}
