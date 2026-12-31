//! Linux check that the shared library carries its short SONAME and that a program linked with
//! the full path of the file records only the short name. The test builds the library itself,
//! because the CI job builds the shared library before running this test.
#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LIB: &str = "libricemath_special_capi.so";
const SONAME: &str = "libricemath_special_capi.so";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn target_dirs() -> Vec<PathBuf> {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => {
            let dir = PathBuf::from(dir);
            vec![if dir.is_absolute() {
                dir
            } else {
                root().join(dir)
            }]
        }
        None => vec![root().join("target")],
    }
}

fn shared_library() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    for dir in target_dirs() {
        let triple = env!("RM_TARGET_TRIPLE");
        candidates.push(dir.join(triple).join("release").join(LIB));
        candidates.push(dir.join("release").join(LIB));
    }
    candidates.push(root().join("release").join(LIB));
    candidates.into_iter().find(|path| path.is_file())
}

fn library_or_skip() -> Option<PathBuf> {
    let library = shared_library();
    if library.is_some() {
        return library;
    }
    let cross_target = env!("RM_TARGET_TRIPLE") != env!("RM_HOST_TRIPLE");
    if cfg!(target_env = "musl") || cross_target {
        use std::io::Write;
        let _ = std::io::stdout().lock().write_all(
            b"soname: shared C library is unavailable for this musl or emulated target; skipped\n",
        );
        None
    } else {
        assert!(
            library.is_some(),
            "missing shared C library in the configured target directory or release/"
        );
        library
    }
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
    let Some(lib) = library_or_skip() else { return };
    let sonames = dynamic_values(&lib, "SONAME");
    assert_eq!(sonames, vec![SONAME.to_string()]);
}

#[test]
fn program_records_only_short_name_of_library() {
    let Some(lib) = library_or_skip() else { return };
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
