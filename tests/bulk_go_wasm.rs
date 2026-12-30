//! The Go and JavaScript (wasm) bulk calls make one library call for a whole column, and the docs list both.

use std::fs;
use std::path::PathBuf;

fn text(rel: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if rel == "CHANGELOG.md" {
        // A joined file is not in git: the tool makes its text at run time.
        let out = std::process::Command::new("python3")
            .args(["-I", "tools/parts.py", "--show", rel])
            .current_dir(&root)
            .output()
            .unwrap_or_else(|e| panic!("{rel}: {e}"));
        assert!(out.status.success(), "{rel}: tools/parts.py --show failed");
        return String::from_utf8_lossy(&out.stdout).into_owned();
    }
    let path = root.join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The body of the function that starts at `marker`, up to the next line that starts with `}`.
fn body<'a>(source: &'a str, marker: &str) -> &'a str {
    let start = source.find(marker).unwrap_or_else(|| panic!("no {marker}"));
    let rest = &source[start..];
    &rest[..rest.find("\n}\n").expect("end of function")]
}

/// Given a column of any length, when the Go call over the C library runs, then the C library is
/// called one time: one `rm_special_call_batch` in the package, in a helper that `CallArray` calls once, outside a loop.
#[test]
fn go_over_c_makes_one_c_call() {
    let go = text("go/cgo/specialcgo.go");
    assert_eq!(go.matches("rm_special_call_batch(").count(), 1);
    assert_eq!(go.matches("C.batch(").count(), 1);
    let function = body(&go, "func CallArray(");
    let call = function.find("C.batch(").unwrap();
    let before = &function[..call];
    // Every `for` block that opened before the call is closed again: the call is not in a loop.
    assert_eq!(before.matches('{').count(), before.matches('}').count() + 1);
}

/// Given a column of any length, when the wasm bulk call runs, then the JavaScript wrapper has one
/// call of the module export and no loop around it (the node test `wasm/tests/bulk.mjs` counts 1 crossing for 1000 rows).
#[test]
fn wasm_makes_one_boundary_call() {
    let js = text("wasm/js/special.js");
    assert_eq!(js.matches("rm_special_wasm_call_bulk(").count(), 1);
    let start = js.find("    function callArray(").expect("callArray");
    let function = &js[start..start + js[start..].find("\n    }\n").expect("end")];
    assert!(!function.contains("for ("), "no loop over the rows");
    assert!(text("wasm/tests/bulk.mjs").contains("crossings.rm_special_wasm_call_bulk, 1"));
    assert!(text("tools/gate.sh").contains("wasm/tests/bulk.mjs"));
}

/// Given a constant input column, when the Go and JavaScript calls run, then a column of length 1 is
/// used for every row (as in Rust, C and Python), and the status codes are those of the bulk table.
#[test]
fn constant_column_and_status_codes_match_the_table() {
    let go = text("go/bulk.go");
    assert!(go.contains("min(i, len(c)-1)"));
    for (name, code) in [
        ("StatusOK", 0),
        ("StatusInvalidInput", 1),
        ("StatusNoValue", 2),
        ("StatusNoConvergence", 3),
    ] {
        assert!(go.contains(&format!("{name} int32 = {code}")), "{name}");
    }
    let table = text("docs/guide/bulk-data.md");
    assert!(table.contains("A column of length 1 is used for every row."));
    assert!(table.contains("| 3 | no convergence |"));
    let lib = text("wasm/src/lib.rs");
    assert!(lib.contains("bulk::call_batch(id, inputs"));
}

/// Given the docs, when they are read, then the guide has a Go and a JavaScript section, the facts
/// file lists both, and the entry points are named in the README, the changelog and the user pages.
#[test]
fn docs_list_go_and_javascript() {
    let guide = text("docs/guide/bulk-data.md");
    assert!(guide.contains("### Go\n"));
    assert!(guide.contains("### JavaScript\n"));
    let facts = text("docs/bulk-facts.json");
    assert!(facts.contains("\"go\""));
    assert!(facts.contains("\"javascript\""));
    for (file, word) in [
        ("README.md", "CallArray"),
        ("README.md", "callArray"),
        ("CHANGELOG.md", "CallArray"),
        ("CHANGELOG.md", "callArray"),
        ("docs/pages/functions.md", "CallArray"),
        ("docs/pages/functions.md", "callArray"),
        ("docs/go.md", "CallArray"),
        ("docs/wasm.md", "callArray"),
        ("go/README.md", "CallArray"),
        ("wasm/js/README.md", "callArray"),
    ] {
        assert!(text(file).contains(word), "{file}: {word}");
    }
}
