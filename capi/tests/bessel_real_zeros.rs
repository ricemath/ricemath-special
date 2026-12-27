//! C Bessel bindings preserve reference accuracy and caller-owned errors.
use ricemath_special_capi::*;

#[test]
fn given_invalid_order_when_called_then_output_is_unchanged() {
    let mut out = 123.0;
    // SAFETY: out is writable and detail is optional.
    let code = unsafe { rm_special_bessel_j_nu(201.0, 1.0, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(code, RM_SPECIAL_INVALID_INPUT + 256);
    assert_eq!(out, 123.0);
}
