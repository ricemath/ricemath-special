//! The R and MATLAB bulk calls make one C call for a whole column, and the docs list both.

use std::fs;
use std::path::PathBuf;

fn text(rel: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if rel == "CHANGELOG.md" {
        // A joined file is not in git: the tool makes its text at run time.
        let out = std::process::Command::new("python3")
            .args(["-I", "tools/parts.py", "--show", rel])
            .current_dir(&root)
            .output()
            .unwrap_or_else(|e| panic!("{rel}: {e}"));
        assert!(out.status.success(), "{rel}: tools/parts.py --show failed");
        return String::from_utf8_lossy(&out.stdout).into_owned();
    }
    let path = root.join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The body of the function that starts at `marker`, up to the next line that starts with `}`.
fn body<'a>(source: &'a str, marker: &str) -> &'a str {
    let start = source.find(marker).unwrap_or_else(|| panic!("no {marker}"));
    let rest = &source[start..];
    &rest[..rest.find("\n}\n").expect("end of function")]
}

/// Given a column of any length, when the R or MATLAB bulk call runs over the C library, then the
/// source has exactly one call of `rm_special_call_batch` and it is not inside a loop.
#[test]
fn r_and_matlab_make_one_c_call_for_the_column() {
    let r = text("r/src/ricemath.c");
    let m = text("matlab/src/mex_core.c");
    for (source, marker) in [
        (&r, "static SEXP rmr_batch("),
        (&m, "static void run_batch("),
    ] {
        let function = body(source, marker);
        assert_eq!(function.matches("rm_special_call_batch(").count(), 1);
        let call = function.find("rm_special_call_batch(").unwrap();
        // The call has no `for` or `while` that is still open before it.
        let before = &function[..call];
        let opened = before.matches('{').count();
        let closed = before.matches('}').count();
        let depth_of_call = opened - closed;
        // Depth 1 is the function body: the loop of the constant column closes before the call.
        assert_eq!(depth_of_call, 1, "the C call sits inside a block");
    }
    assert_eq!(r.matches("rm_special_call_batch(").count(), 1);
    assert_eq!(m.matches("rm_special_call_batch(").count(), 1);
}

/// Given a bad row, when R or MATLAB return the status, then a good row has code 0 and a bad row
/// keeps the code of the C library (1, 2 or 3 as in the bulk table), with NA or NaN in the value.
#[test]
fn status_codes_are_the_codes_of_the_bulk_table() {
    let table = text("docs/guide/bulk-data.md");
    for row in [
        "| 0 | the row has a value |",
        "| 1 | invalid input |",
        "| 2 | no value (a pole, an end point or an overflow) |",
        "| 3 | no convergence |",
    ] {
        assert!(table.contains(row), "{row}");
    }
    let r = text("r/src/ricemath.c");
    assert!(body(&r, "static SEXP rmr_batch(").contains("INTEGER(status)"));
    assert!(body(&r, "static SEXP rmr_batch(").contains("NA_REAL"));
    let m = text("matlab/src/mex_core.c");
    assert!(body(&m, "static void run_batch(").contains("mxINT32_CLASS"));
}

/// Given a constant input, when the bulk call runs in R and MATLAB, then a length 1 column is
/// widened to every row, as in the Rust, C and Python calls.
#[test]
fn a_constant_column_is_used_for_every_row() {
    let r = text("r/src/ricemath.c");
    let m = text("matlab/src/mex_core.c");
    assert!(body(&r, "static SEXP rmr_batch(").contains("wide[i] = REAL(col)[0];"));
    assert!(body(&m, "static void run_batch(").contains("wide[k][i] = mxGetPr(column)[0];"));
    assert!(
        text("docs/guide/bulk-data.md").contains("A column of length 1 is used for every row.")
    );
}

/// Given the docs, when they are read, then the guide has an R and a MATLAB section and the facts
/// file lists both languages.
#[test]
fn docs_list_r_and_matlab() {
    let guide = text("docs/guide/bulk-data.md");
    assert!(guide.contains("### R\n"));
    assert!(guide.contains("### MATLAB\n"));
    let facts = text("docs/bulk-facts.json");
    for language in ["c", "go", "javascript", "matlab", "python", "r", "rust"] {
        assert!(facts.contains(&format!("\"{language}\"")), "{language}");
    }
    for file in [
        "README.md",
        "CHANGELOG.md",
        "docs/pages/functions.md",
        "r/README.md",
        "docs/matlab.md",
    ] {
        assert!(text(file).contains("call_array"), "{file}");
    }
}
