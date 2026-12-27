//! Linux check that the shared library carries its short SONAME and that a program linked with
//! the full path of the file records only the short name. The test builds the library itself,
//! because `cargo test` alone does not build the shared library.
#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LIB: &str = "libricemath_special_capi.so";
const SONAME: &str = "libricemath_special_capi.so";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => {
            let dir = PathBuf::from(dir);
            if dir.is_absolute() {
                dir
            } else {
                root().join(dir)
            }
        }
        None => root().join("target"),
    }
}

fn build_library() {
    let cargo = env!("CARGO");
    let built = Command::new(cargo)
        .args(["build", "--offline", "-p", env!("CARGO_PKG_NAME")])
        .current_dir(root())
        .status()
        .is_ok_and(|status| status.success());
    assert!(built, "cargo build of the shared library failed");
}

/// Returns the dynamic-section entries of `file` whose tag matches `tag`, e.g. "NEEDED".
fn dynamic_values(file: &Path, tag: &str) -> Vec<String> {
    // A missing readelf yields no entries, so the caller's assertion fails with the expected value.
    let Ok(out) = Command::new("readelf").arg("-d").arg(file).output() else {
        return Vec::new();
    };
    assert!(
        out.status.success(),
        "readelf -d failed on {}",
        file.display()
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|line| line.contains(&format!("({tag})")))
        .filter_map(|line| {
            let start = line.find('[')? + 1;
            let end = line.rfind(']')?;
            Some(line[start..end].to_string())
        })
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    build_library();
    let lib = target_dir().join("debug").join(LIB);
    assert!(lib.exists(), "missing {}", lib.display());
    let sonames = dynamic_values(&lib, "SONAME");
    assert_eq!(sonames, vec![SONAME.to_string()]);
}

#[test]
fn program_records_only_short_name_of_library() {
    build_library();
    let lib = target_dir().join("debug").join(LIB);
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-link");
    fs::create_dir_all(&work).expect("temp folder");
    let source = work.join("main.c");
    fs::write(&source, "int main(void) { return 0; }\n").expect("write source");
    let program = work.join("linked");
    // The program uses no symbol of the library, so keep the library in NEEDED.
    let status = Command::new("cc")
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&program)
        .status()
        .expect("cc runs");
    assert!(status.success(), "linking with the full path failed");
    let needed = dynamic_values(&program, "NEEDED");
    assert!(needed.contains(&SONAME.to_string()), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED holds a path: {needed:?}"
    );
}
