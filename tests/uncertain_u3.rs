//! Replay of the two-input rows of `tests/data/uncertain_reference.tsv` (mpmath derivatives at 60
//! digits) against the `_propagate` forms of beta and `gamma_ratio` functions.

use ricemath_special::beta::{beta, beta_propagate, ln_beta, ln_beta_propagate};
use ricemath_special::gamma_ratio::{
    binomial, binomial_propagate, gamma_ratio, gamma_ratio_propagate, ln_binomial,
    ln_binomial_propagate, ln_pochhammer, ln_pochhammer_propagate, pochhammer,
    pochhammer_propagate,
};
use ricemath_special::uncertain::{Propagated, UncertainError};

type Plain = fn(f64, f64) -> Result<f64, ricemath_special::Error>;
type Prop =
    fn([f64; 2], [f64; 2], Option<[[f64; 2]; 2]>) -> Result<Propagated<f64, 2>, UncertainError>;

fn find(name: &str) -> Option<(Plain, Prop)> {
    Some(match name {
        "beta" => (beta::<f64>, beta_propagate::<f64>),
        "ln_beta" => (ln_beta::<f64>, ln_beta_propagate::<f64>),
        "gamma_ratio" => (gamma_ratio::<f64>, gamma_ratio_propagate::<f64>),
        "pochhammer" => (pochhammer::<f64>, pochhammer_propagate::<f64>),
        "ln_pochhammer" => (ln_pochhammer::<f64>, ln_pochhammer_propagate::<f64>),
        "binomial" => (binomial::<f64>, binomial_propagate::<f64>),
        "ln_binomial" => (ln_binomial::<f64>, ln_binomial_propagate::<f64>),
        _ => return None,
    })
}

fn pair(s: &str) -> Option<(f64, f64)> {
    let (a, b) = s.split_once('|')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

#[test]
fn reference_replay_two_inputs() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/uncertain_reference.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let mut n = 0;
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = l.split('\t').collect();
        let Some((a, b)) = pair(c[1]) else { continue };
        let Some((da, db)) = pair(c[3]) else { continue };
        let value: f64 = c[2].parse().unwrap();
        let base = c[0].trim_end_matches("_propagate").trim_end_matches("_u");
        let Some((plain, prop)) = find(base) else {
            continue;
        };
        let p = prop([a, b], [0.01, 0.02], None).unwrap();
        let tol = |x: f64| 1e-9 * x.abs() + 1e-300;
        assert!((p.output.value - value).abs() <= tol(value), "{l}");
        assert_eq!(p.output.value.to_bits(), plain(a, b).unwrap().to_bits());
        assert!(
            (p.gradient[0] - da).abs() <= tol(da),
            "{l}: {}",
            p.gradient[0]
        );
        assert!(
            (p.gradient[1] - db).abs() <= tol(db),
            "{l}: {}",
            p.gradient[1]
        );
        n += 1;
    }
    assert!(n >= 100, "{n} rows");
}

#[test]
fn propagate_variance_overflow_is_rescaled_or_zero_terms_skipped() {
    // beta(a, b) at (1, 1) has slopes -1 and -1, which keeps the test on the public path.
    let zero_term = beta_propagate([1.0e200_f64, 1.0], [0.0, 1.0], None).unwrap();
    assert_eq!(zero_term.output.std_dev, 1.0);

    let corr = [[1.0, -0.5], [-0.5, 1.0]];
    let rescaled = beta_propagate([1.0, 1.0], [1.0, 1.0], Some(corr)).unwrap();
    assert!((rescaled.output.std_dev - 1.0).abs() < 1.0e-15);

    let ordinary = beta_propagate([1.0, 1.0], [0.1, 0.2], Some(corr)).unwrap();
    assert!((ordinary.output.std_dev - 0.1).abs() < 1.0e-15);
}
