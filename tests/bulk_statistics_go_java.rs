//! Statistics in the bulk call of Go and Java (second functions). The language tests
//! (`go/cgo/bulk_stats_test.go`, `java/src/test/java/com/ricemath/special/BulkStatisticsTest.java`)
//! replay the rows of BULK-4. These Rust tests check that each language reaches the C library and
//! does not calculate the statistics itself, that the plain call is kept, and that the docs and the
//! lists of missing functions name the new call.

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> String {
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

/// Given the Go and Java code, when it is read, then the library does the work: the statistics call,
/// the summary read and the merge are C library calls, and there is no square root in the wrapper.
#[test]
fn go_and_java_call_the_library_for_statistics() {
    let go = read("go/cgo/bulk_stats.go");
    let java = read("java/src/main/java/com/ricemath/special/BulkStatistics.java")
        + &read("java/src/main/java/com/ricemath/special/Native.java");
    for (name, text) in [("go", &go), ("java", &java)] {
        for entry in [
            "rm_special_call_batch_stats",
            "rm_special_bulk_stats_merge",
            "rm_special_summary_init",
            "rm_special_summary_values_get",
        ] {
            assert!(text.contains(entry), "{name}: {entry}");
        }
        assert!(
            !text.contains("Math.sqrt") && !text.contains("math.Sqrt"),
            "{name}"
        );
    }
    assert!(go.contains("func CallArrayStats("));
    assert!(java.contains("static BulkResult callBatchStats("));
}

/// Given the plain bulk call of Go and Java, when the second function is added, then the plain
/// signature and its one C call are the same.
#[test]
fn the_plain_call_is_kept() {
    let go = read("go/cgo/specialcgo.go");
    assert!(go.contains(
        "func CallArray(name string, columns ...[]float64) (value []float64, status []int32, err error)"
    ));
    assert_eq!(go.matches("rm_special_call_batch(").count(), 1);
    assert!(!go.contains("rm_special_call_batch_stats"));
    let pure = read("go/bulk.go");
    assert!(pure.contains(
        "func CallArray(name string, columns ...[]float64) (value []float64, status []int32, err error)"
    ));
    let special = read("java/src/main/java/com/ricemath/special/Special.java");
    assert!(
        special.contains("public static BulkResult callArray(String name, double[]... columns)")
    );
    let native = read("java/src/main/java/com/ricemath/special/Native.java");
    assert_eq!(native.matches("\"rm_special_call_batch\"").count(), 1);
}

/// Given the tests of Go and Java, when they are read, then they replay the parts of BULK-4.
#[test]
fn language_tests_replay_the_bulk_4_parts() {
    for rel in [
        "go/cgo/bulk_stats_test.go",
        "java/src/test/java/com/ricemath/special/BulkStatisticsTest.java",
    ] {
        let text = read(rel).to_lowercase();
        for part in ["limits", "histogram", "group", "merge", "erf"] {
            assert!(text.contains(part), "{rel}: {part}");
        }
    }
    assert!(read("tools/gate.sh").contains("BulkStatisticsTest"));
}

/// Given the docs, when they are read, then each changed language names its statistics call, and
/// Ada names its C statistics binding, while Perl, COBOL and Excel list the call as missing.
#[test]
fn docs_name_the_call_and_the_missing_languages() {
    for rel in [
        "docs/guide/bulk-data.md",
        "docs/pages/functions.md",
        "README.md",
        "CHANGELOG.md",
    ] {
        let text = read(rel);
        assert!(text.contains("CallArrayStats"), "{rel}");
        assert!(text.contains("callArrayStats"), "{rel}");
    }
    assert!(read("docs/go.md").contains("CallArrayStats"));
    assert!(read("java/README.md").contains("callArrayStats"));
    for rel in [
        "docs/perl.md",
        "docs/excel.md",
        "docs/excel-xll.md",
        "cobol/README.md",
    ] {
        let page = read(rel);
        let line = page
            .lines()
            .find(|l| l.starts_with("Not in this language:"))
            .unwrap_or_else(|| panic!("{rel}: no list of missing functions"));
        assert!(line.contains("call_array_stats"), "{rel}");
    }
    let facts = read("docs/bulk-facts.json");
    assert!(facts.contains("specialcgo.CallArrayStats") && facts.contains("\"missing\""));
    let ada = (read("ada/ricemath_special-bulk.ads") + &read("ada/ricemath_special-bulk.adb"))
        .replace("\" & \"", "");
    for entry in [
        "rm_special_call_batch_stats",
        "rm_special_bulk_stats_merge",
        "rm_special_summary_init",
        "rm_special_summary_values_get",
    ] {
        assert!(ada.contains(entry), "ada: {entry}");
    }
    for rel in ["ada/README.md", "docs/ada.md"] {
        let page = read(rel);
        assert!(page.contains("Call_Batch_Stats"), "{rel}");
        assert!(page.contains("Bulk_Stats_Merge"), "{rel}");
        assert!(
            !page
                .lines()
                .any(|line| line.starts_with("Not in this language:")
                    && line.contains("call_array_stats")),
            "{rel}: Ada has a statistics binding"
        );
    }
    for rel in ["perl", "cobol"] {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
        let hit = fs::read_dir(&dir).into_iter().flatten().flatten().any(|e| {
            fs::read_to_string(e.path()).is_ok_and(|t| t.contains("rm_special_call_batch_stats"))
        });
        assert!(!hit, "{rel}: no code is added for the statistics call");
    }
}
