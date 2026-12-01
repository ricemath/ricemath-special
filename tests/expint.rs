//! Replay and recurrence checks for the exponential integrals `E_1(x)` and `E_n(x)`.

use ricemath_special::incomplete_gamma::{expint_e1, expint_en};
use ricemath_special::{Error, Float};

fn num(field: &str) -> f64 {
    field.parse().unwrap()
}

/// Checks one row. Columns: function, a1, a2, error, o (route O), x (route X), scale, k.
/// The row passes when it gives the named error, or when `|y - o| <= k * eps * scale` and
/// `|y - x| <= k * eps * scale + |x - o|`.
fn passes<T: Float>(fields: &[&str]) -> bool {
    let [function, a1, a2, error, o, x, scale, k] = fields[..] else {
        return false;
    };
    let got: Result<T, Error> = match function {
        "expint_en" => expint_en(a1.parse().unwrap(), T::from_f64(num(a2))),
        "expint_e1" => expint_e1(T::from_f64(num(a1))),
        _ => return false,
    };
    match (error.strip_prefix("InvalidInput:"), got) {
        (Some(want), Err(Error::InvalidInput { name, .. })) => name == want,
        (None, Err(Error::NoValue { .. })) => error == "NoValue",
        (None, Ok(y)) if error == "-" => {
            let (y, o, x) = (y.to_f64(), num(o), num(x));
            let bound = num(k) * T::EPSILON.to_f64() * num(scale);
            (y - o).abs() <= bound && (y - x).abs() <= bound + (x - o).abs()
        }
        _ => false,
    }
}

/// Replays every row; returns the numbers of rows and of error rows.
fn replay<T: Float>(data: &str) -> (usize, usize) {
    let mut lines = data.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\ta1\ta2\terror\to\tx\tscale\tk")
    );
    let (mut rows, mut error_rows) = (0, 0);
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        assert!(passes::<T>(&fields), "failed row {line:?}");
        rows += 1;
        error_rows += usize::from(fields[3] != "-");
    }
    (rows, error_rows)
}

#[test]
fn oracle_rows() {
    assert_eq!(replay::<f64>(include_str!("data/expint.tsv")), (42, 5));
    // The six rows at x = 100 are below the smallest normal f32 value and are not made.
    assert_eq!(replay::<f32>(include_str!("data/expint_f32.tsv")), (36, 5));
}

/// Route P: `E_(n+1)(x) = (exp(-x) - x E_n(x)) / n`, within 256 eps of the left side.
/// Also `expint_e1(x)` has the value of `expint_en(1, x)`.
fn identities<T: Float>() {
    for x in [T::HALF, T::TWO] {
        assert_eq!(expint_e1(x).unwrap(), expint_en(1, x).unwrap());
        for n in [1_u32, 2, 5] {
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
fn route_p() {
    identities::<f64>();
    identities::<f32>();
    for x in [1e-6_f64, 1.0, 1.5, 10.0, 100.0] {
        let (e1, en) = (expint_e1(x).unwrap(), expint_en(1, x).unwrap());
        assert_eq!(e1.to_bits(), en.to_bits());
    }
    for x in [1e-6_f32, 0.5, 1.0, 1.5, 2.0, 10.0, 100.0] {
        let (e1, en) = (expint_e1(x).unwrap(), expint_en(1, x).unwrap());
        assert_eq!(e1.to_bits(), en.to_bits());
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
    let tiny = f64::from_bits(1);
    assert!(matches!(expint_en(0, tiny), Err(Error::NoValue { .. })));
}
