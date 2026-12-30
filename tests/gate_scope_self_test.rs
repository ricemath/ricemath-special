//! Runs the self-test of `tools/gate_scope.py`, which checks the rules that shorten the review gate.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.exists() {
        println!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let output = match Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            println!("skipped: python3 is not available: {error}");
            return;
        }
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "gate_scope self-test failed:\n{stdout}"
    );
    assert!(
        stdout.contains("gate_scope self-test: ok"),
        "unexpected output:\n{stdout}"
    );
}
