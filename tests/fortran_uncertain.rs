//! Fortran uncertain calls: builds the C library and the Fortran module, then runs
//! `fortran/test/uncertain.f90` against `tests/data/uncertain_reference.tsv`.
//! The scenarios of that program: plain call resolves, reference table, correlation,
//! bad `std_dev`, `near_limit` and jump. The test is skipped when gfortran is not installed.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn have(tool: &str) -> bool {
    Command::new(tool)
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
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

fn build(scratch: &Path) -> PathBuf {
    let root = root();
    let target = scratch.join("capi-target");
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
            .arg(root.join("Cargo.toml"))
            .env("CARGO_TARGET_DIR", &target),
        "cargo build capi",
    );
    let lib = target.join("release/libricemath_special_capi.a");
    let obj = scratch.join("ricemath_special.o");
    run(
        Command::new("gfortran")
            .args(["-Wall", "-J"])
            .arg(scratch)
            .arg("-c")
            .arg("-o")
            .arg(&obj)
            .arg(root.join("fortran/src/ricemath_special.f90")),
        "gfortran module",
    );
    let exe = scratch.join("uncertain_f");
    run(
        Command::new("gfortran")
            .args(["-Wall", "-I"])
            .arg(scratch)
            .arg("-o")
            .arg(&exe)
            .arg(root.join("fortran/test/uncertain.f90"))
            .arg(&obj)
            .arg(&lib)
            .args(["-lpthread", "-ldl", "-lm"]),
        "gfortran test",
    );
    exe
}

// Given the Fortran module and the C library, when the Fortran program runs, then every
// scenario passes: plain call resolves, reference table, correlation, bad std_dev,
// near_limit and jump unavailable.
#[test]
fn fortran_uncertain_scenarios_pass() {
    if !have("gfortran") {
        eprintln!("gfortran not found: skipped");
        return;
    }
    let scratch = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fortran_uncertain");
    std::fs::create_dir_all(&scratch).expect("scratch directory");
    let exe = build(&scratch);
    let text = run(
        Command::new(exe).arg(root().join("tests/data/uncertain_reference.tsv")),
        "fortran uncertain",
    );
    assert!(text.contains("uncertain: ok"), "{text}");
}

// Given the Fortran user page, when it is read, then the plain call comes first with no word about
// uncertainty, and a later own section has the side-by-side calls, the note and the unchanged sentence.
#[test]
fn fortran_page_orders_plain_before_uncertain() {
    let page = std::fs::read_to_string(root().join("fortran/README.md")).expect("page");
    let plain = page.find("## Call a function").expect("plain section");
    let unc = page
        .find("## Numbers with an uncertainty")
        .expect("uncertainty section");
    assert!(plain < unc);
    assert!(!page[plain..unc].to_lowercase().contains("uncertain"));
    assert!(page[unc..].contains("### How to read the note"));
    assert!(page[unc..].contains("Plain calls do not change"));
    assert!(page[unc..].contains("rm_note_text"));
}

// Given the old Fortran programs, when they compile against the changed module, then they
// compile without a change.
#[test]
fn old_fortran_examples_compile_unchanged() {
    if !have("gfortran") {
        return;
    }
    let scratch = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fortran_old");
    std::fs::create_dir_all(&scratch).expect("scratch directory");
    let root = root();
    let obj = scratch.join("ricemath_special.o");
    run(
        Command::new("gfortran")
            .arg("-J")
            .arg(&scratch)
            .arg("-c")
            .arg("-o")
            .arg(&obj)
            .arg(root.join("fortran/src/ricemath_special.f90")),
        "gfortran module",
    );
    for name in ["errors", "replay"] {
        run(
            Command::new("gfortran")
                .arg("-I")
                .arg(&scratch)
                .arg("-c")
                .arg("-o")
                .arg(scratch.join(format!("{name}.o")))
                .arg(root.join(format!("fortran/test/{name}.f90"))),
            name,
        );
    }
}
