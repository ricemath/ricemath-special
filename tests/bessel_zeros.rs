//! Zeros of `J_n`, `Y_n` and `J_n'` (`spec/bessel_zeros.yaml`). Routes: O (mpmath table in
//! `tests/data/bessel_zeros/zeros.tsv`), P (sign-change count, residual, errors). Route X (scipy)
//! is not used: scipy has no table here; the mpmath rows cover the same pairs.

use ricemath_special::bessel::{bessel_jn, bessel_yn};
use ricemath_special::bessel_zeros::{
    bessel_j_prime_zero, bessel_j_zero, bessel_j_zeros, bessel_y_zero,
};
use std::fs;

fn ulp(x: f64) -> f64 {
    let b = x.abs().to_bits();
    f64::from_bits(b + 1) - f64::from_bits(b)
}

fn call(name: &str, n: u32, k: u32) -> f64 {
    match name {
        "bessel_j_zero" | "bessel_j_zeros" => bessel_j_zero::<f64>(n, k),
        "bessel_y_zero" => bessel_y_zero::<f64>(n, k),
        _ => bessel_j_prime_zero::<f64>(n, k),
    }
    .unwrap()
}

#[test]
fn given_reference_rows_when_zero_computed_then_within_4_ulp() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/bessel_zeros/zeros.tsv"
    );
    let text = fs::read_to_string(path).unwrap();
    let mut rows = 0;
    let mut fails = Vec::new();
    for l in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        let (n, k): (u32, u32) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        let want: f64 = f[3].parse().unwrap();
        let got = call(f[0], n, k);
        rows += 1;
        if (got - want).abs() > 4.0 * ulp(want) {
            fails.push(format!("{} n={n} k={k} got {got:e} want {want:e}", f[0]));
        }
    }
    assert!(rows >= 2400, "rows {rows}");
    assert!(
        fails.is_empty(),
        "failed rows {}: {:?}",
        fails.len(),
        &fails[..fails.len().min(10)]
    );
}

#[test]
fn given_spot_values_when_called_then_match() {
    let spots = [
        (bessel_j_zero::<f64>(0, 1).unwrap(), 2.404_825_557_695_773),
        (bessel_j_zero::<f64>(1, 1).unwrap(), 3.831_705_970_207_512_5),
        (bessel_j_zero::<f64>(0, 5).unwrap(), 14.930_917_708_487_787),
        (bessel_y_zero::<f64>(0, 1).unwrap(), 0.893_576_966_279_167_5),
        (
            bessel_j_prime_zero::<f64>(1, 1).unwrap(),
            1.841_183_781_340_659_3,
        ),
        (
            bessel_j_prime_zero::<f64>(0, 1).unwrap(),
            3.831_705_970_207_512_5,
        ),
    ];
    for (got, want) in spots {
        assert!((got - want).abs() <= 4.0 * ulp(want), "{got} {want}");
    }
}

#[test]
fn given_fill_when_called_then_equals_single_calls_and_f32_works() {
    let mut z = [0.0_f64; 12];
    bessel_j_zeros(3, &mut z).unwrap();
    for (i, v) in z.iter().enumerate() {
        assert_eq!(
            *v,
            bessel_j_zero::<f64>(3, u32::try_from(i).unwrap() + 1).unwrap()
        );
    }
    let s = bessel_j_zero::<f32>(0, 1).unwrap();
    assert!((f64::from(s) - 2.404_825_557_695_773).abs() < 3e-7);
    let mut none: [f64; 0] = [];
    assert!(bessel_j_zeros(0, &mut none).is_ok());
}

#[test]
fn given_limited_arguments_when_invalid_then_error() {
    assert!(bessel_j_zero::<f64>(101, 1).is_err());
    assert!(bessel_j_zero::<f64>(0, 0).is_err());
    assert!(bessel_j_zero::<f64>(0, 1001).is_err());
    assert!(bessel_y_zero::<f64>(101, 1).is_err());
    assert!(bessel_y_zero::<f64>(0, 1001).is_err());
    assert!(bessel_j_prime_zero::<f64>(0, 0).is_err());
    assert!(bessel_j_prime_zero::<f64>(101, 2).is_err());
    let mut big = [0.0_f64; 1001];
    assert!(bessel_j_zeros(0, &mut big).is_err());
    assert!(bessel_j_zeros(101, &mut big[..3]).is_err());
}

#[test]
fn given_a_zero_when_residual_then_below_4_ulp_times_slope() {
    for (n, k) in [(0_u32, 7_u32), (5, 20), (20, 50), (100, 3), (60, 400)] {
        let z = bessel_j_zero::<f64>(n, k).unwrap();
        let v = bessel_jn(i32::try_from(n).unwrap(), z).unwrap().abs();
        let slope = (bessel_jn(i32::try_from(n).unwrap() - 1, z).unwrap()
            - f64::from(n) / z * bessel_jn(i32::try_from(n).unwrap(), z).unwrap())
        .abs();
        assert!(v <= 4.0 * ulp(z) * slope + 1e-300, "n={n} k={k} {v:e}");
    }
}

/// Guard: the count of sign changes on a fine grid up to the zero equals k.
#[test]
fn given_small_orders_when_grid_scanned_then_sign_changes_equal_k() {
    let h = 0.1;
    let x0 = 0.05;
    for n in 0..=20_u32 {
        for which in 0..3 {
            let f = |x: f64| -> f64 {
                let ni = i32::try_from(n).unwrap();
                match which {
                    0 => bessel_jn(ni, x).unwrap(),
                    1 => bessel_yn(ni, x).unwrap(),
                    _ => {
                        if n == 0 {
                            -bessel_jn(1, x).unwrap()
                        } else {
                            bessel_jn(ni - 1, x).unwrap()
                                - f64::from(n) / x * bessel_jn(ni, x).unwrap()
                        }
                    }
                }
            };
            let zero = |k: u32| match which {
                0 => bessel_j_zero::<f64>(n, k).unwrap(),
                1 => bessel_y_zero::<f64>(n, k).unwrap(),
                _ => bessel_j_prime_zero::<f64>(n, k).unwrap(),
            };
            let last = zero(50);
            let m = (0_u32..10_000_000)
                .take_while(|&i| x0 + h * f64::from(i) <= last + 3.0 * h)
                .count();
            let mut prefix = vec![0_u32; m + 1];
            let mut prev = f(x0) > 0.0;
            for i in 1..=m {
                let cur = f(x0 + h * f64::from(u32::try_from(i).unwrap())) > 0.0;
                prefix[i] = prefix[i - 1] + u32::from(cur != prev);
                prev = cur;
            }
            for k in 1..=50 {
                let z = zero(k);
                let i = (0_u32..10_000_000)
                    .find(|&i| x0 + h * f64::from(i) >= z)
                    .map(|i| usize::try_from(i).unwrap())
                    .unwrap(); // first grid point at or above z
                assert_eq!(prefix[i], k, "which={which} n={n} k={k}");
                assert_eq!(prefix[i - 1], k - 1, "which={which} n={n} k={k}");
            }
        }
    }
}
