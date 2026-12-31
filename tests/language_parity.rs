//! Given language gap files, the checker preserves independent edits and refuses new gaps.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const HEAD: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Option<Self> {
        let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
        assert!(tool.is_file() || !Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
        if !tool.is_file() {
            return None;
        }
        let root = std::env::temp_dir().join(format!("rm_language_{name}_{}", std::process::id()));
        fs::create_dir_all(root.join("tools")).unwrap();
        fs::copy(tool, root.join("tools/check_language_functions.py")).unwrap();
        let tree = Self(root);
        tree.write(
            "capi/include/special.h",
            "double rm_special_alpha(void);\ndouble rm_special_beta(void);\n",
        );
        tree.write("python/functions.py", "alpha\n");
        tree.write("go/functions.go", "alpha\n");
        Some(tree)
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap()
    }

    fn run(&self, args: &[&str]) -> (bool, String) {
        let out = Command::new("python3")
            .arg("-I")
            .arg(self.0.join("tools/check_language_functions.py"))
            .args(args)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned(),
        )
    }

    fn git(&self, args: &[&str]) -> Output {
        Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .unwrap()
    }

    fn git_ok(&self, args: &[&str]) {
        let out = self.git(args);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn shared_function_gets_two_sorted_files() {
    // Given two languages without beta, when initialized, then each has its own sorted list.
    let Some(tree) = Tree::new("two") else { return };
    assert!(tree.run(&["--write"]).0);
    for language in ["go", "python"] {
        assert_eq!(
            tree.read(&format!("tools/language_gaps/{language}.txt")),
            format!("{HEAD}beta\n")
        );
    }
    assert_eq!(
        fs::read_dir(tree.0.join("tools/language_gaps"))
            .unwrap()
            .count(),
        2
    );
    assert!(tree.run(&[]).0);
}

#[test]
fn completed_function_changes_only_its_language_file() {
    // Given a completed function, when checked and written, then only that language loses its gap.
    let Some(tree) = Tree::new("complete") else {
        return;
    };
    assert!(tree.run(&["--write"]).0);
    let other = "# keep these bytes\nbeta\n";
    tree.write("tools/language_gaps/go.txt", other);
    tree.write("python/functions.py", "alpha beta\n");
    let (ok, text) = tree.run(&[]);
    assert!(
        !ok && text.contains("python: beta is there: run --write"),
        "{text}"
    );
    assert!(tree.run(&["--write"]).0);
    assert!(!tree.0.join("tools/language_gaps/python.txt").exists());
    assert_eq!(tree.read("tools/language_gaps/go.txt"), other);
    // A removed file must stay absent on later writes, even if its implementation disappears.
    tree.write("python/functions.py", "alpha\n");
    let (ok, text) = tree.run(&["--write"]);
    assert!(!ok && text.contains("python: beta is absent"), "{text}");
    assert!(!tree.0.join("tools/language_gaps/python.txt").exists());
}

#[test]
fn write_never_adds_a_gap_and_preserves_unchanged_bytes() {
    // Given an existing register, when a new function is absent, then writing reports it without adding it.
    let Some(tree) = Tree::new("shorter") else {
        return;
    };
    assert!(tree.run(&["--write"]).0);
    let before = tree.read("tools/language_gaps/python.txt");
    let modified = fs::metadata(tree.0.join("tools/language_gaps/python.txt"))
        .unwrap()
        .modified()
        .unwrap();
    tree.write("capi/include/special.h", "double rm_special_alpha(void);\ndouble rm_special_beta(void);\ndouble rm_special_delta(void);\n");
    let (ok, text) = tree.run(&["--write"]);
    assert!(
        !ok && text.contains("python: delta is absent") && text.contains("go: delta is absent"),
        "{text}"
    );
    assert_eq!(tree.read("tools/language_gaps/python.txt"), before);
    assert_eq!(
        fs::metadata(tree.0.join("tools/language_gaps/python.txt"))
            .unwrap()
            .modified()
            .unwrap(),
        modified
    );
}

#[test]
fn wrong_names_and_legacy_list_are_errors() {
    // Given an invalid file name or the old register, when read or written, then migration guidance is reported.
    let Some(tree) = Tree::new("invalid") else {
        return;
    };
    tree.write("tools/language_gaps/unknown.txt", "beta\n");
    for args in [&[][..], &["--write"][..]] {
        let (ok, text) = tree.run(args);
        assert!(!ok && text.contains("unknown.txt"), "{text}");
    }
    fs::remove_file(tree.0.join("tools/language_gaps/unknown.txt")).unwrap();
    tree.write("tools/language_gaps.txt", "beta: go python\n");
    for args in [&[][..], &["--write"][..]] {
        let (ok, text) = tree.run(args);
        assert!(
            !ok && text.contains("tools/language_gaps.txt")
                && text.contains("git rm")
                && text.contains("python3 -I tools/check_language_functions.py --write"),
            "{text}"
        );
    }
}

#[test]
fn exception_checks_remain_strict() {
    // Given a vague or unused exception, when checked, then the original diagnostic is kept.
    let Some(tree) = Tree::new("exceptions") else {
        return;
    };
    tree.write(
        "docs/language-coverage.md",
        "| go | beta | later |\n| python | alpha | unsupported representation |\n",
    );
    let (ok, text) = tree.run(&["--write"]);
    assert!(
        !ok && text.contains("go: beta: this is no reason: later")
            && text.contains("python: alpha: the exception is not necessary"),
        "{text}"
    );
}

#[test]
fn independent_language_completions_merge_without_conflict() {
    // Given two independent language completions, when git merges them, then both removals survive.
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let Some(tree) = Tree::new("merge") else {
        return;
    };
    assert!(tree.run(&["--write"]).0);
    tree.git_ok(&["init", "-q"]);
    tree.git_ok(&["add", "."]);
    tree.git_ok(&["commit", "-qm", "initial"]);
    tree.git_ok(&["checkout", "-qb", "first"]);
    tree.write("python/functions.py", "alpha beta\n");
    assert!(tree.run(&["--write"]).0);
    tree.git_ok(&["add", "."]);
    tree.git_ok(&["commit", "-qm", "complete python"]);
    tree.git_ok(&["checkout", "-qb", "second", "HEAD~1"]);
    tree.write("go/functions.go", "alpha beta\n");
    assert!(tree.run(&["--write"]).0);
    tree.git_ok(&["add", "."]);
    tree.git_ok(&["commit", "-qm", "complete go"]);
    tree.git_ok(&["merge", "--no-edit", "first"]);
    assert!(!tree.0.join("tools/language_gaps/python.txt").exists());
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    assert!(tree.run(&[]).0);
}
