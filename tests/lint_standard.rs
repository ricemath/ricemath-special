//! Regression coverage for the lint standard and its rejection cases.

use std::process::Command;

#[test]
fn lint_standard_accepts_repository_and_rejects_mutations() {
    // Given the repository, when the isolated checker exercises its mutation cases,
    // then the original passes and forbidden attributes, weakened lints and stale counts fail.
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 must run the lint standard checker");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: ok"));
}
