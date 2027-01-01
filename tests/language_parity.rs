//! Tests of the one-file-for-each-language gap list, in a temporary tree.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const HEAD: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

/// The unpacked crates.io package has no tools/ folder; the tests skip there.
fn script_present() -> bool {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/check_language_functions.py")
        .exists()
}

fn tree(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("rm_parity_{}_{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for d in ["tools", "capi/include", "go", "java", "docs"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    fs::copy(script, root.join("tools/check_language_functions.py")).unwrap();
    fs::write(
        root.join("capi/include/ricemath_special.h"),
        "double rm_special_foo_bar(double x);\ndouble rm_special_foo_baz(double x);\ndouble rm_special_qux(double x);\n",
    )
    .unwrap();
    // Each language has `qux` only; foo_bar and foo_baz are gaps.
    fs::write(root.join("go/a.go"), "func qux() {}\n").unwrap();
    fs::write(root.join("java/A.java"), "class A { void qux() {} }\n").unwrap();
    root
}

fn run(root: &Path, arg: &str) -> Output {
    let mut cmd = Command::new("python3");
    cmd.args(["-I", "tools/check_language_functions.py"])
        .current_dir(root);
    if !arg.is_empty() {
        cmd.arg(arg);
    }
    cmd.output().expect("python3")
}

fn gaps(root: &Path, lang: &str, body: &str) {
    fs::create_dir_all(root.join("tools/language_gaps")).unwrap();
    fs::write(
        root.join(format!("tools/language_gaps/{lang}.txt")),
        format!("{HEAD}{body}"),
    )
    .unwrap();
}

fn read(root: &Path, lang: &str) -> String {
    fs::read_to_string(root.join(format!("tools/language_gaps/{lang}.txt"))).unwrap()
}

#[test]
fn write_makes_one_file_for_each_language() {
    if !script_present() {
        return;
    }
    let root = tree("make");
    let out = run(&root, "--write");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    for lang in ["go", "java"] {
        let text = read(&root, lang);
        assert!(
            text.starts_with("# Functions of the C header that this language does not have yet.")
        );
        assert!(text.ends_with("foo_bar foo_baz\n"), "{text}");
    }
    assert!(run(&root, "").status.success());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn write_takes_a_name_out_of_one_file_and_adds_nothing() {
    if !script_present() {
        return;
    }
    let root = tree("take");
    gaps(&root, "go", "foo_bar foo_baz\n");
    gaps(&root, "java", "foo_bar foo_baz\nzzz_old\n");
    fs::write(root.join("go/b.go"), "func foo_baz() {}\n").unwrap();
    let before_java = read(&root, "java");
    let check = run(&root, "");
    assert!(!check.status.success());
    assert!(String::from_utf8_lossy(&check.stderr).contains("go: foo_baz is there: run --write"));
    assert!(run(&root, "--write").status.success());
    assert!(read(&root, "go").ends_with("foo_bar\n"));
    // java: its file keeps its bytes except the name that is not a function of the header
    assert!(read(&root, "java").len() <= before_java.len());
    assert!(!read(&root, "java").contains("qux"));
    assert!(run(&root, "").status.success());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn other_files_keep_their_bytes_and_empty_file_is_removed() {
    if !script_present() {
        return;
    }
    let root = tree("bytes");
    gaps(&root, "go", "foo_bar\n");
    gaps(&root, "java", "foo_bar foo_baz\n");
    fs::write(root.join("go/b.go"), "func foo_bar() {}\n").unwrap();
    fs::write(root.join("go/c.go"), "func foo_baz() {}\n").unwrap();
    let java = read(&root, "java");
    assert!(run(&root, "--write").status.success());
    assert!(!root.join("tools/language_gaps/go.txt").exists());
    assert_eq!(read(&root, "java"), java);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn wrong_file_name_and_old_list_are_errors() {
    if !script_present() {
        return;
    }
    let root = tree("wrong");
    gaps(&root, "cobol2", "foo_bar\n");
    let out = run(&root, "");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("--write"));
    let _ = fs::remove_dir_all(&root);

    let root = tree("old");
    fs::write(root.join("tools/language_gaps.txt"), "foo_bar: go java\n").unwrap();
    let out = run(&root, "");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("language_gaps.txt"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn two_branches_in_two_languages_merge_without_conflict() {
    if !script_present() {
        return;
    }
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let root = tree("merge");
    assert!(run(&root, "--write").status.success());
    let git = |args: &[&str]| {
        let o = Command::new("git")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
    };
    git(&["init", "-q", "-b", "base"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "base"]);
    for (branch, lang) in [("a", "go"), ("b", "java")] {
        git(&["checkout", "-q", "-b", branch, "base"]);
        fs::write(root.join(lang).join("n.txt"), "").unwrap();
        let ext = if lang == "go" { "go" } else { "java" };
        fs::write(root.join(lang).join(format!("n.{ext}")), "foo_bar\n").unwrap();
        assert!(run(&root, "--write").status.success());
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", branch]);
    }
    git(&["checkout", "-q", "a"]);
    git(&["merge", "-q", "--no-edit", "b"]);
    assert!(run(&root, "--write").status.success());
    assert!(!read(&root, "go").contains("foo_bar"));
    assert!(!read(&root, "java").contains("foo_bar"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn full_function_name_does_not_implement_its_suffix() {
    if !script_present() {
        println!("Skipping language-name check: tools/ is absent from the packaged crate");
        return;
    }
    let root = tree("suffix");
    let header = root.join("capi/include/ricemath_special.h");
    let mut text = fs::read_to_string(&header).unwrap();
    text.push_str("double rm_special_bar(double x);\n");
    fs::write(header, text).unwrap();
    fs::write(root.join("go/a.go"), "func qux() {}\nfunc foo_bar() {}\n").unwrap();
    assert!(run(&root, "--write").status.success());
    let text = read(&root, "go");
    assert!(text.lines().any(|line| line == "bar"), "{text}");
    assert!(!text.split_whitespace().any(|word| word == "foo_bar"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn distinct_xll_f_function_does_not_implement_f32_form() {
    if !script_present() {
        println!("Skipping precision-name check: tools/ is absent from the packaged crate");
        return;
    }
    let root = tree("precision");
    let header = root.join("capi/include/ricemath_special.h");
    let mut text = fs::read_to_string(&header).unwrap();
    text.push_str("double rm_special_fresnel(double x);\nfloat rm_special_fresnel_f32(float x);\ndouble rm_special_fresnel_f(double x);\n");
    fs::write(header, text).unwrap();
    fs::create_dir_all(root.join("excel-xll")).unwrap();
    fs::write(
        root.join("excel-xll/a.h"),
        "UDF(fresnel_f, FRESNEL_F, unary, \"auxiliary F\")\n",
    )
    .unwrap();
    assert!(run(&root, "--write").status.success());
    let text = read(&root, "excel-xll");
    assert!(
        text.split_whitespace().any(|word| word == "fresnel_f32"),
        "{text}"
    );
    assert!(!text.split_whitespace().any(|word| word == "fresnel_f"));
    let _ = fs::remove_dir_all(root);
}
