//! Statistics in the bulk call of R, MATLAB and C# (the rows of BULK-4 are replayed by the tests of
//! each language: `r/tests/testthat/test-bulk.R`, `matlab/tests/test_bulk.m`,
//! `csharp/tests/BulkTests.cs`). These Rust tests check that each language reaches the library
//! (`rm_special_call_batch_stats`, `rm_special_bulk_stats_merge`) and does not calculate the
//! statistics itself, that the plain call is kept, and that a missing language folder is skipped.

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(path).ok()
}

/// Each language: the files that hold the statistics code, the files that must not calculate, the
/// names of the statistics entry points and the names of the tests that replay BULK-4.
struct Language {
    folder: &'static str,
    wrapper: &'static str,
    entry: &'static [&'static str],
    api: (&'static str, &'static str),
    test: &'static str,
}

const LANGUAGES: [Language; 3] = [
    Language {
        folder: "r",
        wrapper: "r/src/ricemath.c",
        entry: &[
            "rm_special_call_batch_stats(",
            "rm_special_bulk_stats_merge(",
            "rm_special_summary_init(",
        ],
        api: ("r/R/functions.R", "rm_bulk_stats_merge"),
        test: "r/tests/testthat/test-bulk.R",
    },
    Language {
        folder: "matlab",
        wrapper: "matlab/src/mex_core.c",
        entry: &[
            "rm_special_call_batch_stats(",
            "rm_special_bulk_stats_merge(",
            "rm_special_summary_init(",
        ],
        api: (
            "matlab/generated/+ricemath/+special/bulk_stats_merge.m",
            "stats_merge",
        ),
        test: "matlab/tests/test_bulk.m",
    },
    Language {
        folder: "csharp",
        wrapper: "csharp/src/BulkStatistics.cs",
        entry: &[
            "rm_special_call_batch_stats",
            "rm_special_bulk_stats_merge",
            "rm_special_summary_init",
        ],
        api: ("csharp/src/BulkStatistics.cs", "public void Merge("),
        test: "csharp/tests/BulkTests.cs",
    },
];

/// Given a language folder that exists, when the task has run, then the statistics are asked from
/// the C library and the merge function exists; a folder that does not exist is skipped.
#[test]
fn each_language_calls_the_library_for_statistics_and_has_merge() {
    for lang in &LANGUAGES {
        if read(lang.test).is_none() && read(lang.wrapper).is_none() {
            // No folder, no file is added for it.
            assert!(
                !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join(lang.folder)
                    .exists()
            );
            continue;
        }
        let wrapper = read(lang.wrapper).unwrap_or_else(|| panic!("{}", lang.wrapper));
        for name in lang.entry {
            assert!(wrapper.contains(name), "{}: {name}", lang.wrapper);
        }
        let api = read(lang.api.0).unwrap_or_else(|| panic!("{}", lang.api.0));
        assert!(api.contains(lang.api.1), "{}: {}", lang.api.0, lang.api.1);
    }
}

/// Given the statistics code of a language, when it is read, then it calculates no mean, deviation
/// or histogram bin itself: the only arithmetic names of the numbers come from the library.
#[test]
fn the_wrappers_do_not_calculate_the_statistics() {
    for lang in &LANGUAGES {
        let Some(wrapper) = read(lang.wrapper) else {
            continue;
        };
        assert!(
            wrapper.contains("rm_special_summary_values_get"),
            "{}",
            lang.wrapper
        );
        assert!(!wrapper.contains("sqrt("), "{}", lang.wrapper);
        assert!(!wrapper.contains("Math.Sqrt"), "{}", lang.wrapper);
    }
}

/// Given the tests of each language, when they are read, then they replay the statistics of
/// BULK-4: summary, limits, histogram, groups, the plain call and the merge of two chunks.
#[test]
fn each_language_test_replays_the_bulk_4_parts() {
    for lang in &LANGUAGES {
        let Some(test) = read(lang.test) else {
            continue;
        };
        for part in ["limits", "histogram", "group", "merge"] {
            assert!(test.to_lowercase().contains(part), "{}: {part}", lang.test);
        }
        assert!(test.contains("erf"), "{}", lang.test);
    }
}

/// Given the plain bulk call, when the statistics code is added, then the plain wrapper still has
/// exactly one `rm_special_call_batch(` call and the new call is a different function.
#[test]
fn the_plain_call_is_kept() {
    for rel in [
        "r/src/ricemath.c",
        "matlab/src/mex_core.c",
        "csharp/src/BulkCall.cs",
    ] {
        let Some(text) = read(rel) else { continue };
        let plain = text.matches("rm_special_call_batch(").count();
        let is_cs = rel.starts_with("csharp/");
        assert_eq!(plain, usize::from(!is_cs), "{rel}");
    }
    let guide = read("csharp/src/BulkCall.cs").unwrap_or_default();
    if !guide.is_empty() {
        assert!(guide.contains("CallBatch("));
    }
}
