//! Published COBOL CALL forms and replay of character and bulk reference data.

use std::path::Path;
use std::process::Command;

const FUNCTIONS: &[&str] = &[
    "bulk_stats_merge",
    "call_batch",
    "dirichlet_character_info",
    "dirichlet_character_value",
    "function_arity",
    "function_count",
    "function_id",
    "function_name",
    "summary_init",
    "summary_merge",
    "summary_values_get",
];

fn in_repo() -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if root.join("cobol").is_dir() && root.join("tools").is_dir() {
        true
    } else {
        eprintln!("COBOL tests skipped: language folder absent from package");
        false
    }
}

// Given the COBOL page and gaps, when each added API is checked, then it has
// its own CALL section and no longer appears in the gap list.
#[test]
fn published_calls_have_no_language_gap() {
    if !in_repo() {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("cobol/README.md")).unwrap();
    let gaps = std::fs::read_to_string(root.join("tools/language_gaps/cobol.txt")).unwrap();
    for name in FUNCTIONS {
        assert!(page.contains(&format!("### `{name}`")), "{name}");
        assert!(
            page.contains(&format!("CALL \"rm_special_{name}\"")),
            "{name}"
        );
        assert!(!gaps.split_whitespace().any(|gap| gap == *name), "{name}");
    }
}

// Given the C library and generated data, when the language replay runs,
// then character values, batch results, metadata and summary merges pass.
#[test]
fn cobol_replays_characters_metadata_batches_and_merges() {
    if !in_repo() {
        return;
    }
    let output = Command::new("bash")
        .arg("cobol/tests/run_metadata_bulk.sh")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("COBOL replay script");
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("metadata_bulk: ok"));
}
