//! Plain API compatibility pins. Regenerate explicitly with:
//! `python3 -I tools/oracle/gen_plain_api.py`
//! The tests only read data; regeneration must be reviewed as an API change.
#[path = "support/plain_api.rs"]
mod plain_api;

use std::collections::BTreeMap;
use std::path::Path;

fn pins() -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/plain_api.txt"))
        .expect("generate plain_api.txt with tools/oracle/gen_plain_api.py")
}

#[test]
fn given_plain_signatures_when_compared_then_existing_declarations_stay_pinned() {
    let current = plain_api::signatures(Path::new(env!("CARGO_MANIFEST_DIR")));
    let data = pins();
    let mut count = 0;
    for line in data.lines().filter(|line| line.starts_with("signature\t")) {
        let fields: Vec<_> = line.split('\t').collect();
        let key = fields[1];
        assert_eq!(
            current.get(key).map(String::as_str),
            Some(fields[2]),
            "{key}: signature changed or missing"
        );
        count += 1;
    }
    assert!(count > 100, "signature pins missing");
}

#[test]
fn given_plain_results_when_called_then_both_float_types_keep_their_bits() {
    let data = pins();
    let mut counts = BTreeMap::new();
    for line in data.lines().filter(|line| line.starts_with("bits\t")) {
        let fields: Vec<_> = line.split('\t').collect();
        let name = fields[1];
        let args: Vec<f64> = fields[2]
            .split(',')
            .map(|v| v.parse().expect("input"))
            .collect();
        let y64 = plain_api::evaluate::<f64>(name, &args).unwrap_or_else(|e| panic!("{name}: {e}"));
        let y32 = plain_api::evaluate::<f32>(name, &args).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            format!("{:016x}", y64.to_bits()),
            fields[3],
            "{name}: f64 result changed"
        );
        assert_eq!(
            format!("{:08x}", y32.to_bits()),
            fields[4],
            "{name}: f32 result changed"
        );
        *counts.entry(name).or_insert(0) += 1;
    }
    for (name, _) in plain_api::samples() {
        assert!(
            counts.get(name).is_some_and(|count| *count >= 3),
            "{name}: needs three pinned points"
        );
    }
}

#[test]
fn given_public_functions_when_scope_is_checked_then_each_has_a_decision() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page =
        std::fs::read_to_string(root.join("docs/uncertainty-scope.md")).expect("scope table");
    for key in plain_api::signatures(root)
        .keys()
        .filter(|key| key.starts_with("rust:") || key.starts_with("helper:"))
    {
        let name = key.split_once(':').expect("prefix").1;
        let row = page
            .lines()
            .find(|line| line.starts_with(&format!("| `{name}` |")))
            .unwrap_or_else(|| panic!("{name}: missing uncertainty scope row"));
        assert!(
            row.contains("| In scope |") || row.contains("| Out of scope:"),
            "{name}: no scope decision"
        );
    }
}

// This explicit exporter prints the snapshot for the generator; it never writes a file.
#[test]
#[ignore = "run only through the snapshot generator"]
fn export_plain_snapshot() {
    for (key, signature) in plain_api::signatures(Path::new(env!("CARGO_MANIFEST_DIR"))) {
        println!("signature\t{key}\t{signature}");
    }
    for (name, args) in plain_api::samples() {
        let inputs = args
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let y64 = plain_api::evaluate::<f64>(name, args).unwrap_or_else(|e| panic!("{name}: {e}"));
        let y32 = plain_api::evaluate::<f32>(name, args).unwrap_or_else(|e| panic!("{name}: {e}"));
        println!(
            "bits\t{name}\t{inputs}\t{:016x}\t{:08x}",
            y64.to_bits(),
            y32.to_bits()
        );
    }
}
