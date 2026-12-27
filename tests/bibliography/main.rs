//! Tests of `tools/bibliography.py --check` on a small sample tree (each failure of the check).
//! Each test copies a valid sample to a new folder, changes one thing and runs the tool.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../tool_present/mod.rs"]
mod tool_present;

const WORKS: &str = "[ab1964]\nkind = \"book\"\nauthors = [\"Abramowitz, M.\"]\ntitle = \"Handbook\"\nyear = 1964\nchecked = \"no\"\n";
const FUNCS: &str = "[\"foo\"]\nkind = \"textbook\"\nmethod = \"docs/methods/a.md#foo\"\nrefs = [ { work = \"ab1964\", locator = \"p. 1\", read = \"direct\", role = \"formula\" } ]\n\n[\"bar\"]\nkind = \"same-as\"\nof = \"foo\"\n";
const METHODS: &str = "# Methods\n\n## foo\n\nCalculates foo.\n";

fn run(root: &Path, flag: &str) -> (bool, String) {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .args([
            "-I",
            tool.to_str().unwrap(),
            flag,
            "--root",
            root.to_str().unwrap(),
        ])
        .output()
        .expect("python3 runs");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A valid sample: two public functions, one entry each, no gap, generated files written.
/// `None` (a skip) in the unpacked crates.io package: it has no `tools/` folder and no python3 on PATH.
fn sample(name: &str) -> Option<PathBuf> {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    if !tool.exists() || !tool_present::tool_present("python3", "--version") {
        return None;
    }
    let root = std::env::temp_dir().join(format!("ricemath_bib_{}_{}", std::process::id(), name));
    let _ = fs::remove_dir_all(&root);
    write(&root, "src/a.rs", "pub fn foo() {}\npub fn bar() {}\n");
    write(&root, "docs/bibliography/works.toml", WORKS);
    write(&root, "docs/bibliography/functions.toml", FUNCS);
    write(&root, "docs/bibliography/first-gaps.txt", "");
    write(&root, "docs/missing-citations.txt", "");
    write(&root, "docs/methods/a.md", METHODS);
    let (ok, text) = run(&root, "--write");
    assert!(ok, "{text}");
    let (ok, text) = run(&root, "--check");
    assert!(ok, "the sample must pass: {text}");
    Some(root)
}

fn must_fail(root: &Path, needle: &str) {
    let (ok, text) = run(root, "--check");
    assert!(!ok, "the check must fail: {text}");
    assert!(text.contains(needle), "expected {needle:?} in: {text}");
}

#[test]
fn new_public_function_without_entry_fails() {
<<<<<<< HEAD
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = sample("noentry");
=======
    let Some(root) = sample("noentry") else {
        return;
    };
>>>>>>> 18b40c39b2296cb0cf473bd29dae7e92148c853b
    write(
        &root,
        "src/a.rs",
        "pub fn foo() {}\npub fn bar() {}\npub fn baz() {}\n",
    );
    must_fail(&root, "baz: public function with no entry");
}

#[test]
fn complete_function_in_gap_list_fails() {
<<<<<<< HEAD
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = sample("complete_gap");
=======
    let Some(root) = sample("complete_gap") else {
        return;
    };
>>>>>>> 18b40c39b2296cb0cf473bd29dae7e92148c853b
    write(&root, "docs/missing-citations.txt", "foo\tno reason\n");
    write(&root, "docs/bibliography/first-gaps.txt", "foo\n");
    must_fail(&root, "foo: complete, so remove it");
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
<<<<<<< HEAD
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = sample("gap_first");
=======
    let Some(root) = sample("gap_first") else {
        return;
    };
>>>>>>> 18b40c39b2296cb0cf473bd29dae7e92148c853b
    write(
        &root,
        "src/a.rs",
        "pub fn foo() {}\npub fn bar() {}\npub fn baz() {}\n",
    );
    write(&root, "docs/missing-citations.txt", "baz\tnext part\n");
    must_fail(&root, "baz: not in docs/bibliography/first-gaps.txt");
}

#[test]
fn name_that_is_not_in_src_fails() {
<<<<<<< HEAD
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = sample("gone");
=======
    let Some(root) = sample("gone") else { return };
>>>>>>> 18b40c39b2296cb0cf473bd29dae7e92148c853b
    write(&root, "docs/missing-citations.txt", "ghost\tnext part\n");
    write(&root, "docs/bibliography/first-gaps.txt", "ghost\n");
    must_fail(&root, "ghost: gap name that does not exist in src/");
}

#[test]
fn ref_with_unknown_work_fails() {
<<<<<<< HEAD
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = sample("nowork");
=======
    let Some(root) = sample("nowork") else { return };
>>>>>>> 18b40c39b2296cb0cf473bd29dae7e92148c853b
    write(
        &root,
        "docs/bibliography/functions.toml",
        &FUNCS.replace("work = \"ab1964\"", "work = \"nobody\""),
    );
    must_fail(&root, "ref names work 'nobody'");
}

#[test]
fn missing_via_and_missing_heading_fail() {
<<<<<<< HEAD
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = sample("via");
=======
    let Some(root) = sample("via") else { return };
>>>>>>> 18b40c39b2296cb0cf473bd29dae7e92148c853b
    write(
        &root,
        "docs/bibliography/functions.toml",
        &FUNCS.replace("read = \"direct\"", "read = \"via\""),
    );
    must_fail(&root, "`via` must be the key of a work");
    let Some(root) = sample("heading") else {
        return;
    };
    write(&root, "docs/methods/a.md", "# Methods\n");
    must_fail(&root, "foo: heading missing");
}

#[test]
fn direct_ref_without_locator_fails() {
<<<<<<< HEAD
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = sample("locator");
=======
    let Some(root) = sample("locator") else {
        return;
    };
>>>>>>> 18b40c39b2296cb0cf473bd29dae7e92148c853b
    write(
        &root,
        "docs/bibliography/functions.toml",
        &FUNCS.replace("locator = \"p. 1\"", "locator = \"missing\""),
    );
    must_fail(&root, "needs a locator");
}

#[test]
fn written_file_that_differs_fails_and_write_repairs_it() {
<<<<<<< HEAD
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = sample("differs");
=======
    let Some(root) = sample("differs") else {
        return;
    };
>>>>>>> 18b40c39b2296cb0cf473bd29dae7e92148c853b
    write(&root, "docs/bibliography/works.bib", "edited by hand\n");
    must_fail(&root, "works.bib: differs from what --write gives");
    let (ok, text) = run(&root, "--write");
    assert!(ok, "{text}");
    let (ok, text) = run(&root, "--check");
    assert!(ok, "{text}");
}
