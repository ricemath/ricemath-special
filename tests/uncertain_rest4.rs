//! Analytic checks of independent list-input uncertainty propagation.
use ricemath_special::stable::{logsumexp, logsumexp_u, logsumexp_weighted, logsumexp_weighted_u};
use ricemath_special::uncertain::{Measured, UncertainError, WarningKind};

fn m(x: f64, s: f64) -> Measured<f64> {
    Measured::new(x, s).unwrap()
}
fn close(got: f64, expected: f64) {
    assert!(
        (got - expected).abs() <= 1e-6 * expected.abs(),
        "{got} != {expected}"
    );
}

// Given a log-sum, when inputs are independent, then softmax slopes give its spread.
#[test]
fn logsum_analytic_slopes_and_plain_bits() {
    for offset in [0.0, 1000.0, -1000.0, 1e15] {
        let values = [offset, offset + 1.0, offset - 2.0];
        let xs = [m(values[0], 0.01), m(values[1], 0.02), m(values[2], 0.03)];
        let mut work = [9.0; 4];
        let result = logsumexp_u(&xs, &mut work).unwrap();
        assert_eq!(result.value.to_bits(), logsumexp(&values).to_bits());
        assert_eq!(&work[..3], &values);
        assert_eq!(work[3], 9.0);
        let denom = (-1.0_f64).exp() + 1.0 + (-3.0_f64).exp();
        let expected = ((0.01 * (-1.0_f64).exp()).powi(2)
            + 0.02_f64.powi(2)
            + (0.03 * (-3.0_f64).exp()).powi(2))
        .sqrt()
            / denom;
        close(result.std_dev, expected);
        assert!(result.warning.is_none());
    }
    let r = logsumexp_u(&[m(2.0, 0.03)], &mut [0.0]).unwrap();
    close(r.std_dev, 0.03);
    let r = logsumexp_u(&[m(0.0, 0.0), m(-800.0, 1e300)], &mut [0.0; 2]).unwrap();
    close(r.std_dev, (-800.0 + 1e300_f64.ln()).exp());

    let xs = [m(4.0, 0.02); 257];
    close(
        logsumexp_u(&xs, &mut [0.0; 257]).unwrap().std_dev,
        0.02 / 257.0_f64.sqrt(),
    );
}

// Given signed measured weights, when propagated, then both input slopes contribute.
#[test]
fn weighted_analytic_slopes_both_signs_and_plain_bits() {
    for sign in [1.0, -1.0] {
        for offset in [0.0, 1000.0, -1000.0, 1e15] {
            let values = [offset + 1.0, offset - 1.0];
            let weights = [2.0 * sign, -0.5 * sign];
            let xs = [m(values[0], 0.002), m(values[1], 0.003)];
            let ws = [m(weights[0], 0.004), m(weights[1], 0.005)];
            let (r, got_sign) =
                logsumexp_weighted_u(&xs, &ws, &mut [0.0; 2], &mut [0.0; 2]).unwrap();
            let plain = logsumexp_weighted(&values, &weights).unwrap();
            assert_eq!(r.value.to_bits(), plain.0.to_bits());
            assert_eq!(got_sign.to_bits(), plain.1.to_bits());
            let e = (-2.0_f64).exp();
            let sum = 2.0 - 0.5 * e;
            let expected = ((2.0_f64 * 0.002).powi(2)
                + (0.5 * e * 0.003).powi(2)
                + 0.004_f64.powi(2)
                + (e * 0.005).powi(2))
            .sqrt()
                / sum;
            close(r.std_dev, expected);
        }
    }
}

