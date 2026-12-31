//! Given the shared index, every supported C number form must be generated and checked.
use ricemath_special_capi::{RmRatio, rm_special_gamma_as_ratio, rm_special_gamma_i64};

#[test]
fn rounded_forms_refuse_an_integer_that_double_cannot_hold() {
    let mut out = 42.0;
    // SAFETY: out is writable and detail is null.
    let status = unsafe { rm_special_gamma_i64(9_007_199_254_740_993, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(status & 255, 1);
    assert_eq!(out, 42.0);
    // SAFETY: out is writable and detail is null.
    let status = unsafe { rm_special_gamma_as_ratio(RmRatio { num: 1, den: 0 }, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(status & 255, 1);
    assert_eq!(out, 42.0);
}
