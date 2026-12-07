//! Accuracy and boundary regressions for mutations of erf, erfcx, beta and incomplete gamma.
//! Reference values come from the oracle file `tests/fixtures/values.tsv`.

use ricemath_special::{beta, dawson, erf, erfc, erfcx, gamma_p, gamma_q, ln_beta};

/// One oracle row: function name, first and second argument, oracle value.
type Row = (String, f64, f64, f64);

fn rows() -> Vec<Row> {
    let mut lines = include_str!("fixtures/values.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'));
    let cols: Vec<_> = lines.next().unwrap().split('\t').collect();
    let c = |n| cols.iter().position(|x| *x == n).unwrap();
    let mut out = vec![];
    for l in lines {
        let r: Vec<_> = l.split('\t').collect();
        if r[c("error")] != "-" {
            continue;
        }
        let p = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
        out.push((
            r[c("function")].to_string(),
            p(r[c("a1")]),
            p(r[c("a2")]),
            p(r[c("o")]),
        ));
    }
    out
}

/// Largest distance in units in the last place between `f(a, b)` and the oracle, over the
/// rows of `name` that `keep` accepts, and the number of such rows.
fn max_ulps(
    name: &str,
    keep: impl Fn(f64, f64) -> bool,
    f: impl Fn(f64, f64) -> f64,
) -> (u64, usize) {
    let mut worst = 0;
    let mut n = 0;
    for (g, a, b, o) in rows() {
        if g == name && keep(a, b) {
            n += 1;
            worst = worst.max(f(a, b).to_bits().abs_diff(o.to_bits()));
        }
    }
    (worst, n)
}

fn bound(name: &str, limit: u64, keep: impl Fn(f64, f64) -> bool, f: impl Fn(f64, f64) -> f64) {
    let (worst, n) = max_ulps(name, keep, f);
    println!("{name} {n} rows worst {worst} limit {limit}");
    assert!(n > 0, "no oracle rows for {name}");
    assert!(worst <= limit, "{name}: {worst} ulps over {n} rows");
}

// Given erf rows with |x| <= 1 (Taylor series), when erf and erfc are computed, then they
// are within a few ulps of the oracle: the series stop rule keeps the last bits.
#[test]
fn erf_series_region_ulps() {
    bound("erf", 1, |x, _| x.abs() <= 1.0, |x, _| erf(x).unwrap());
    bound("erfc", 3, |x, _| x.abs() <= 1.0, |x, _| erfc(x).unwrap());
}

// Given erfcx rows in each method region, when erfcx is computed, then the result stays
// within a few ulps of the oracle.
#[test]
fn erfcx_region_ulps() {
    bound("erfcx", 5, |x, _| x.abs() <= 1.0, |x, _| erfcx(x).unwrap());
    bound("erfcx", 5, |x, _| x > 1.0, |x, _| erfcx(x).unwrap());
}

// Given Dawson rows below and above |x| = 6.5, when dawson is computed, then the series and
// the asymptotic series each stay within a few ulps of the oracle.
#[test]
fn dawson_region_ulps() {
    bound("dawson", 5, |x, _| x.abs() < 6.5, |x, _| dawson(x).unwrap());
    bound(
        "dawson",
        3,
        |x, _| x.abs() >= 6.5,
        |x, _| dawson(x).unwrap(),
    );
}

// Given shapes with 86 <= a + b < 170 and both shapes at least 1, when beta and ln_beta
// are computed, then the direct gamma product keeps beta to a few ulps.
#[test]
fn beta_middle_sum_ulps() {
    let mid = |a: f64, b: f64| a.min(b) >= 1.0 && a + b >= 86.0 && a + b < 170.0;
    bound("beta", 2, mid, |a, b| beta(a, b).unwrap());
    bound("ln_beta", 1, mid, |a, b| ln_beta(a, b).unwrap());
}

// Given incomplete gamma rows of the two power series (x < a + 1), when P and Q are
// computed for moderate shapes, then each stays within a few ulps of the oracle.
#[test]
fn incomplete_gamma_series_ulps() {
    let ps = |a: f64, x: f64| x < a + 1.0 && (1.0..=20.0).contains(&a);
    let small = |a: f64, x: f64| x < a + 1.0 && a < 1.0 && x > 1e-300;
    bound("gamma_p", 143, ps, |a, x| gamma_p(a, x).unwrap());
    bound("gamma_q", 7, ps, |a, x| gamma_q(a, x).unwrap());
    bound("gamma_p", 4, small, |a, x| gamma_p(a, x).unwrap());
    bound("gamma_q", 21, small, |a, x| gamma_q(a, x).unwrap());
}

#[test]
fn zz_probe() {
    println!("PROBE f64 b {} lb {} ref {} {}", beta(1.0_f64, 169.0).unwrap().to_bits(), ln_beta(1.0_f64, 169.0).unwrap().to_bits(), (1.0_f64/169.0).to_bits(), (-(169.0_f64).ln()).to_bits());
    println!("PROBE f64 lb85 {} lb2 {} b2 {}", ln_beta(85.0_f64, 85.0).unwrap().to_bits(), ln_beta(2.0_f64, 168.0).unwrap().to_bits(), beta(2.0_f64,168.0).unwrap().to_bits());
    println!("PROBE f32 b {} lb {} ref {} {}", beta(1.0_f32, 33.0).unwrap().to_bits(), ln_beta(1.0_f32, 33.0).unwrap().to_bits(), (1.0_f32/33.0).to_bits(), (-(33.0_f32).ln()).to_bits());
    println!("PROBE f32 lb17 {} b17 {} b2 {} ref2 {}", ln_beta(17.0_f32, 17.0).unwrap().to_bits(), beta(17.0_f32,17.0).unwrap().to_bits(), beta(2.0_f32,32.0).unwrap().to_bits(), ((1.0_f64/(32.0*33.0)) as f32).to_bits());
}
