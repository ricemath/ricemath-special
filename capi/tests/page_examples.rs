//! Compiles each C example of docs/c-api.md with `cc`, runs it and compares its output with the
//! text block after it. Function examples are snippets that run inside `main`; the quick-start
//! programs are complete files.

use core::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../../tests/tool_present/mod.rs"]
mod tool_present;

type TestResult = Result<(), Box<dyn core::error::Error>>;

const PAGE: &str = include_str!("../../docs/c-api.md");

struct Example {
    code: String,
    expected: String,
}

/// Lines after `from` up to the closing fence; returns the unindented body and the fence index.
fn body(lines: &[&str], from: usize, indent: &str, close: &str) -> Option<(Vec<String>, usize)> {
    let mut text = Vec::new();
    for (j, l) in lines.iter().enumerate().skip(from) {
        if *l == close {
            return Some((text, j));
        }
        text.push(l.get(indent.len()..).unwrap_or("").to_string());
    }
    None
}

fn blocks(indent: &str) -> Vec<Example> {
    let lines: Vec<&str> = PAGE.lines().collect();
    let open_c = format!("{indent}```c");
    let open_text = format!("{indent}```text");
    let close = format!("{indent}```");
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines.get(i).copied() == Some(open_c.as_str()) {
            let Some((code, end)) = body(&lines, i + 1, indent, &close) else {
                break;
            };
            let next = lines
                .iter()
                .enumerate()
                .skip(end + 1)
                .find(|(_, l)| **l == open_text)
                .map(|(j, _)| j)
                .filter(|&t| t - end < 6);
            if let Some(t) = next {
                if let Some((exp, _)) = body(&lines, t + 1, indent, &close) {
                    out.push(Example {
                        code: code.join("\n"),
                        expected: exp.join("\n"),
                    });
                }
            }
            i = end;
        }
        i += 1;
    }
    out
}

fn static_library() -> Result<PathBuf, Box<dyn core::error::Error>> {
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target");
    let name = "libricemath_special_capi.a";
    for profile in ["release", "debug"] {
        let lib = target.join(profile).join(name);
        if lib.exists() {
            return Ok(lib);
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
        .status()?;
    assert!(status.success(), "build of the static library");
    let lib = target.join("debug").join(name);
    assert!(lib.exists(), "static library {}", lib.display());
    Ok(lib)
}

fn run_program(name: &str, source: &str) -> Result<String, Box<dyn core::error::Error>> {
    let dir = std::env::temp_dir().join(format!("ricemath-page-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let src = dir.join("main.c");
    let exe = dir.join("main");
    fs::write(&src, source)?;
    let header = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-I"])
        .arg(&header)
        .arg(&src)
        .arg(static_library()?)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()?;
    assert!(status.success(), "compile of {name}");
    let out = Command::new(&exe).output()?;
    let _ = fs::remove_dir_all(&dir);
    Ok(String::from_utf8(out.stdout)?)
}

// Given the page, when each function example runs inside main, then its output is the text block after it.
#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn function_examples_print_the_page_output() -> TestResult {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let examples = blocks("  ");
    assert!(examples.len() >= 44, "found {} examples", examples.len());
    let mut source =
        String::from("#include \"ricemath_special.h\"\n#include <stdio.h>\nint main(void)\n{\n");
    for e in &examples {
        let code = &e.code;
        write!(source, "{{\n{code}\n}}\nputs(\"@@\");\n")?;
    }
    source.push_str("return 0;\n}\n");
    let out = run_program("functions", &source)?;
    let parts: Vec<&str> = out.split("@@\n").collect();
    assert!(parts.len() > examples.len(), "one output per example");
    for (e, got) in examples.iter().zip(parts) {
        assert_eq!(got.trim_end(), e.expected, "example {}", e.code);
    }
    Ok(())
}

// Given the quick start, when each complete program is built and run, then its output is the block after it.
#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn quick_start_programs_print_the_page_output() -> TestResult {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let programs: Vec<Example> = blocks("")
        .into_iter()
        .filter(|e| e.code.contains("int main"))
        .collect();
    assert_eq!(programs.len(), 3, "result, error, and Bessel programs");
    for (i, p) in programs.iter().enumerate() {
        let out = run_program(&format!("quick{i}"), &p.code)?;
        assert_eq!(out.trim_end(), p.expected, "program {i}");
    }
    Ok(())
}

// Given the header and docs/pages/functions.md, when a plain function has a section there, then docs/c-api.md has one too.
#[test]
fn every_function_of_the_reference_page_has_a_c_section() -> TestResult {
    let header = include_str!("../include/ricemath_special.h");
    let reference = include_str!("../../docs/pages/functions.md");
    let mut missing = Vec::new();
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_special_") else {
            continue;
        };
        let Some((name, _)) = rest.split_once('(') else {
            continue;
        };
        if name.ends_with("_f32") || name.ends_with("_propagate") {
            continue;
        }
        if !reference.contains(&format!("\n### {name}\n")) {
            continue;
        }
        if !PAGE.contains(&format!("\n### `{name}`\n")) {
            missing.push(name.to_string());
        }
    }
    assert!(missing.is_empty(), "no section for: {missing:?}");
    Ok(())
}
