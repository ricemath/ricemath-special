//! COBOL uncertain (-U) calls: builds the C library, compiles `cobol/tests/uncertain.cob` and
//! `cobol/examples/measured.cob` with `GnuCOBOL`, and runs them against
//! `tests/data/uncertain_reference.tsv`. The scenarios of the test program: plain call keeps its
//! bits, reference table, bad `std_dev`, `near_limit` and jump unavailable. The tests are skipped
//! when `cobc` is not installed.

use core::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn have(tool: &str) -> bool {
    tool_present::tool_present(tool, "--version")
}

fn run(cmd: &mut Command, what: &str) -> String {
    let out = cmd.output().unwrap_or_else(|e| panic!("{what}: {e}"));
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{what} failed:\n{text}");
    text
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).expect("scratch directory");
    dir
}

fn capi(dir: &Path) -> PathBuf {
    let target = dir.join("capi-target");
    run(
        Command::new(env!("CARGO"))
            .args([
                "build",
                "--offline",
                "--release",
                "-p",
                "ricemath-special-capi",
            ])
            .arg("--manifest-path")
            .arg(root().join("Cargo.toml"))
            .env("CARGO_TARGET_DIR", &target),
        "cargo build capi",
    );
    target.join("release/libricemath_special_capi.a")
}

fn cobc(src: &str, exe: &Path, lib: &Path) {
    run(
        Command::new("cobc")
            .args(["-x", "-fstatic-call"])
            .arg("-I")
            .arg(root().join("cobol/copy"))
            .arg("-o")
            .arg(exe)
            .arg(root().join(src))
            .arg(lib)
            .args(["-lpthread", "-ldl", "-lm"]),
        src,
    );
}

// Given the COBOL copybooks and the C library, when the test program runs, then every scenario
// passes: plain call keeps its bits, reference table, bad std_dev, near_limit, jump unavailable.
#[test]
fn cobol_uncertain_scenarios_pass() {
    if !have("cobc") {
        eprintln!("cobc not found: skipped");
        return;
    }
    let dir = scratch("cobol_uncertain");
    let lib = capi(&dir);
    let exe = dir.join("uncertain_c");
    cobc("cobol/tests/uncertain.cob", &exe, &lib);
    let text = run(
        Command::new(&exe).arg(root().join("tests/data/uncertain_reference.tsv")),
        "cobol uncertain",
    );
    assert!(text.contains("uncertain: ok"), "{text}");
}

// Given the example program, when it is compiled and run, then it shows a plain and a -U call,
// tests the note, and ends with success.
#[test]
fn cobol_example_program_runs() {
    if !have("cobc") {
        return;
    }
    let dir = scratch("cobol_example");
    let lib = capi(&dir);
    let exe = dir.join("measured_c");
    cobc("cobol/examples/measured.cob", &exe, &lib);
    let text = run(&mut Command::new(&exe), "cobol example");
    assert!(text.contains("plain gamma(2.5)"), "{text}");
    assert!(text.contains("-U    gamma(2.5)"), "{text}");
    assert!(text.contains("note: "), "{text}");
    assert!(text.contains("example: ok"), "{text}");
}

// Given the old COBOL replay program, when it compiles against the unchanged copybooks, then it
// compiles without a change.
#[test]
fn old_cobol_replay_compiles_unchanged() {
    if !have("cobc") || !have("python3") {
        return;
    }
    let dir = scratch("cobol_old");
    let root = root();
    run(
        Command::new("python3")
            .arg("-I")
            .arg(root.join("cobol/tools/gen_dispatch.py"))
            .arg(root.join("capi/include/ricemath_special.h"))
            .arg(&dir),
        "gen_dispatch",
    );
    run(
        Command::new("cobc")
            .args(["-x", "-I"])
            .arg(root.join("cobol/copy"))
            .arg("-I")
            .arg(&dir)
            .arg("-c")
            .arg("-o")
            .arg(dir.join("replay.o"))
            .arg(root.join("cobol/tests/replay.cob")),
        "cobc replay",
    );
}