// Given zero or tiny weights, when slopes are evaluated, then inactive exact inputs are skipped.
#[test]
fn zero_weights_tiny_weights_and_cancellation_warning() {
    let (r, _) = logsumexp_weighted_u(
        &[m(700.0, 0.1), m(0.0, 0.01)],
        &[Measured::exact(0.0), Measured::exact(1.0)],
        &mut [0.0; 2],
        &mut [0.0; 2],
    )
    .unwrap();
    close(r.std_dev, 0.01);
    let (r, _) = logsumexp_weighted_u(
        &[Measured::exact(0.0)],
        &[m(1e-310, 1e-312)],
        &mut [0.0],
        &mut [0.0],
    )
    .unwrap();
    close(r.std_dev, 1e-312 / 1e-310);
    let (r, _) = logsumexp_weighted_u(
        &[Measured::exact(0.0); 2],
        &[m(0.0, 0.02), m(1.0, 0.03)],
        &mut [0.0; 2],
        &mut [0.0; 2],
    )
    .unwrap();
    close(r.std_dev, 0.02_f64.hypot(0.03));
    let (r, _) = logsumexp_weighted_u(
        &[Measured::exact(0.0); 2],
        &[m(1.0, 0.01), m(-0.99, 0.01)],
        &mut [0.0; 2],
        &mut [0.0; 2],
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
}

// Given exact or f32 inputs, when propagated, then nominal bits and exactness are preserved.
#[test]
fn exact_inputs_and_f32_values() {
    let values = [2.0_f32, -1.0, 0.0];
    let xs = values.map(|v| Measured::new(v, 0.01).unwrap());
    let r = logsumexp_u(&xs, &mut [0.0; 3]).unwrap();
    assert_eq!(r.value.to_bits(), logsumexp(&values).to_bits());
    let sum: f64 = values.iter().map(|x| f64::from(*x).exp()).sum();
    let expected = values
        .iter()
        .map(|x| (f64::from(*x).exp() / sum * f64::from(0.01_f32)).powi(2))
        .sum::<f64>()
        .sqrt();
    close(f64::from(r.std_dev), expected);
    let weights = [1.0_f32, -0.5, 0.25];
    let ws = weights.map(|v| Measured::new(v, 0.02).unwrap());
    let (r, sign) = logsumexp_weighted_u(&xs, &ws, &mut [0.0; 3], &mut [0.0; 3]).unwrap();
    let plain = logsumexp_weighted(&values, &weights).unwrap();
    assert_eq!(r.value.to_bits(), plain.0.to_bits());
    assert_eq!(sign.to_bits(), plain.1.to_bits());
    let sum: f64 = values
        .iter()
        .zip(weights)
        .map(|(x, w)| f64::from(w) * f64::from(*x).exp())
        .sum();
    let expected = values
        .iter()
        .zip(weights)
        .map(|(x, w)| {
            let d = f64::from(*x).exp() / sum;
            (d * f64::from(w) * f64::from(0.01_f32)).powi(2) + (d * f64::from(0.02_f32)).powi(2)
        })
        .sum::<f64>()
        .sqrt();
    close(f64::from(r.std_dev), expected);
    assert_eq!(
        logsumexp_u(&values.map(Measured::exact), &mut [0.0; 3])
            .unwrap()
            .std_dev,
        0.0
    );
    assert_eq!(
        logsumexp_weighted_u(
            &values.map(Measured::exact),
            &weights.map(Measured::exact),
            &mut [0.0; 3],
            &mut [0.0; 3]
        )
        .unwrap()
        .0
        .std_dev,
        0.0
    );
}

// Given invalid lengths, nonfinite values or zero sums, when propagated, then errors are explicit.
#[test]
fn domain_and_workspace_errors() {
    assert!(logsumexp_u::<f64>(&[], &mut []).is_err());
    assert!(logsumexp_u(&[m(1.0, 0.1)], &mut []).is_err());
    assert!(logsumexp_u(&[Measured::exact(f64::INFINITY)], &mut [0.0]).is_err());
    assert!(logsumexp_u(&[Measured::exact(f64::NAN)], &mut [0.0]).is_err());
    assert!(matches!(
        logsumexp_weighted_u(&[m(0.0, 0.1)], &[], &mut [0.0], &mut []),
        Err(UncertainError::Plain(_))
    ));
    assert!(logsumexp_weighted_u(&[m(0.0, 0.1)], &[m(1.0, 0.1)], &mut [0.0], &mut []).is_err());
    assert!(
        logsumexp_weighted_u(
            &[m(0.0, 0.1)],
            &[Measured::exact(f64::NAN)],
            &mut [0.0],
            &mut [0.0]
        )
        .is_err()
    );
    // The plain call is already nonfinite for an overflowing zero-weight exponential.
    assert!(
        logsumexp_weighted_u(
            &[m(1000.0, 0.1), m(0.0, 0.01)],
            &[Measured::exact(0.0), Measured::exact(1.0)],
            &mut [0.0; 2],
            &mut [0.0; 2]
        )
        .is_err()
    );
    for weights in [[1.0, -1.0], [0.0, 0.0]] {
        assert!(matches!(
            logsumexp_weighted_u(
                &[m(0.0, 0.1); 2],
                &weights.map(Measured::exact),
                &mut [0.0; 2],
                &mut [0.0; 2]
            ),
            Err(UncertainError::Unavailable(_))
        ));
    }
    assert!(
        logsumexp_weighted_u(
            &[Measured::exact(0.0)],
            &[m(1e-310, 1.0)],
            &mut [0.0],
            &mut [0.0]
        )
        .is_err()
    );
}
