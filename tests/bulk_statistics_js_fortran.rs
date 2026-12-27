//! Statistics in the bulk call of JavaScript (wasm) and Fortran (the rows of BULK-4 are replayed by
//! `wasm/tests/bulk-stats.mjs` and `fortran/test/bulk.f90`). These Rust tests check that each
//! language reaches the library and does not calculate the statistics itself, that the plain call is
//! kept, that each has a merge, and that a missing language folder is skipped.

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> Option<String> {
    fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)).ok()
}

/// The text of `source` from the first `start` to the first `end` after it.
fn between<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
    let from = source.find(start).unwrap_or_else(|| panic!("no {start}"));
    let rest = &source[from..];
    &rest[..rest.find(end).unwrap_or(rest.len())]
}

/// Given a language folder that exists, when the task has run, then the statistics are asked from the
/// library and the merge exists; a folder that does not exist gets no file.
#[test]
fn each_language_calls_the_library_for_statistics_and_has_merge() {
    if let Some(core) = read("wasm/src/bulk_stats.rs") {
        for name in ["call_batch_stats(", "RunningSummary", ".merge("] {
            assert!(core.contains(name), "wasm/src/bulk_stats.rs: {name}");
        }
        let js = read("wasm/js/special.js").expect("special.js");
        for name in [
            "rm_special_wasm_call_bulk_stats",
            "rm_special_wasm_stats_merge",
            "mergeStats",
        ] {
            assert!(js.contains(name), "special.js: {name}");
        }
        assert!(
            read("wasm/js/special.d.ts")
                .expect("d.ts")
                .contains("mergeStats(")
        );
    } else {
        assert!(read("wasm/js/special.js").is_none_or(|j| !j.contains("callArrayStats")));
    }
    if let Some(f) = read("fortran/src/ricemath_special.f90") {
        for name in [
            "rm_special_call_batch_stats",
            "rm_special_bulk_stats_merge",
            "rm_special_summary_init",
            "rm_special_summary_values_get",
            "subroutine rm_bulk_stats_merge(",
        ] {
            assert!(f.contains(name), "fortran: {name}");
        }
    } else {
        assert!(
            !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("fortran")
                .exists()
        );
    }
}

/// Given the statistics code of each language, when it is read, then it calculates no mean, deviation
/// or bin itself: the numbers come from the library.
#[test]
fn the_wrappers_do_not_calculate_the_statistics() {
    if let Some(js) = read("wasm/js/special.js") {
        let part = between(
            &js,
            "const statsState",
            "const result = /** @type {Functions}",
        );
        for word in ["Math.sqrt", "Math.pow", "** 2", "reduce("] {
            assert!(!part.contains(word), "special.js statistics part: {word}");
        }
    }
    if let Some(f) = read("fortran/src/ricemath_special.f90") {
        let part = between(&f, "subroutine stats_to_c(", "subroutine rm_summary_get(");
        for word in ["sqrt(", "sum(", "** 2"] {
            assert!(!part.contains(word), "fortran statistics part: {word}");
        }
    }
}

/// Given the tests of each language, when they are read, then they replay the statistics of BULK-4:
/// summary, limits, histogram, groups, the plain call and the merge of two chunks.
#[test]
fn each_language_test_replays_the_bulk_4_parts() {
    for rel in ["wasm/tests/bulk-stats.mjs", "fortran/test/bulk.f90"] {
        let Some(test) = read(rel) else { continue };
        let lower = test.to_lowercase();
        for part in ["limit", "histogram", "group", "merge", "erf", "first"] {
            assert!(lower.contains(part), "{rel}: {part}");
        }
    }
    if read("wasm/tests/bulk-stats.mjs").is_some() {
        assert!(
            read("tools/gate.sh")
                .expect("gate")
                .contains("wasm/tests/bulk-stats.mjs")
        );
    }
}

/// Given present user code that calls the bulk function with no statistics option, when the code is
/// read, then the plain library call is still made once, by the same entry point as before.
#[test]
fn the_plain_call_is_kept() {
    if let Some(js) = read("wasm/js/special.js") {
        assert_eq!(js.matches("rm_special_wasm_call_bulk(").count(), 1);
        // The options object is looked for only after the columns: a call with columns only is the old path.
        assert!(js.contains("last instanceof Float64Array"));
    }
    if let Some(f) = read("fortran/src/ricemath_special.f90") {
        assert_eq!(
            f.matches("c_call_batch(").count(),
            2,
            "one interface and one call"
        );
        // The new arguments are optional and come after x2.
        assert!(f.contains("subroutine rm_call_array(name, value, status, call_status, x1, x2, stats, first_row, group_ids)"));
        assert!(f.contains("type(rm_bulk_stats), intent(inout), target, optional :: stats"));
    }
}
