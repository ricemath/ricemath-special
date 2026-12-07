//! Probe.
use ricemath_special::*;

fn ulps(a: f64, b: f64) -> u64 { a.to_bits().abs_diff(b.to_bits()) }

fn rows() -> Vec<(String, f64, f64, f64)> {
    let mut lines = include_str!("fixtures/values.tsv").lines().filter(|l| !l.starts_with('#'));
    let cols: Vec<_> = lines.next().unwrap().split('\t').collect();
    let c = |n| cols.iter().position(|x| *x == n).unwrap();
    let mut out = vec![];
    for l in lines {
        let r: Vec<_> = l.split('\t').collect();
        if r[c("error")] != "-" { continue; }
        let p = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
        out.push((r[c("function")].to_string(), p(r[c("a1")]), p(r[c("a2")]), p(r[c("o")])));
    }
    out
}

#[test]
fn probe() {
    let mut mism = 0;
    for i in -1000..=1000 {
        let x = f64::from(i) / 1000.0;
        if erfcx(x).unwrap() != (x * x).exp() * erfc(x).unwrap() { mism += 1; }
    }
    println!("erfcx identity mismatches {mism}");
    let mut m = std::collections::BTreeMap::new();
    for (f, a, b, o) in rows() {
        let (key, y) = match f.as_str() {
            "dawson" => (format!("dawson {}", a.abs() < 6.5), dawson(a).unwrap()),
            "erfcx" => (format!("erfcx {}", a > 1.0), erfcx(a).unwrap()),
            "erf" => ("erf".into(), erf(a).unwrap()),
            "erfc" => ("erfc".into(), erfc(a).unwrap()),
            "beta" => (format!("beta c>=86 {}", a + b >= 86.0 && a+b < 170.0), beta(a, b).unwrap()),
            "ln_beta" => (format!("ln_beta c>=86 {} a>=10 {}", a + b >= 86.0 && a+b < 170.0, a.min(b) >= 10.0), ln_beta(a, b).unwrap()),
            "gamma_p" | "gamma_q" => {
                let reg = if b >= a + 1.0 { "cf" } else if a >= 1.0 { "ps" } else { "small" };
                (format!("{f} {reg}"), if f == "gamma_p" { gamma_p(a, b).unwrap() } else { gamma_q(a, b).unwrap() })
            }
            _ => continue,
        };
        let e = m.entry(key).or_insert((0u64, 0.0, 0.0, 0));
        let u = ulps(y, o);
        e.3 += 1;
        if u > e.0 { *e = (u, a, b, e.3); }
    }
    for (k, v) in m { println!("{k}: max {} at {} {} (n {})", v.0, v.1, v.2, v.3); }
    println!("beta85 {:e} lnb {:e}", beta(85.0, 85.0).unwrap(), ln_beta(85.0, 85.0).unwrap());
    println!("ln_erfc inf {} 0.5 {:e}", erfcx::ln_erfc(f64::INFINITY).unwrap(), erfcx::ln_erfc(0.5).unwrap());
}
