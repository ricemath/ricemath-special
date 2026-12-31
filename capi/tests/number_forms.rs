//! Given the shared index, every supported C number form must be generated and checked.
use ricemath_special_capi::{RmRatio, rm_special_gamma_as_ratio, rm_special_gamma_i64};

#[test]
fn rounded_forms_refuse_an_integer_that_double_cannot_hold() {
    let mut out = 42.0;
    // SAFETY: out is writable and detail is null.
    let status =
        unsafe { rm_special_gamma_i64(9_007_199_254_740_993, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(status & 255, 1);
    assert_eq!(out, 42.0);
    // SAFETY: out is writable and detail is null.
    let status = unsafe {
        rm_special_gamma_as_ratio(
            RmRatio { num: 1, den: 0 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status & 255, 1);
    assert_eq!(out, 42.0);
}

#[test]
fn normalized_integer_ratios_are_checked_and_float_overflow_is_reported() {
    let mut out = 42.0;
    // SAFETY: out is writable and detail is null.
    let status = unsafe {
        rm_special_gamma_as_ratio(
            RmRatio {
                num: -9_007_199_254_740_993,
                den: -1,
            },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status & 255, 1);
    assert_eq!(out, 42.0);
    let mut single = 42.0_f32;
    // SAFETY: single is writable and detail is null.
    let status = unsafe {
        ricemath_special_capi::rm_special_gamma_f32(36.0, &raw mut single, core::ptr::null_mut())
    };
    assert_eq!(status & 255, 2);
    assert_eq!(single, 42.0);
}

#[test]
fn every_indexed_form_has_an_export_or_a_documented_reason() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_special.h")).unwrap();
    let page = std::fs::read_to_string(root.join("docs/c-number-form-exceptions.md")).unwrap();
    for row in index.lines().skip(1) {
        let columns: Vec<_> = row.split('\t').collect();
        let name = columns[1];
        for (form, column) in [("f32", 3), ("ratio", 5), ("i64", 6)] {
            if columns[column] == "-" {
                continue;
            }
            let suffix = if name == "gamma" && form == "ratio" {
                "as_ratio"
            } else {
                form
            };
            assert!(
                header.contains(&format!(" rm_special_{name}_{suffix}("))
                    || page.contains(&format!("| `{name}` |")),
                "missing {name}_{suffix}"
            );
        }
    }
    let check = std::process::Command::new("python3")
        .args(["-I", "tools/gen_capi_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stdout)
    );
}