// Given the COBOL user page, when it is read, then the plain call comes first with no word about
// uncertainty, and a later own section has the side-by-side calls, the note and the unchanged
// sentence.
#[test]
fn cobol_page_orders_plain_before_uncertain() {
    let page = std::fs::read_to_string(root().join("cobol/README.md")).expect("page");
    let plain = page.find("## Call a function").expect("plain section");
    let unc = page
        .find("## Numbers with an uncertainty")
        .expect("uncertainty section");
    assert!(plain < unc);
    assert!(!page[plain..unc].to_lowercase().contains("uncertain"));
    assert!(page[unc..].contains("### How to read the note"));
    assert!(page[unc..].contains("Plain calls do not change"));
    assert!(page[unc..].contains("RM-U-NOTE-TEXT"));
}

// Given the C header with number forms, when the replay shim is generated, then
// every generated C call has a declaration and plain functions stay in dispatch.
#[test]
fn generated_cobol_replay_shim_uses_only_declared_f32_functions() {
    if !have("cc") || !have("python3") {
        return;
    }
    let dir = scratch("cobol_dispatch_forms");
    let root = root();
    run(
        Command::new("python3")
            .arg("-I")
            .arg(root.join("cobol/tools/gen_dispatch.py"))
            .arg(root.join("capi/include/ricemath_special.h"))
            .arg(&dir),
        "gen_dispatch",
    );
    let dispatch = std::fs::read_to_string(dir.join("dispatch.cpy")).expect("dispatch");
    for name in ["gamma", "gamma_ratio", "airy_ai", "bessel_j0"] {
        assert!(dispatch.contains(&format!("WHEN \"{name}\"")), "{name}");
    }
    run(
        Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
            .arg("-I")
            .arg(root.join("capi/include"))
            .arg("-fsyntax-only")
            .arg(dir.join("rmcob_f32.c")),
        "compile generated COBOL shim",
    );
}

// Given an orphan form or an unknown suffix, when dispatch is generated, then
// the name stays visible while forms of an existing plain function are deferred.
#[test]
fn cobol_dispatch_defers_only_forms_with_a_plain_export() {
    if !have("python3") {
        return;
    }
    let dir = scratch("cobol_dispatch_orphans");
    let header = dir.join("forms.h");
    let mut declarations = String::new();
    for (name, input) in [
        ("gamma", "double"),
        ("gamma_ratio", "double"),
        ("gamma_as_ratio", "rm_ratio"),
        ("gamma_i64", "int64_t"),
        ("gamma_ratio_ratio", "rm_ratio"),
        ("orphan_ratio", "rm_ratio"),
        ("orphan_i64", "int64_t"),
        ("gamma_other", "double"),
    ] {
        writeln!(
            declarations,
            "int32_t rm_special_{name}({input} x, double *out, rm_special_error_detail *detail);"
        )
        .expect("write declaration");
    }
    std::fs::write(&header, declarations).expect("synthetic header");
    run(
        Command::new("python3")
            .arg("-I")
            .arg(root().join("cobol/tools/gen_dispatch.py"))
            .arg(&header)
            .arg(&dir),
        "gen_dispatch with orphan forms",
    );
    let dispatch = std::fs::read_to_string(dir.join("dispatch.cpy")).expect("dispatch");
    for name in [
        "gamma",
        "gamma_ratio",
        "orphan_ratio",
        "orphan_i64",
        "gamma_other",
    ] {
        assert!(dispatch.contains(&format!("WHEN \"{name}\"")), "{name}");
    }
    for name in ["gamma_as_ratio", "gamma_i64", "gamma_ratio_ratio"] {
        assert!(!dispatch.contains(&format!("WHEN \"{name}\"")), "{name}");
    }
}
