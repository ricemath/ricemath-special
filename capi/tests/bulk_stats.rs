//! Builds `capi/tests/bulk_stats.c` with `cc -std=c99` against the static library and runs one
//! scenario of it for each test. Each C scenario compares the library with a second pass over the
//! results stored by `rm_special_call_batch`, within a relative tolerance of 1e-12 for the mean
//! and the standard deviation (counts, extremes and rows must be equal).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../../tests/tool_present/mod.rs"]
mod tool_present;

type TestResult = Result<(), Box<dyn core::error::Error>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn run_scenario(name: &str) -> TestResult {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-special-capi",
        ])
        .status()?;
    assert!(built.success(), "build of the static library");
    let root = root();
    let dir =
        std::env::temp_dir().join(format!("ricemath-bulk-stats-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let exe = dir.join("bulk_stats");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(root.join("capi/tests/bulk_stats.c"))
        .arg(root.join("target/debug/libricemath_special_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()?;
    assert!(status.success(), "compile of bulk_stats.c");
    let out = Command::new(&exe).arg(name).output()?;
    let text = String::from_utf8(out.stdout)?;
    let _ = fs::remove_dir_all(&dir);
    assert!(
        out.status.success() && text.trim_end() == format!("{name} ok"),
        "{text}"
    );
    Ok(())
}

// Given columns with failed rows, all rows failed and zero rows, when the second function gives
// a summary, then it equals a second pass and the failed rows are counted.
#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c_summary_equals_a_second_pass() -> TestResult {
    run_scenario("summary")
}

// Given a NULL statistics pointer, when the second function runs, then the bits are those of the
// present bulk function.
#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c_null_means_no_statistics() -> TestResult {
    run_scenario("null")
}

// Given an unsupported structure size, when the second function runs, then it returns 1 and the
// guard bytes after the structure do not change.
#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c_unsupported_structure_size_is_refused() -> TestResult {
    run_scenario("size")
}

// Given chunks with their first row, when the statistics continue, then the rows are file rows.
#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c_chunks_keep_the_file_row() -> TestResult {
    run_scenario("chunks")
}

// Given two structures from two parts, when merged, then they agree with one call over all rows.
#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c_merge_agrees_with_one_call() -> TestResult {
    run_scenario("merge")
}

// Given limits, a histogram and groups with no result column, then the counts equal a second pass.
#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c_limits_histogram_and_groups() -> TestResult {
    run_scenario("groups")
}

// Given the finished change, then the C page describes the second function, the size field and
// the merge functions and points to the sources in docs/pages/functions.md.
#[test]
fn c_page_describes_the_statistics() -> TestResult {
    let page = fs::read_to_string(root().join("docs/c-api.md"))?;
    for word in [
        "rm_special_call_batch_stats",
        "rm_special_bulk_stats_merge",
        "rm_special_summary_merge",
        "first field",
        "docs/pages/functions.md",
        "not the uncertainty of the inputs",
        "range between two bin edges",
    ] {
        assert!(page.contains(word), "docs/c-api.md lacks: {word}");
    }
    Ok(())
}
