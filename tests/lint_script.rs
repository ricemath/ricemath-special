//! `tools/lint.sh`: language selection, exit code and missing tools, with a temporary git repository and
//! a PATH of fake linters (no real tool is needed).
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run(dir: &Path, cmd: &str, args: &[&str], path: &str, home: &Path) -> Output {
    Command::new(cmd)
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", home)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap()
}

fn fake(bin: &Path, name: &str, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    let file = bin.join(name);
    write(&file, &format!("#!/bin/sh\n{body}\n"));
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn lint_script_selects_reports_and_requires_tools() {
    let script = root().join("tools/lint.sh");
    if !script.is_file() {
        assert!(
            !root().join("tools").is_dir(),
            "tools/ exists but tools/lint.sh is absent"
        );
        eprintln!("lint_script: no tools/ folder (unpacked crate); skipped");
        return;
    }
    let tmp = std::env::temp_dir().join(format!("lint_script_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let repo = tmp.join("repo");
    let bin = tmp.join("bin");
    let home = tmp.join("home");
    for d in [&repo, &bin, &home] {
        fs::create_dir_all(d).unwrap();
    }
    write(
        &repo.join("tools/lint.sh"),
        &fs::read_to_string(&script).unwrap(),
    );
    write(&repo.join("perl/lib/A.pm"), "1;\n");
    write(&repo.join("matlab/a.m"), "x = 1;\n");
    // Fake linters: they fail when the file `fail` exists in the repository.
    for tool in ["perlcritic", "podchecker", "mh_lint", "mh_style"] {
        fake(&bin, tool, "[ ! -e fail ]");
    }
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let git = |args: &[&str]| {
        let o = run(&repo, "git", args, &path, &home);
        assert!(
            o.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
    };
    git(&["init", "-q"]);
    git(&["config", "user.email", "t@example.invalid"]);
    git(&["config", "user.name", "t"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "start"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let lint = |args: &[&str]| {
        let mut a = vec!["tools/lint.sh"];
        a.extend_from_slice(args);
        let o = run(&repo, "sh", &a, &path, &home);
        (
            o.status.code().unwrap(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            ),
        )
    };

    // A clean branch names no language.
    let (code, out) = lint(&[]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("is done"), "{out}");

    // A new file that is not in git: only its language.
    write(&repo.join("perl/lib/B.pm"), "1;\n");
    let (code, out) = lint(&[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("lint: perl is done") && !out.contains("matlab"),
        "{out}"
    );

    // A finding: exit 1 and the language is named.
    write(&repo.join("fail"), "");
    let (code, out) = lint(&[]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("lint: perl has findings"), "{out}");
    fs::remove_file(repo.join("fail")).unwrap();

    // A missing tool is an error, not a skip.
    fs::remove_file(bin.join("mh_lint")).unwrap();
    let (code, out) = lint(&["matlab"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("mh_lint is not installed") && out.contains("lint: matlab has findings"),
        "{out}"
    );
    let _ = fs::remove_dir_all(&tmp);
}
