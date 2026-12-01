//! Replay and recurrence checks for the exponential integrals `E_1(x)` and `E_n(x)`.

use ricemath_special::incomplete_gamma::{expint_e1, expint_en};
use ricemath_special::{Error, Float};

fn num(field: &str) -> f64 {
    field.parse().unwrap()
}

/// Calls the function of a row: `expint_en(a1, a2)` or `expint_e1(a1)`.
fn call<T: Float>(function: &str, a1: &str, a2: &str) -> Result<T, Error> {
    match function {
        "expint_en" => expint_en(a1.parse().unwrap(), T::from_f64(num(a2))),
        "expint_e1" => expint_e1(T::from_f64(num(a1))),
        other => panic!("unknown function {other}"),
    }
}

/// Replays every row; returns the numbers of rows and of error rows.
///
/// Columns: function, a1, a2, error, o (route O), x (route X), scale, k. A row passes when
/// `|y - o| <= k * eps * scale` and `|y - x| <= k * eps * scale + |x - o|`, or when it
/// gives the named error.
fn replay<T: Float>(data: &str) -> (usize, usize) {
    let mut lines = data.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\ta1\ta2\terror\to\tx\tscale\tk")
    );
    let (mut rows, mut error_rows) = (0, 0);
    let mut failures = Vec::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let [function, a1, a2, error, o, x, scale, k] = fields[..] else {
            panic!("bad row {line:?}");
        };
        rows += 1;
        let got = call::<T>(function, a1, a2);
        let ok = if error == "-" {
            let (o, x) = (num(o), num(x));
            let bound = num(k) * T::EPSILON.to_f64() * num(scale);
            got.is_ok_and(|y| {
                let y = y.to_f64();
                (y - o).abs() <= bound && (y - x).abs() <= bound + (x - o).abs()
            })
        } else {
            error_rows += 1;
            match error.strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => matches!(got, Err(Error::NoValue { .. })),
            }
        };
        if !ok {
            failures.push(format!("{line:?}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "failed rows:\n{}", failures.join("\n"));
    (rows, error_rows)
}

#[test]
fn oracle_rows_f64() {
    assert_eq!(replay::<f64>(include_str!("data/expint.tsv")), (42, 5));
}

#[test]
fn oracle_rows_f32() {
    // The six rows at x = 100 are below the smallest normal f32 value and are not made.
    assert_eq!(replay::<f32>(include_str!("data/expint_f32.tsv")), (36, 5));
}

/// Route P: `E_(n+1)(x) = (exp(-x) - x E_n(x)) / n`, within 256 eps of the left side.
fn recurrence<T: Float>() {
    for n in [1_u32, 2, 5] {
        for x in [T::HALF, T::TWO] {
            let left = expint_en(n + 1, x).unwrap();
            let right = ((-x).exp() - x * expint_en(n, x).unwrap()) / T::from_f64(f64::from(n));
            let bound = 256.0 * T::EPSILON.to_f64() * left.to_f64().abs();
            assert!(
                (left - right).to_f64().abs() <= bound,
                "n = {n}, x = {x}: {left} and {right}"
            );
        }
    }
}

#[test]
fn upward_recurrence() {
    recurrence::<f64>();
    recurrence::<f32>();
}

#[test]
fn e1_is_en_of_order_one() {
    for x in [1e-6_f64, 0.5, 1.0, 1.5, 10.0, 100.0] {
        assert_eq!(
            expint_e1(x).unwrap().to_bits(),
            expint_en(1, x).unwrap().to_bits()
        );
    }
    for x in [1e-6_f32, 0.5, 1.0, 1.5, 10.0] {
        assert_eq!(
            expint_e1(x).unwrap().to_bits(),
            expint_en(1, x).unwrap().to_bits()
        );
    }
}

#[test]
fn input_edges() {
    // The order n is checked before x.
    assert!(matches!(
        expint_en(1001, f64::NAN),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(expint_en(1000, 0.5_f64).is_ok());
    assert!(expint_en(1000, 2.0_f32).is_ok());
    assert!(matches!(expint_en(0, 0.0_f64), Err(Error::NoValue { .. })));
    assert!(matches!(expint_e1(0.0_f32), Err(Error::NoValue { .. })));
    // exp(-x) / x overflows.
    assert!(matches!(
        expint_en(0, f64::from_bits(1)),
        Err(Error::NoValue { .. })
    ));
}
