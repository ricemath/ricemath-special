//! Regression proofs for the open findings of the independent verification.
use std::collections::BTreeSet;
use std::path::Path;

fn names() -> BTreeSet<&'static str> {
    include_str!("generated/fresh_points.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('\t').map(|(n, _)| n))
        .filter(|n| *n != "function")
        .collect()
}

#[test]
fn scoped_item_docs_state_units_precision_and_spec() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in names() {
        let mut found = false;
        for entry in std::fs::read_dir(root.join("src")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let text = std::fs::read_to_string(path).unwrap();
            if let Some((before, _)) = text.split_once(&format!("\npub fn {name}<")) {
                let docs = before
                    .lines()
                    .rev()
                    .take_while(|l| l.starts_with("///") || l.starts_with("#["))
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(docs.contains("dimensionless"), "{name}: units");
                assert!(docs.contains("computes in f32"), "{name}: precision");
                assert!(
                    docs.contains("spec/") && docs.contains(".yaml"),
                    "{name}: spec"
                );
                found = true;
            }
        }
        assert!(found, "{name}: missing public item");
    }
    assert_eq!(names().len(), 44);
}

#[test]
fn support_items_have_executable_examples() {
    for (text, item) in [
        (include_str!("../../src/lib.rs"), "pub const VERSION"),
        (include_str!("../../src/float.rs"), "pub trait Float"),
    ] {
        let before = text.split_once(item).unwrap().0;
        let docs = before
            .lines()
            .rev()
            .take_while(|l| l.starts_with("///"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            docs.contains("# Examples") && docs.contains("/// ```"),
            "{item}"
        );
    }
}

#[test]
fn binding_documents_explain_infinite_log_erfc() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in ["c-api", "python", "wasm", "excel", "excel-xll"] {
        let text = std::fs::read_to_string(root.join(format!("docs/{file}.md"))).unwrap();
        assert!(
            text.contains("ln_erfc(+infinity)") && text.contains("NoValue"),
            "{file}"
        );
    }
}

#[test]
fn upstream_inventory_maps_only_existing_scoped_functions() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/sverif/upstream-inventory.tsv"
    ))
    .unwrap();
    let mut unique = BTreeSet::new();
    let mut counts = [0, 0];
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("package"))
    {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 6);
        let index = match (c[0], c[1]) {
            ("mpmath", "1.3.0") => 0,
            ("scipy.special", "1.16.3") => 1,
            _ => panic!("unexpected reference package"),
        };
        counts[index] += 1;
        assert!(unique.insert((c[0], c[2])));
        match c[3] {
            "scoped" => assert!(names().contains(c[4]), "{}", c[4]),
            "neither" => assert_eq!(c[4], "-"),
            "excluded" => assert!(c[5].contains("PLAN.md")),
            _ => panic!("unknown classification"),
        }
        assert_ne!(c[5], "");
    }
    assert_eq!(counts, [367, 363]);
}

#[test]
fn every_finding_has_repair_evidence_or_an_explicit_limit() {
    let text = include_str!("../../docs/sverif/followups.md");
    for id in 1..=9 {
        let row = text
            .lines()
            .find(|l| l.starts_with(&format!("| F{id} ")))
            .unwrap();
        assert!(row.contains("repaired") && row.contains('`'), "F{id}");
    }
    assert!(text.contains("cannot be closed") && text.contains("GATE GREEN"));
}
