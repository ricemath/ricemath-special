//! Uncertainty forms (`_u`) and `f32` calls of the real-order Bessel functions.
//! Reference: `tests/data/bessel_real/du.tsv` (mpmath `diff`, 60 digits) and the tables of parts 1 and 2.
use ricemath_special::Error;
use ricemath_special::bessel_real::*;
use ricemath_special::uncertain::{Measured, UncertainError};

const DU: &str = include_str!("data/bessel_real/du.tsv");
const IK: &str = include_str!("data/bessel_real/ik.tsv");
type F32 = fn(f32, f32) -> Result<f32, Error>;

/// The `f32` that holds `v` exactly, or None.
fn exact32(v: f64) -> Option<f32> {
    let r: f32 = v.to_string().parse().ok()?;
    (f64::from(r).to_bits() == v.to_bits()).then_some(r)
}

type F = fn(f64, f64) -> Result<f64, Error>;
type U =
    fn(f64, Measured<f64>) -> Result<ricemath_special::uncertain::Uncertain<f64>, UncertainError>;

fn funcs() -> [(F, U); 6] {
    [
        (bessel_j_nu::<f64>, bessel_j_nu_u::<f64>),
        (bessel_y_nu::<f64>, bessel_y_nu_u::<f64>),
        (bessel_i_nu::<f64>, bessel_i_nu_u::<f64>),
        (bessel_k_nu::<f64>, bessel_k_nu_u::<f64>),
        (bessel_i_nu_scaled::<f64>, bessel_i_nu_scaled_u::<f64>),
        (bessel_k_nu_scaled::<f64>, bessel_k_nu_scaled_u::<f64>),
    ]
}

fn du_rows() -> Vec<(f64, f64, Vec<Option<f64>>)> {
    DU.lines()
        .filter(|l| l.starts_with("bessel_"))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (
                c[1].parse().unwrap(),
                c[2].parse().unwrap(),
                c[3..9].iter().map(|s| s.parse().ok()).collect(),
            )
        })
        .collect()
}

#[test]
fn u_forms_agree_with_reference_derivatives() {
    let (mut worst, mut answered) = (0.0_f64, 0);
    for (nu, x, d) in du_rows() {
        for (k, (plain, u)) in funcs().iter().enumerate() {
            let sd = 0.01;
            let Ok(r) = u(nu, Measured::new(x, sd).unwrap()) else {
                continue;
            };
            assert_eq!(
                r.value.to_bits(),
                plain(nu, x).unwrap().to_bits(),
                "{nu} {x} {k}"
            );
            let Some(o) = d[k] else { continue };
            answered += 1;
            let e = (r.std_dev - o.abs() * sd).abs() / (o.abs() * sd).max(1e-300);
            // J and Y near zeros of the derivative lose relative accuracy: also allow 1e-15 absolute
            assert!(
                e < 1e-12 || (r.std_dev - o.abs() * sd).abs() < 1e-15,
                "{nu} {x} {k}: {e}"
            );
            worst = worst.max(e);
        }
    }
    assert!(answered >= 250, "answered {answered}");
    eprintln!("worst relative error of the slope: {worst:e}");
}

#[test]
fn exact_input_gives_zero_deviation() {
    let r = bessel_k_nu_u(2.5_f64, Measured::exact(3.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn new_forms_refuse_invalid_input() {
    for (_, u) in funcs() {
        let m = |x: f64| Measured::new(x, 0.01).unwrap();
        assert!(matches!(
            u(201.0, m(1.0)),
            Err(UncertainError::Plain(Error::InvalidInput { .. }))
        ));
        assert!(matches!(u(-201.0, m(1.0)), Err(UncertainError::Plain(_))));
        assert!(matches!(
            u(0.5, m(-1.0)),
            Err(UncertainError::Plain(Error::InvalidInput { .. }))
        ));
        assert!(matches!(
            u(0.5, m(1.0e5 * 1.0001)),
            Err(UncertainError::Plain(Error::InvalidInput { .. }))
        ));
        assert!(matches!(u(f64::NAN, m(1.0)), Err(UncertainError::Plain(_))));
        // invalid uncertainty
        assert!(Measured::new(1.0_f64, -0.1).is_err());
        assert!(Measured::new(1.0_f64, f64::NAN).is_err());
        // slope needs order -201 or x = 0: "not supported"
        assert!(matches!(
            u(-200.0, m(1.0)),
            Err(UncertainError::Plain(Error::NoValue { .. }))
        ));
        assert!(matches!(
            u(0.5, m(0.0)),
            Err(UncertainError::Plain(Error::NoValue { .. }))
        ));
    }
}

#[test]
fn f32_forms_agree_with_reference() {
    let (mut worst, mut n) = (0.0_f64, 0);
    for l in IK.lines().filter(|l| l.starts_with("bessel_")) {
        let c: Vec<&str> = l.split('\t').collect();
        let (nu, x): (f64, f64) = (c[1].parse().unwrap(), c[2].parse().unwrap());
        let refs: Vec<Option<f64>> = c[3..7].iter().map(|s| s.parse().ok()).collect();
        let f: [F32; 4] = [
            bessel_i_nu,
            bessel_k_nu,
            bessel_i_nu_scaled,
            bessel_k_nu_scaled,
        ];
        for (g, o) in f.iter().zip(refs) {
            let Some(o) = o else { continue };
            if o.abs() > 1e37 || o.abs() < 1e-30 {
                continue;
            }
            // only arguments that f32 holds exactly are compared
            let (Some(nu32), Some(x32)) = (exact32(nu), exact32(x)) else {
                continue;
            };
            let Ok(y) = g(nu32, x32) else {
                continue;
            };
            let e = ((f64::from(y) - o) / o).abs();
            {
                assert!(e < 1e-6, "{nu} {x}: {e}");
                worst = worst.max(e);
                n += 1;
            }
        }
    }
    assert!(n > 200, "{n}");
    eprintln!("f32 worst {worst:e} over {n}");
    let j = bessel_j_nu(0.5_f32, 1.0_f32).unwrap();
    assert!((f64::from(j) - 0.671_396_707_141_803_1).abs() < 1e-6);
    let u = bessel_y_nu_u(0.5_f32, Measured::new(1.0_f32, 0.01).unwrap()).unwrap();
    assert!(u.std_dev > 0.0);
}
