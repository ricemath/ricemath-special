//! The gate check `tools/check_bulk.py` (a function that fits the table and is not in it, a
//! table function with no citation and no listed gap) and the `# References` parts of the
//! rustdoc of the table functions.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// A small tree: one table function `erf`, a spec for it, and the given list.
fn tree(name: &str, extra_fn: &str, read: &str, list: &str) -> PathBuf {
    let dir = root().join("target").join("bulk_gate").join(name);
    let _ = fs::remove_dir_all(&dir);
    for d in ["src", "spec", "docs"] {
        fs::create_dir_all(dir.join(d)).unwrap();
    }
    fs::write(dir.join("src/bulk.rs"), "    one!(erf::erf, \"x\"),\n").unwrap();
    let sig = "pub fn erf<T: Float>(x: T) -> Result<T, Error> {}\n";
    fs::write(dir.join("src/erf.rs"), format!("{sig}{extra_fn}")).unwrap();
    let spec = format!(
        "functions: [erf]\ncitations:\n  - source: \"s\"\n    locator: \"l\"\n    read: {read}\nvalidation:\n"
    );
    fs::write(dir.join("spec/erf.yaml"), spec).unwrap();
    fs::write(dir.join("docs/missing-citations.txt"), list).unwrap();
    dir
}

#[path = "tool_present/mod.rs"]
mod tool_present;

fn run(dir: &Path) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "tools/check_bulk.py", "--root"])
        .arg(dir)
        .current_dir(root())
        .output()
        .expect("python3");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn the_real_tree_passes() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (ok, err) = run(&root());
    assert!(ok, "{err}");
}

#[test]
fn a_fitting_function_that_is_not_in_the_table_is_named() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let extra = "pub fn erfc_new<T: Float>(x: T) -> Result<T, Error> {}\n";
    let (ok, err) = run(&tree("fit", extra, "direct", ""));
    assert!(!ok);
    assert!(err.contains("erfc_new"), "{err}");
    let (ok, _) = run(&tree("fit_ok", "", "direct", ""));
    assert!(ok);
    // A function with a tuple result or three inputs does not fit.
    let other = "pub fn t<T: Float>(x: T) -> Result<(T, T), Error> {}\npub fn u<T: Float>(a: T, b: T, c: T) -> Result<T, Error> {}\n";
    let (ok, err) = run(&tree("fit_other", other, "direct", ""));
    assert!(ok, "{err}");
}

#[test]
fn a_table_function_without_citation_and_not_listed_is_named() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (ok, err) = run(&tree("cite", "", "none", ""));
    assert!(!ok);
    assert!(
        err.contains("erf:") && err.contains("missing-citations"),
        "{err}"
    );
    let (ok, err) = run(&tree("cite_listed", "", "none", "erf # no source read\n"));
    assert!(ok, "{err}");
    // A stale entry (the function has a citation) fails too.
    let (ok, err) = run(&tree("cite_stale", "", "via", "erf\n"));
    assert!(!ok);
    assert!(err.contains("erf"), "{err}");
}

#[test]
fn each_table_function_has_a_references_part_in_its_rustdoc() {
    let table = fs::read_to_string(root().join("src/bulk.rs")).unwrap();
    let mut seen = 0;
    for line in table.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("one!(").or_else(|| t.strip_prefix("two!(")) else {
            continue;
        };
        let (module, rest) = rest.split_once("::").unwrap();
        let name = rest.split(',').next().unwrap();
        let src = fs::read_to_string(root().join(format!("src/{module}.rs"))).unwrap();
        let sig = format!("\npub fn {name}<");
        let at = src.find(&sig).unwrap();
        let before: Vec<&str> = src[..at]
            .lines()
            .rev()
            .take_while(|l| l.starts_with("///") || l.starts_with("#["))
            .collect();
        assert!(
            before.iter().any(|l| l.trim() == "/// # References"),
            "{name}"
        );
        seen += 1;
    }
    assert!(seen >= 40);
    let bulk = fs::read_to_string(root().join("src/bulk.rs")).unwrap();
    assert!(bulk.contains("//! # References"));
    assert!(bulk.contains("[`gamma`](mod@crate::gamma)"));
    assert!(bulk.contains("/// # References"));
}

