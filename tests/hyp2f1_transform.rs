//! Gauss hypergeometric function, stage 2 (confirmed transformations). Scenarios:
//! `tests/features/hyp2f1_transform.feature`.
use ricemath_special::Error;
use ricemath_special::hyp2f1::{hyp2f1, hyp2f1_regularized};

const DATA: &str = include_str!("data/hyp2f1/hyp2f1_transform.tsv");

fn rows() -> Vec<(bool, [f64; 4], f64)> {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let n = |i: usize| f[i].parse::<f64>().unwrap();
            (f[0] == "hyp2f1", [n(1), n(2), n(3), n(4)], n(5))
        })
        .collect()
}

#[test]
fn explore() {
    let mut worst = 0.0f64;
    let mut refused = vec![];
    for (plain, a, want) in rows() {
        let r = if plain { hyp2f1(a[0], a[1], a[2], a[3]) } else { hyp2f1_regularized(a[0], a[1], a[2], a[3]) };
        match r {
            Ok(v) => { let e = (v - want).abs() / want.abs(); if e > worst { worst = e; println!("worst {e:e} {a:?}"); } }
            Err(Error::NoValue { .. }) => refused.push((plain, a)),
            Err(e) => panic!("{e:?}"),
        }
    }
    println!("refused {}", refused.len());
    for (p, a) in refused.iter().filter(|r| r.0).take(60) { println!("R {p} {a:?} cab={}", a[2]-a[0]-a[1]); }
}
