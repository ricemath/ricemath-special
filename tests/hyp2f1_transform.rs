//! Gauss hypergeometric function, stage 2 (confirmed transformations): confirmation of each
//! identity, the full reference set, the spot value at x = -1, the refused limit form and the
//! refused sub-regions listed in the expansion note. Scenarios: `tests/features/hyp2f1_transform.feature`.
use ricemath_special::Error;
use ricemath_special::hyp2f1::{hyp2f1, hyp2f1_regularized};

const DATA: &str = include_str!("data/hyp2f1/hyp2f1_transform.tsv");
const CONFIRM: &str = include_str!("data/hyp2f1/hyp2f1_confirm.tsv");
const NOTE: &str = include_str!("../docs/expansion/gauss-hypergeometric-rs.md");
const SPEC: &str = include_str!("../spec/hyp2f1.yaml");
const TOL: f64 = 1e-13;
const NOT_SUPPORTED: Result<f64, Error> = Err(Error::NoValue {
    reason: "not supported",
});

fn table(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

fn rel(got: f64, want: f64) -> f64 {
    (got - want).abs() / want.abs()
}

fn call(plain: bool, a: [f64; 4]) -> Result<f64, Error> {
    if plain {
        hyp2f1(a[0], a[1], a[2], a[3])
    } else {
        hyp2f1_regularized(a[0], a[1], a[2], a[3])
    }
}

/// The refused sub-regions of the note: R1 and R2 (the same predicates as the note text).
fn sub_region(a: [f64; 4]) -> Option<&'static str> {
    let [a, b, _, x] = a;
    if x >= 0.5 && a * b < 0.0 && a.abs() + b.abs() >= 20.0 {
        Some("R1")
    } else if x <= -0.95 && a > 0.0 && b > 0.0 && a + b >= 20.0 {
        Some("R2")
    } else {
        None
    }
}

#[test]
fn each_transformation_is_confirmed() {
    let rows = table(CONFIRM);
    for name in ["euler", "pfaff_a", "pfaff_b"] {
        let mine: Vec<_> = rows.iter().filter(|r| r[0] == name).collect();
        assert!(mine.len() >= 30, "{name}: {} points", mine.len());
        for r in &mine {
            let n = |i: usize| r[i].parse::<f64>().unwrap();
            // The generator holds mpmath values of both sides of the identity.
            assert!(rel(n(6), n(5)) < 1e-14, "{name} {r:?}");
            // The crate agrees with the mpmath value, or refuses.
            let got = hyp2f1(n(1), n(2), n(3), n(4));
            match got {
                Ok(v) => assert!(rel(v, n(5)) < TOL, "{name} {r:?}: {v:e}"),
                other => assert_eq!(other, NOT_SUPPORTED, "{name} {r:?}"),
            }
        }
        assert!(
            SPEC.contains(name) && SPEC.contains("confirmed with the generator, source not read"),
            "spec lacks {name}"
        );
    }
}

#[test]
fn full_region_agrees_or_is_refused() {
    let rows = table(DATA);
    let (mut agree, mut worst, mut refused) = (0, 0.0_f64, Vec::new());
    let mut points = 0;
    for r in &rows {
        let n = |i: usize| r[i].parse::<f64>().unwrap();
        let a = [n(1), n(2), n(3), n(4)];
        let plain = r[0] == "hyp2f1";
        points += usize::from(plain);
        match call(plain, a) {
            Ok(v) => {
                let e = rel(v, n(5));
                worst = worst.max(e);
                assert!(e <= TOL, "{} {a:?}: {v:e} vs {} (rel {e:e})", r[0], r[5]);
                agree += 1;
            }
            Err(Error::NoValue {
                reason: "not supported",
            }) => refused.push(a),
            Err(e) => panic!("{} {a:?}: {e:?}", r[0]),
        }
    }
    println!(
        "{points} points: {agree} rows within {TOL:e}, {} refused, worst relative error {worst:e}",
        refused.len()
    );
    assert!(points >= 3000, "{points} points");
    assert!(agree > 6000, "{agree} rows agree");
    for a in &refused {
        assert!(
            sub_region(*a).is_some(),
            "refused point {a:?} is in no listed sub-region"
        );
    }
}

#[test]
fn spot_value_at_x_minus_one() {
    let v = hyp2f1(1.0, 2.0, 3.0, -1.0).unwrap();
    assert!(rel(v, 0.613_705_638_880_109_4) < TOL, "{v}");
    let w = hyp2f1(1.0, 1.0, 2.0, -1.0).unwrap();
    assert!(rel(w, core::f64::consts::LN_2) < TOL, "{w}");
    let g = hyp2f1_regularized(1.0, 2.0, 3.0, -1.0).unwrap();
    assert!(rel(g, 0.613_705_638_880_109_4 / 2.0) < TOL, "{g}"); // Gamma(3) = 2
}

#[test]
fn limit_form_is_refused() {
    // c - a - b = 1 is a whole number; the direct series loses all digits at x = 0.9 and only
    // the 1 - x transformation (limit form, no read source) could help.
    let (a, b, c) = (27.5_f64, -25.5, 3.0);
    assert_eq!(c - a - b, 1.0);
    assert_eq!(hyp2f1(a, b, c, 0.9), NOT_SUPPORTED);
    assert_eq!(hyp2f1_regularized(a, b, c, 0.9), NOT_SUPPORTED);
}

#[test]
fn refused_sub_regions_are_listed() {
    for tag in ["R1", "R2"] {
        let line = NOTE
            .lines()
            .find(|l| l.starts_with(&format!("- {tag}:")))
            .unwrap_or_else(|| panic!("note lists no {tag}"));
        assert!(line.contains("Reason:"), "{tag} has no reason");
    }
    assert_eq!(sub_region([28.0, -29.0, 0.5, 0.9]), Some("R1"));
    assert_eq!(sub_region([26.0, 26.0, 0.2, -1.0]), Some("R2"));
    assert_eq!(sub_region([1.0, 2.0, 3.0, -0.5]), None);
}

#[test]
fn outside_the_region_is_refused() {
    assert_eq!(hyp2f1(1.0, 1.0, 2.0, 1.5), NOT_SUPPORTED);
    assert_eq!(hyp2f1(1.0, 1.0, 2.0, -1.5), NOT_SUPPORTED);
}
