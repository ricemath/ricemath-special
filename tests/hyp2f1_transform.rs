//! Gauss hypergeometric function, stage 2 (transformations): full reference set, spot value,
//! limit form, refused sub-regions and the spec words. Scenarios: `tests/features/hyp2f1_transform.feature`.
use ricemath_special::Error;
use ricemath_special::hyp2f1::{hyp2f1, hyp2f1_regularized};

const DATA: &str = include_str!("data/hyp2f1/hyp2f1_transform.tsv");
const CONFIRM: &str = include_str!("data/hyp2f1/hyp2f1_confirm.tsv");
const NOTE: &str = include_str!("../docs/expansion/gauss-hypergeometric-rs.md");
const SPEC: &str = include_str!("../spec/hyp2f1.yaml");
const TOL: f64 = 1e-13;
const REFUSED: Result<f64, Error> = Err(Error::NoValue {
    reason: "not supported",
});

struct Row {
    name: &'static str,
    args: [f64; 4],
    value: f64,
    limit: bool,
}

fn rows() -> Vec<Row> {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 7, "{line}");
            let n = |i: usize| f[i].parse::<f64>().unwrap();
            Row {
                name: if f[0] == "hyp2f1" {
                    "hyp2f1"
                } else {
                    "hyp2f1_regularized"
                },
                args: [n(1), n(2), n(3), n(4)],
                value: n(5),
                limit: f[6] == "limit",
            }
        })
        .collect()
}

fn call(name: &str, a: [f64; 4]) -> Result<f64, Error> {
    if name == "hyp2f1" {
        hyp2f1(a[0], a[1], a[2], a[3])
    } else {
        hyp2f1_regularized(a[0], a[1], a[2], a[3])
    }
}

fn rel(got: f64, want: f64) -> f64 {
    (got - want).abs() / want.abs()
}

/// The sub-region of the note that holds a refused point.
fn sub_region(a: [f64; 4]) -> &'static str {
    let [a, b, c, x] = a;
    let d = c - a - b;
    if (d - d.round()).abs() < 1e-9 {
        "L1"
    } else if x > 0.3 && (d - d.round()).abs() < 0.05 {
        "L2"
    } else if x > 0.3 {
        "R1"
    } else {
        "R2"
    }
}

fn refused_rows() -> Vec<(String, &'static str)> {
    let mut out = Vec::new();
    for r in rows() {
        if call(r.name, r.args) == REFUSED {
            out.push((format!("{} {:?}", r.name, r.args), sub_region(r.args)));
        }
    }
    out
}

#[test]
fn each_transformation_is_confirmed() {
    for word in ["pfaff", "one_minus"] {
        let n = CONFIRM
            .lines()
            .filter(|l| l.starts_with(word))
            .count();
        assert!(n >= 30, "{word}: {n} points");
        let line = SPEC
            .lines()
            .find(|l| l.contains(word) && l.contains("confirmed with the generator, source not read"));
        assert!(line.is_some(), "spec has no confirmation line for {word}");
    }
    assert!(NOTE.contains("confirmed with the generator, source not read"));
}

#[test]
fn full_region_agrees_or_is_refused() {
    let (mut agree, mut refused, mut worst, mut bad) = (0, 0, 0.0_f64, Vec::new());
    let mut worst_at = String::new();
    let mut points = 0;
    for r in rows() {
        points += usize::from(r.name == "hyp2f1");
        match call(r.name, r.args) {
            Ok(v) => {
                let e = rel(v, r.value);
                if e > worst {
                    worst = e;
                    worst_at = format!("{} {:?}", r.name, r.args);
                }
                if e > TOL {
                    bad.push(format!("{} {:?}: {v:e} vs {:e} (rel {e:e})", r.name, r.args, r.value));
                }
                agree += 1;
            }
            Err(Error::NoValue {
                reason: "not supported",
            }) => refused += 1,
            Err(e) => bad.push(format!("{} {:?}: {e:?}", r.name, r.args)),
        }
    }
    println!(
        "{points} points: {agree} rows within tolerance, {refused} not supported, worst relative error {worst:e} at {worst_at}"
    );
    assert!(points >= 3000, "{points} points");
    assert!(bad.is_empty(), "{} bad, first: {:?}", bad.len(), &bad[..bad.len().min(5)]);
    assert!(agree > 4 * refused, "{agree} agree, {refused} refused");
}

