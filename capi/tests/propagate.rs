//! Builds `capi/tests/propagate.c` with `cc -std=c99` against the static library and runs it.
//! Also checks the headers: C++ include order, the shared type guards and the plain header bytes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../../tests/tool_present/mod.rs"]
mod tool_present;

type TestResult = Result<(), Box<dyn core::error::Error>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn static_library() -> Result<PathBuf, Box<dyn core::error::Error>> {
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
    Ok(root().join("target/debug/libricemath_special_capi.a"))
}

fn temp(name: &str) -> Result<PathBuf, Box<dyn core::error::Error>> {
    let dir =
        std::env::temp_dir().join(format!("ricemath-propagate-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

// Given the reference rows, when the C99 program replays and probes propagation, then every check holds.
// Feature: Replay propagation reference values, errors, notes and four threads.
#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c99_program_passes() -> TestResult {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let dir = temp("c99")?;
    let exe = dir.join("propagate");
    let root = root();
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(root.join("capi/tests/propagate.c"))
        .arg(static_library()?)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()?;
    assert!(status.success(), "compile of propagate.c");
    let out = Command::new(&exe)
        .arg(root.join("tests/data/uncertain_reference.tsv"))
        .output()?;
    let text = String::from_utf8(out.stdout)?;
    let _ = fs::remove_dir_all(&dir);
    assert!(
        out.status.success() && text.trim_end() == "propagate ok",
        "{text}"
    );
    Ok(())
}

// Given a second header with the same guarded types, when C and C++ include both in either order, then both compile.
#[test]
#[cfg(unix)]
fn shared_guards_compile_in_either_order() -> TestResult {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let dir = temp("guards")?;
    let root = root();
    let other = "#ifndef RM_MEASURED_DEFINED\n#define RM_MEASURED_DEFINED\ntypedef struct { double value, std_dev; } rm_measured;\n#endif\n#ifndef RM_MEASURED_OUT_DEFINED\n#define RM_MEASURED_OUT_DEFINED\ntypedef struct { double value, std_dev; int32_t note; } rm_measured_out;\n#endif\n#ifndef RM_MEASURED_F32_DEFINED\n#define RM_MEASURED_F32_DEFINED\ntypedef struct { float value, std_dev; } rm_measured_f32;\n#endif\n#ifndef RM_MEASURED_OUT_F32_DEFINED\n#define RM_MEASURED_OUT_F32_DEFINED\ntypedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;\n#endif\n";
    fs::write(dir.join("other.h"), format!("#include <stdint.h>\n{other}"))?;
    for (i, order) in [
        "#include \"ricemath_special_uncertain.h\"\n#include \"other.h\"\n",
        "#include \"other.h\"\n#include \"ricemath_special_uncertain.h\"\n",
    ]
    .iter()
    .enumerate()
    {
        for (lang, std) in [("c", "-std=c99"), ("c++", "-std=c++11")] {
            let file = dir.join(format!("t{i}.{}", if lang == "c" { "c" } else { "cpp" }));
            fs::write(&file, format!("{order}int main(void) {{ return 0; }}\n"))?;
            let status = Command::new("cc")
                .args([
                    "-x",
                    lang,
                    std,
                    "-Wall",
                    "-Wextra",
                    "-Werror",
                    "-fsyntax-only",
                    "-I",
                ])
                .arg(root.join("capi/include"))
                .arg("-I")
                .arg(&dir)
                .arg(&file)
                .status()?;
            assert!(status.success(), "{lang} order {i}");
        }
    }
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

// Given the generators, when they check both headers, then neither is stale and no plain symbol list changed.
#[test]
fn headers_are_generated_and_plain_header_has_no_propagation() -> TestResult {
    let root = root();
    if !tool_present::tool_present("python3", "--version") {
        return Ok(());
    }
    for script in ["tools/gen_capi.py", "tools/gen_capi_uncertain.py"] {
        let status = Command::new("python3")
            .arg("-I")
            .arg(root.join(script))
            .arg("--check")
            .status()?;
        assert!(status.success(), "{script} --check");
    }
    let plain = fs::read_to_string(root.join("capi/include/ricemath_special.h"))?;
    assert!(!plain.contains("propagate") && !plain.contains("rm_measured"));
    let header = fs::read_to_string(root.join("capi/include/ricemath_special_uncertain.h"))?;
    let source = fs::read_to_string(root.join("capi/src/uncertain.rs"))?;
    let exports = source.matches("prop!(\"").count() + source.matches("propx!(\"").count();
    assert_eq!(exports, 67);
    let measured = fs::read_to_string(root.join("capi/src/measured.rs"))?
        .matches("meas!(rm_special_")
        .count();
<<<<<<< HEAD
    assert_eq!(measured, 79);
=======
    assert_eq!(measured, 53);
>>>>>>> 63b2ba3e3133c8a6215fe4d6cf31f9f83326955f
    assert_eq!(
        header
            .lines()
            .filter(|l| l.starts_with("int32_t rm_special_"))
            .count(),
        2 * (exports + measured)
    );
    assert!(header.contains("rm_special_note_text"));
    Ok(())
}
