//! Boundary regressions for mutations of `erf_inv`, `gamma`, `beta_inc_inv`, `erfcx`, `gamma_ratio`
//! and `gamma_inv`. Reference values come from exact mathematics or from `tests/fixtures/values.tsv`.

use ricemath_special::erfcx::ln_erfc;
use ricemath_special::{dawson, erfcx, gamma, ln_gamma};

/// One oracle row: function name, first argument, oracle value.
type Row = (String, f64, f64);

fn rows() -> Vec<Row> {
    let text = include_str!("fixtures/values.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let cols: Vec<_> = lines.next().unwrap().split('\t').collect();
    let c = |n| cols.iter().position(|x| *x == n).unwrap();
    let mut out = vec![];
    for l in lines {
        let r: Vec<_> = l.split('\t').collect();
        if r[c("error")] != "-" {
            continue;
        }
        let p = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
        out.push((r[c("function")].to_string(), p(r[c("a1")]), p(r[c("o")])));
    }
    out
}

/// Distance in units in the last place between two finite f64 values of one sign.
fn ulps(a: f64, b: f64) -> u64 {
    a.to_bits().abs_diff(b.to_bits())
}

/// Largest distance in ulps between `f` and the oracle over the rows of `name` that `keep` accepts.
fn max_ulps(name: &str, keep: impl Fn(f64) -> bool, f: impl Fn(f64) -> f64) -> (u64, usize) {
    let mut worst = 0;
    let mut n = 0;
    for (fname, x, o) in rows() {
        if fname == name && keep(x) {
            worst = worst.max(ulps(f(x), o));
            n += 1;
        }
    }
    (worst, n)
}

// Given x = +inf, when ln_erfc runs, then the result is the documented NoValue error.
#[test]
fn ln_erfc_of_positive_infinity_is_no_value() {
    assert!(matches!(
        ln_erfc(f64::INFINITY),
        Err(ricemath_special::Error::NoValue { .. })
    ));
    assert!(matches!(
        ln_erfc(f32::INFINITY),
        Err(ricemath_special::Error::NoValue { .. })
    ));
}

// Given x = 1/2, the first argument of the erfcx branch, when ln_erfc runs in f32, then the
// result is ln(erfc(1/2)) rounded to f32 (libm in f64 as reference): the ln_1p(-erf) branch is
// one ulp off there.
#[test]
fn ln_erfc_at_half_uses_erfcx_branch() {
    // The f32 ulp near 0.74 is EPSILON / 2: a correctly rounded value is within EPSILON / 4.
    let reference = libm::log(libm::erfc(0.5));
    let y = f64::from(ln_erfc(0.5_f32).unwrap());
    assert!((y - reference).abs() <= f64::from(f32::EPSILON) / 4.0);
    assert_eq!(ln_erfc(0.5_f64).unwrap().to_bits(), reference.to_bits());
}

// Given x = EPSILON, the first argument that is not tiny, when ln_gamma runs, then it is the
// logarithm of the gamma value: the small-argument expansion is used only below EPSILON.
#[test]
fn ln_gamma_at_epsilon_is_log_of_gamma() {
    let x = f64::EPSILON;
    assert_eq!(
        ln_gamma(x).unwrap().to_bits(),
        gamma(x).unwrap().ln().to_bits()
    );
    let x = f32::EPSILON;
    assert_eq!(
        ln_gamma(x).unwrap().to_bits(),
        gamma(x).unwrap().ln().to_bits()
    );
}

// Given the oracle rows of erfcx on [-1, 1] and of dawson, when the functions run, then each
// value is within a small number of ulps of the oracle: the series stop rules add enough terms.
#[test]
fn series_values_near_the_oracle() {
    let (e, n) = max_ulps("erfcx", |x| x.abs() <= 1.0, |x| erfcx(x).unwrap());
    assert!(n > 0);
    let (d, m) = max_ulps("dawson", |x| x.abs() > 0.0, |x| dawson(x).unwrap());
    assert!(m > 0);
    assert!(e <= 8, "erfcx {e} ulps");
    assert!(d <= 8, "dawson {d} ulps");
}

/// Gamma(a) / Gamma(b) for integers a, b as an f64 product of integers (relative error below
/// 40 f64 roundings, far below one f32 ulp).
fn int_ratio(a: u32, b: u32) -> f64 {
    let (lo, hi) = if a >= b { (b, a) } else { (a, b) };
    let p: f64 = (lo..hi).map(f64::from).product();
    if a >= b { p } else { 1.0 / p }
}

#[test]
fn scratch_gamma_ratio_f32() {
    use ricemath_special::gamma_ratio;
    for a in 1..=40u32 {
        for b in 1..=40u32 {
            let r = int_ratio(a, b);
            if !(r.is_finite() && r < f64::from(f32::MAX) && r > 1e-37) { continue; }
            let y = gamma_ratio(a as f32, b as f32).unwrap();
            let e = (f64::from(y) - r).abs() / (r * f64::from(f32::EPSILON));
            if e > 0.5 { println!("f32 {a} {b} err {e:.3}"); }
        }
    }
    for a in 160..=171u32 {
        for b in [1u32, 2, 9, 10, 11, 20, 160, 165, 168, 169, 170, 171] {
            let r = int_ratio(a, b);
            let y = gamma_ratio(f64::from(a), f64::from(b)).unwrap();
            let e = (y - r).abs() / (r * f64::EPSILON);
            println!("f64 {a} {b} err {e:.3}");
        }
    }
}
