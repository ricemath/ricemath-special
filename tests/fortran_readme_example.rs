//! The complete Fortran program of fortran/README.md ("## Example") compiles with gfortran against
//! the C library built in target/release, runs, and prints the output block that the page shows.
//! The test runs the two shell command lines of the page as they are written, in a folder where
//! `fortran` and `target` are links to the repository, so the page is what gets tested.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The text between the heading `## Example` and the next `## ` heading.
fn example_section(readme: &str) -> &str {
    let start = readme
        .find("## Example\n")
        .expect("README has no `## Example` section");
    let rest = &readme[start + "## Example\n".len()..];
    let end = rest.find("\n## ").expect("no heading after `## Example`");
    &rest[..end]
}

/// The body of the first fenced block with the given info string inside `section`.
fn fenced(section: &str, info: &str) -> String {
    let open = format!("```{info}\n");
    let start = section
        .find(&open)
        .unwrap_or_else(|| panic!("no ```{info} block in the example"))
        + open.len();
    let rest = &section[start..];
    let end = rest.find("\n```").expect("unclosed fenced block");
    rest[..end].to_string()
}

/// Lines with trailing blanks removed; a trailing empty line does not count.
fn normalized(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().map(|l| l.trim_end().to_string()).collect();
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

fn same_output(actual: &str, expected: &str) -> bool {
    normalized(actual) == normalized(expected)
}

/// A folder where the page's relative paths work: `fortran` and `target` link to the repository.
fn work_folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&dir).expect("create the work folder");
    for name in ["fortran", "target"] {
        let link = dir.join(name);
        let _ = fs::remove_file(&link);
        #[cfg(unix)]
        std::os::unix::fs::symlink(root().join(name), &link).expect("link the repository folder");
    }
    dir
}

/// Writes the program of the page, runs the page's shell lines and returns (success, stdout).
fn run_page(section: &str, dir: &Path) -> (bool, String) {
    let program = fenced(section, "fortran");
    let commands = fenced(section, "sh");
    fs::write(dir.join("example.f90"), format!("{program}\n")).expect("write example.f90");
    let _ = fs::remove_file(dir.join("example"));
    let out = Command::new("sh")
        .arg("-c")
        .arg(&commands)
        .current_dir(dir)
        .output()
        .expect("run the page's shell lines");
    if !out.status.success() {
        eprintln!("stderr:\n{}", String::from_utf8_lossy(&out.stderr));
    }
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn readme_example_compiles_runs_and_prints_its_output() {
    let readme =
        fs::read_to_string(root().join("fortran/README.md")).expect("read fortran/README.md");
    let section = example_section(&readme);
    let expected = fenced(section, "text");
    let dir = work_folder("readme_example_output");
    let (ok, actual) = run_page(section, &dir);
    assert!(
        ok,
        "the example does not compile or stops with a non-zero status"
    );
    assert!(
        same_output(&actual, &expected),
        "the output differs from the output block of the page\nexpected:\n{expected}\nactual:\n{actual}"
    );
}

#[test]
fn a_changed_number_in_the_output_block_fails() {
    let readme =
        fs::read_to_string(root().join("fortran/README.md")).expect("read fortran/README.md");
    let section = example_section(&readme);
    let expected = fenced(section, "text");
    let dir = work_folder("readme_example_changed");
    let (ok, actual) = run_page(section, &dir);
    assert!(
        ok,
        "the example does not compile or stops with a non-zero status"
    );
    let changed = expected.replacen("24.0000000000", "24.0000000001", 1);
    assert_ne!(
        changed, expected,
        "the test must change one number of the output block"
    );
    assert!(
        !same_output(&actual, &changed),
        "a changed number must not match the program output"
    );
    let changed_word = expected.replacen("no_value", "invalid_input", 1);
    assert!(
        !same_output(&actual, &changed_word),
        "a changed error name must not match"
    );
}
