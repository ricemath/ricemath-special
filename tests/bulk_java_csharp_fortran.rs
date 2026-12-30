//! The Java, C# and Fortran bulk calls: one library call for a whole column, the same status codes and
//! constant-input rule, replayed in the language tests, and the docs list the three languages.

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

/// The text from `marker` up to the next line that is `end` (or the end of the file).
fn block<'a>(source: &'a str, marker: &str, end: &str) -> &'a str {
    let start = source.find(marker).unwrap_or_else(|| panic!("no {marker}"));
    let rest = &source[start..];
    &rest[..rest.find(end).unwrap_or(rest.len())]
}

/// Given a column of any length, when the Java, C# or Fortran bulk call runs, then the C library is
/// called one time: one `rm_special_call_batch` handle or call, outside any loop.
#[test]
fn one_c_call_for_the_whole_column() {
    let java = text("java/src/main/java/com/ricemath/special/Native.java");
    assert_eq!(java.matches("\"rm_special_call_batch\"").count(), 1);
    let f = block(&java, "static BulkResult callBatch(", "\n    }\n");
    assert_eq!(f.matches("invoke(batch,").count(), 1);
    // The call sits at the indentation of the `try` body, so no `for` block holds it.
    assert!(f.contains("\n            int code = (int) invoke(batch,"));

    let cs = text("csharp/src/BulkCall.cs");
    assert_eq!(cs.matches("Native.CallBatch(").count(), 1);
    assert_eq!(
        cs.matches("EntryPoint = \"rm_special_call_batch\"").count(),
        1
    );

    let f90 = text("fortran/src/ricemath_special.f90");
    assert_eq!(f90.matches("c_call_batch(id, int(").count(), 1);
    let sub = block(
        &f90,
        "subroutine rm_call_array(",
        "end subroutine rm_call_array",
    );
    let call = sub.find("c_call_batch(").unwrap();
    let before = &sub[..call];
    assert_eq!(
        before.matches("do i").count(),
        before.matches("end do").count()
    );
}

/// Given a constant input column, when the bulk call runs in Java, C# and Fortran, then a column of
/// length 1 is used for every row, and the tests compare the bits with the plain call.
#[test]
fn constant_column_and_bad_row_are_tested_in_each_language() {
    let java = text("java/src/main/java/com/ricemath/special/Native.java");
    assert!(java.contains("columns[k].length == 1 ? 0 : i"));
    let jt = text("java/src/test/java/com/ricemath/special/BulkTest.java");
    for needle in [
        "bad row is marked",
        "Special.lnGamma(x[i])",
        "Special.gammaP(2.5, p[i])",
        "no_such_function",
    ] {
        assert!(jt.contains(needle), "BulkTest.java: {needle}");
    }
    let cs = text("csharp/src/BulkCall.cs");
    assert!(cs.contains("Array.Fill(wide[k], columns[k][0])"));
    let ct = text("csharp/tests/BulkTests.cs");
    for needle in [
        "bulk bad row is marked",
        "SpecialFunctions.LnGamma(x[i])",
        "SpecialFunctions.GammaP(2.5, p[i])",
    ] {
        assert!(ct.contains(needle), "BulkTests.cs: {needle}");
    }
    let f90 = text("fortran/src/ricemath_special.f90");
    assert!(f90.contains("wide1 = x1(1)") && f90.contains("wide2 = x2(1)"));
    let ft = text("fortran/test/bulk.f90");
    for needle in [
        "bad row is marked",
        "rm_ln_gamma(x(i)",
        "rm_gamma_p(2.5_c_double",
        "unknown function",
    ] {
        assert!(ft.contains(needle), "bulk.f90: {needle}");
    }
    assert!(text("fortran/fpm.toml").contains("name = \"bulk\""));
    let gate = text("tools/gate.sh");
    assert!(gate.contains("com.ricemath.special.BulkTest"));
    let status = ["0", "1", "2", "3"];
    let guide = text("docs/guide/bulk-data.md");
    for code in status {
        assert!(guide.contains(&format!("| {code} |")));
    }
}

/// Given the docs, when they are read, then the guide has a Java, a C# and a Fortran section, the
/// facts file lists all three, and the entry points are named in the README, the changelog and the pages.
#[test]
fn docs_list_java_csharp_and_fortran() {
    let guide = text("docs/guide/bulk-data.md");
    for head in ["### Java\n", "### C#\n", "### Fortran\n"] {
        assert!(guide.contains(head), "{head}");
    }
    let facts = text("docs/bulk-facts.json");
    for lang in ["\"java\"", "\"csharp\"", "\"fortran\""] {
        assert!(facts.contains(lang), "{lang}");
    }
    for (file, word) in [
        ("README.md", "Special.callArray"),
        ("README.md", "SpecialFunctions.CallArray"),
        ("README.md", "rm_call_array"),
        ("CHANGELOG.md", "Special.callArray"),
        ("CHANGELOG.md", "SpecialFunctions.CallArray"),
        ("CHANGELOG.md", "rm_call_array"),
        ("docs/pages/functions.md", "Special.callArray"),
        ("java/README.md", "callArray"),
        ("csharp/README.md", "CallArray"),
        ("fortran/README.md", "rm_call_array"),
    ] {
        assert!(text(file).contains(word), "{file}: {word}");
    }
}

/// Given Ada, Perl, COBOL and Excel, when their lists of missing functions are read, then each lists
/// the bulk call as missing.
#[test]
fn other_languages_list_the_bulk_call_as_missing() {
    for file in [
        "docs/ada.md",
        "docs/perl.md",
        "docs/excel.md",
        "docs/excel-xll.md",
        "cobol/README.md",
    ] {
        let page = text(file);
        let line = page
            .lines()
            .find(|l| l.starts_with("Not in this language:"))
            .unwrap_or_else(|| panic!("{file}: no list of missing functions"));
        assert!(line.contains("call_array"), "{file}");
    }
}
