//! Repository test (not in the crate package): the spec and the note of the stage 2 transformations
//! of the Gauss hypergeometric function say what the data shows. Moved out of
//! `tests/hyp2f1_transform.rs` because it reads `spec/` and `docs/`. Scenarios:
//! `tests/features/hyp2f1_transform.feature`.
use ricemath_special::Error;
use ricemath_special::hyp2f1::{hyp2f1, hyp2f1_regularized};

const DATA: &str = include_str!("data/hyp2f1/hyp2f1_transform.tsv");
const CONFIRM: &str = include_str!("data/hyp2f1/hyp2f1_confirm.tsv");
const NOTE: &str = include_str!("../docs/expansion/gauss-hypergeometric-rs.md");
const SPEC: &str = include_str!("../spec/hyp2f1.yaml");
const REFUSED: Result<f64, Error> = Err(Error::NoValue {
    reason: "not supported",
});

struct Row {
    name: &'static str,
    args: [f64; 4],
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

/// The sub-region of the note that holds a refused point.
fn sub_region(a: [f64; 4]) -> &'static str {
    let [a, b, c, x] = a;
    let d = c - a - b;
    let big = a.abs().max(b.abs());
    if (d - d.round()).abs() < 1e-9 {
        "L1"
    } else if x > 0.3 && (d - d.round()).abs() < 0.05 {
        "L2"
    } else if x > 0.3 && big >= 3.0 {
        "R1"
    } else if x <= 0.3 && big >= 10.0 {
        "R2"
    } else {
        "none"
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
        let n = CONFIRM.lines().filter(|l| l.starts_with(word)).count();
        assert!(n >= 30, "{word}: {n} points");
        let line = SPEC.lines().find(|l| {
            l.contains(word) && l.contains("confirmed with the generator, source not read")
        });
        assert!(line.is_some(), "spec has no confirmation line for {word}");
    }
    assert!(NOTE.contains("confirmed with the generator, source not read"));
}

#[test]
fn refused_sub_regions_are_listed() {
    let refused = refused_rows();
    for (id, class) in &refused {
        assert!(
            NOTE.contains(&format!("| {class} |")),
            "{id} is in sub-region {class}, which the note does not list"
        );
    }
    // Each listed sub-region has a reason in its table row.
    for class in ["L1", "L2", "R1", "R2"] {
        let row = NOTE
            .lines()
            .find(|l| l.starts_with(&format!("| {class} |")));
        assert!(
            row.is_some_and(|l| l.split('|').nth(3).is_some_and(|r| r.trim().len() > 20)),
            "{class} has no reason"
        );
    }
}
