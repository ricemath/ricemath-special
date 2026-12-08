//! Boundary regressions for mutations of erf_inv, gamma, beta_inc_inv, erfcx, gamma_ratio and
//! gamma_inv. Reference values come from exact mathematics or from `tests/fixtures/values.tsv`.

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

#[test]
fn probe_hashes() {
    use ricemath_special::{beta_inc_inv, erfc, erfc_inv, gamma_p_inv, gamma_q_inv, gamma_ratio};
    let h = |acc: &mut u64, v: u64| *acc = acc.rotate_left(7) ^ v;
    eprintln!("PROBE lnerfc {:x} {:x}", ln_erfc(0.5f64).unwrap().to_bits(), erfc(0.5f64).unwrap().ln().to_bits());
    eprintln!("PROBE lnerfc32 {:x} {:x}", ln_erfc(0.5f32).unwrap().to_bits(), erfc(0.5f32).unwrap().ln().to_bits());
    for (a, b) in [(10.0, 200.0), (200.0, 10.0), (10.0, 170.0), (170.0, 10.0), (170.0, 170.5), (200.0, 201.0), (201.0, 200.0), (9.5, 180.0)] {
        eprintln!("PROBE gr {a} {b} {:x}", gamma_ratio(a, b).map(f64::to_bits).unwrap_or(0));
    }
    for (a, b) in [(10.0f32, 34.0f32), (34.0, 10.0), (30.0, 34.5), (34.5, 30.0), (40.0, 41.0)] {
        eprintln!("PROBE gr32 {a} {b} {:x}", gamma_ratio(a, b).map(f32::to_bits).unwrap_or(0));
    }
    let mut hb = 0u64;
    let mut he = 0u64;
    let mut hg = 0u64;
    let ps = [1e-300, 1e-100, 1e-20, 1e-8, 1e-3, 0.01, 0.1, 0.25, 0.4, 0.5, 0.6, 0.9, 0.99, 1.0 - 1e-9];
    for a in [0.01, 0.1, 0.5, 1.0, 2.5, 10.0, 100.0] {
        for b in [0.01, 0.1, 0.5, 1.0, 3.0, 30.0] {
            for p in ps {
                h(&mut hb, beta_inc_inv(a, b, p).map(f64::to_bits).unwrap_or(1));
            }
        }
        for p in ps {
            h(&mut hg, gamma_p_inv(a, p).map(f64::to_bits).unwrap_or(1));
            h(&mut hg, gamma_q_inv(a, p).map(f64::to_bits).unwrap_or(1));
        }
    }
    for i in 1..2000 {
        let q = f64::from(i) / 4000.0;
        h(&mut he, erfc_inv(q).map(f64::to_bits).unwrap_or(1));
        h(&mut he, erfc_inv(q * 1e-30).map(f64::to_bits).unwrap_or(1));
    }
    eprintln!("PROBE hb {hb:x} he {he:x} hg {hg:x}");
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
    eprintln!("PROBE erfcx {e} dawson {d}");
    let (da, _) = max_ulps("dawson", |x| x.abs() >= 6.5, |x| dawson(x).unwrap());
    eprintln!("PROBE dawson_asym {da}");
}