/// Given docs/bulk-facts.json, when the gate compares it with the code, then the count and the
/// languages equal the code, and a wrong count fails the gate.
#[test]
fn the_facts_file_equals_the_code_and_a_wrong_count_fails() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let run_docs = |dir: &Path| {
        let out = Command::new("python3")
            .args(["-I", "tools/check_bulk.py", "--docs", "--root"])
            .arg(dir)
            .current_dir(root())
            .output()
            .expect("python3");
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let (ok, err) = run_docs(&root());
    assert!(ok, "{err}");
    let dir = root().join("target").join("bulk_gate").join("facts");
    let _ = fs::remove_dir_all(&dir);
    for d in [
        "src",
        "spec",
        "docs/pages",
        "capi/src",
        "python/pyrmathspecial",
        "r/src",
        "matlab/src",
        "go",
        "wasm/js",
        "java/src/main/java/com/ricemath/special",
        "csharp/src",
        "fortran/src",
    ] {
        fs::create_dir_all(dir.join(d)).unwrap();
    }
    for f in [
        "src/bulk.rs",
        "docs/bulk-facts.json",
        "docs/pages/functions.md",
        "docs/missing-citations.txt",
        "capi/src/bulk.rs",
        "python/pyrmathspecial/_bulk.py",
        "r/src/ricemath.c",
        "matlab/src/mex_core.c",
        "go/bulk.go",
        "wasm/js/special.js",
        "java/src/main/java/com/ricemath/special/Native.java",
        "csharp/src/BulkCall.cs",
        "fortran/src/ricemath_special.f90",
    ] {
        fs::copy(root().join(f), dir.join(f)).unwrap();
    }
    for e in fs::read_dir(root().join("spec")).unwrap() {
        let e = e.unwrap().path();
        if e.is_file() {
            fs::copy(&e, dir.join("spec").join(e.file_name().unwrap())).unwrap();
        }
    }
    for m in fs::read_dir(root().join("src")).unwrap() {
        let m = m.unwrap().path();
        if m.is_file() {
            fs::copy(&m, dir.join("src").join(m.file_name().unwrap())).unwrap();
        }
    }
    let (ok, err) = run_docs(&dir);
    assert!(ok, "{err}");
    let facts = fs::read_to_string(dir.join("docs/bulk-facts.json")).unwrap();
    let wrong = facts.replace(
        "\"functions_with_bulk_call\": 47",
        "\"functions_with_bulk_call\": 46",
    );
    assert_ne!(facts, wrong);
    fs::write(dir.join("docs/bulk-facts.json"), wrong).unwrap();
    let (ok, err) = run_docs(&dir);
    assert!(!ok);
    assert!(err.contains("functions_with_bulk_call"), "{err}");
}

/// Given the facts file, when it is read, then each measurement has a function name and a number
/// of rows, and no machine name appears.
#[test]
fn the_facts_file_names_functions_and_rows_and_no_machine() {
    let text = fs::read_to_string(root().join("docs/bulk-facts.json")).unwrap();
    assert!(text.matches("\"function\"").count() >= 8);
    assert_eq!(
        text.matches("\"function\"").count(),
        text.matches("\"rows\"").count()
    );
    assert_eq!(
        text.matches("\"rows\"").count(),
        text.matches("\"ns_per_row\"").count()
    );
    for word in ["machine", "hostname", "host\""] {
        assert!(!text.to_lowercase().contains(word), "{word}");
    }
}

/// Given the gate self-test, when it runs, then a wrong count and a wrong language list fail.
#[test]
fn the_check_self_test_passes() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/check_bulk.py", "--self-test"])
        .current_dir(root())
        .output()
        .expect("python3");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
