//! Compiles each C example of docs/c-api.md with `cc`, runs it and compares its output with the
//! text block after it. Function examples are snippets that run inside `main`; the quick-start
//! programs are complete files.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const PAGE: &str = include_str!("../../docs/c-api.md");

struct Example {
    code: String,
    expected: String,
}

fn blocks(indent: &str) -> Vec<Example> {
    let lines: Vec<&str> = PAGE.lines().collect();
    let open_c = format!("{indent}```c");
    let open_text = format!("{indent}```text");
    let close = format!("{indent}```");
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i] == open_c {
            let end = (i + 1..lines.len())
                .find(|&j| lines[j] == close)
                .expect("closing fence");
            let code: Vec<&str> = lines[i + 1..end]
                .iter()
                .map(|l| l.get(indent.len()..).unwrap_or(""))
                .collect();
            let text = (end + 1..lines.len()).find(|&j| lines[j] == open_text);
            if let Some(t) = text.filter(|&t| t - end < 6) {
                let stop = (t + 1..lines.len())
                    .find(|&j| lines[j] == close)
                    .expect("closing fence");
                let exp: Vec<&str> = lines[t + 1..stop]
                    .iter()
                    .map(|l| l.get(indent.len()..).unwrap_or(""))
                    .collect();
                out.push(Example {
                    code: code.join("\n"),
                    expected: exp.join("\n"),
                });
            }
            i = end;
        }
        i += 1;
    }
    out
}

fn static_library() -> PathBuf {
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target");
    let name = "libricemath_special_capi.a";
    for profile in ["release", "debug"] {
        let lib = target.join(profile).join(name);
        if lib.exists() {
            return lib;
        }
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-special-capi",
        ])
        .status()
        .expect("cargo");
    assert!(status.success(), "build of the static library");
    let lib = target.join("debug").join(name);
    assert!(lib.exists(), "static library {}", lib.display());
    lib
}

fn run_program(name: &str, source: &str) -> String {
    let dir = std::env::temp_dir().join(format!("ricemath-page-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp folder");
    let src = dir.join("main.c");
    let exe = dir.join("main");
    fs::write(&src, source).expect("write source");
    let header = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-I"])
        .arg(&header)
        .arg(&src)
        .arg(static_library())
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()
        .expect("cc");
    assert!(status.success(), "compile of {name}");
    let out = Command::new(&exe).output().expect("run");
    let _ = fs::remove_dir_all(&dir);
    String::from_utf8(out.stdout).expect("utf8")
}

// Given the page, when each function example runs inside main, then its output is the text block after it.
#[test]
fn function_examples_print_the_page_output() {
    let examples = blocks("  ");
    assert!(examples.len() >= 44, "found {} examples", examples.len());
    let mut source =
        String::from("#include \"ricemath_special.h\"\n#include <stdio.h>\nint main(void)\n{\n");
    for e in &examples {
        source.push_str(&format!("{{\n{}\n}}\nputs(\"@@\");\n", e.code));
    }
    source.push_str("return 0;\n}\n");
    let out = run_program("functions", &source);
    let parts: Vec<&str> = out.split("@@\n").collect();
    for (e, got) in examples.iter().zip(parts) {
        assert_eq!(got.trim_end(), e.expected, "example {}", e.code);
    }
}

// Given the quick start, when each complete program is built and run, then its output is the block after it.
#[test]
fn quick_start_programs_print_the_page_output() {
    let programs: Vec<Example> = blocks("")
        .into_iter()
        .filter(|e| e.code.contains("int main"))
        .collect();
    assert_eq!(programs.len(), 2, "result program and error program");
    for (i, p) in programs.iter().enumerate() {
        let out = run_program(&format!("quick{i}"), &p.code);
        assert_eq!(out.trim_end(), p.expected, "program {i}");
    }
}
