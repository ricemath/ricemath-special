//! Bessel C ABI: common reference data and caller-owned error details.

use ricemath_special_capi as capi;

#[test]
fn given_invalid_order_when_called_then_output_is_preserved() {
    let mut output = 17.0;
    // SAFETY: output is writable and aligned; a null detail is allowed.
    let code = unsafe {
        capi::rm_special_bessel_j_nu(201.0, 1.0, &raw mut output, core::ptr::null_mut())
    };
    assert_eq!(code, capi::RM_SPECIAL_INVALID_INPUT + 256);
    assert_eq!(output, 17.0);
}
