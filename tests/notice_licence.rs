//! Checks that NOTICE carries the licence texts of the crates in the compiled packages, and that
//! each copy of NOTICE and of the licence files that a package ships equals the root file.
//! Standard library only. The generator is `tools/third_party_notices.py`; the gate runs its --check.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Given the repository, when the generator runs with --check, then NOTICE is up to date.
#[test]
fn notice_is_up_to_date_with_the_compiled_crates() {
    let output = Command::new("python3")
        .args(["-I", "tools/third_party_notices.py", "--check"])
        .current_dir(root())
        .output()
        .expect("python3 runs");
    assert!(
        output.status.success(),
        "generator --check failed: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// Given NOTICE, when it is read, then it has the marked section with the text of libm under MIT.
#[test]
fn notice_has_the_licence_section_and_libm_is_mit_only() {
    let notice = read("NOTICE");
    assert!(notice.contains("==== Licence texts of the code that compiled packages contain ===="));
    assert!(notice.contains("---- libm 0.2.16 (MIT) ----"));
    let libm_line = notice
        .lines()
        .find(|line| line.starts_with("5. libm"))
        .expect("the first part names libm");
    assert!(libm_line.contains("MIT (") && !libm_line.contains("Apache"));
}

/// Given the Go copy, when it is compared, then it equals the root NOTICE.
#[test]
fn go_copy_of_notice_equals_root() {
    assert_eq!(read("NOTICE"), read("go/NOTICE"));
}

/// Given the wheel build, when pyproject is read, then NOTICE is one of its license files and
/// the copy of NOTICE in python/ is not tracked (python/.gitignore lists it).
#[test]
fn python_wheel_ships_notice_and_ignores_the_copy() {
    assert!(
        read("python/pyproject.toml")
            .contains(r#"license-files = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]"#)
    );
    assert!(
        read("python/.gitignore")
            .lines()
            .any(|line| line.trim() == "/NOTICE")
    );
    let workflow = read(".github/workflows/wheels.yml");
    assert_eq!(workflow.matches("cp NOTICE python/NOTICE").count(), 4);
    assert!(workflow.contains("python -m maturin build"));
    assert!(workflow.contains("python -m maturin sdist"));
}

/// Given the npm package and the C archive, when their build files are read, then each ships NOTICE
/// with the two licence files.
#[test]
fn npm_and_c_archive_ship_the_same_notice() {
    let npm_script = read("wasm/build-npm.sh");
    assert!(npm_script.contains("LICENSE-MIT LICENSE-APACHE NOTICE"));
    let package = read("wasm/js/package.json");
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert!(
            package.contains(&format!("\"{name}\"")),
            "npm files lack {name}"
        );
    }
    let c_release = read(".github/workflows/c-release.yml");
    assert!(c_release.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE"));
}