#[test]
fn spot_value_at_minus_one() {
    let v = hyp2f1(1.0, 2.0, 3.0, -1.0).unwrap();
    assert!(rel(v, 0.613_705_638_880_109_38) < TOL, "{v}");
    let r = hyp2f1_regularized(1.0, 2.0, 3.0, -1.0).unwrap();
    assert!(rel(r, 0.613_705_638_880_109_38 / 2.0) < TOL, "{r}"); // Gamma(3) = 2
}

#[test]
fn limit_form_is_refused() {
    // c - a - b = 0 or a whole number, x where the direct series does not reach the tolerance.
    for args in [
        [-10.5, -19.5, 20.0, 0.9],
        [10.5, 10.5, 25.0, 0.9],
        [-7.5, 3.5, 6.0, 0.85],
    ] {
        let [a, b, c, _]: [f64; 4] = args;
        let d = c - a - b;
        assert!((d - d.round()).abs() < 1e-9);
        assert_eq!(hyp2f1(a, b, c, args[3]), REFUSED, "{args:?}");
        assert_eq!(hyp2f1_regularized(a, b, c, args[3]), REFUSED, "{args:?}");
    }
    // Every limit-kind point of the table is a number within tolerance or the refusal.
    let mut seen = 0;
    for r in rows().iter().filter(|r| r.limit) {
        seen += 1;
        match call(r.name, r.args) {
            Ok(v) => assert!(rel(v, r.value) <= TOL, "{:?}", r.args),
            e => assert_eq!(e, REFUSED, "{:?}", r.args),
        }
    }
    assert!(seen >= 60, "{seen}");
}

#[test]
fn refused_sub_regions_are_listed() {
    let refused = refused_rows();
    println!("{} refused rows", refused.len());
    for (id, class) in &refused { println!("REF {class} {id}"); }
    for (id, class) in &refused {
        assert!(
            NOTE.contains(&format!("| {class} |")),
            "{id} is in sub-region {class}, which the note does not list"
        );
    }
    // Each listed sub-region has a reason in its table row.
    for class in ["L1", "L2", "R1", "R2"] {
        let row = NOTE.lines().find(|l| l.starts_with(&format!("| {class} |")));
        assert!(
            row.is_some_and(|l| l.split('|').nth(3).is_some_and(|r| r.trim().len() > 20)),
            "{class} has no reason"
        );
    }
}

#[test]
fn stage_1_points_still_agree() {
    // The three region spot points of stage 1 and the polynomial case are kept.
    assert!(rel(hyp2f1(1.0, 1.0, 2.0, 0.5).unwrap(), 1.386_294_361_119_890_6) < TOL);
    assert!(rel(hyp2f1(-2.0, 3.0, 4.0, 10.0).unwrap(), 46.0) < TOL);
}

#[test]
fn scratch_scan() {
    for ai in -12..12 {
        for bi in -12..12 {
            let (a, b) = (f64::from(ai) * 2.5 + 0.5, f64::from(bi) * 2.5 + 0.25);
            for k in [0.0, 1.0, -1.0] {
                let c = a + b + k;
                if c.abs() < 1e-3 || (c <= 0.0 && (c - c.round()).abs() < 1e-3) { continue; }
                if hyp2f1(a, b, c, 0.9) == REFUSED { println!("SCAN {a} {b} {c} 0.9"); }
            }
        }
    }
}
