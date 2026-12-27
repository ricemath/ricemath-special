//! C Bessel exports preserve errors and caller-owned output buffers.

use core::ptr::null_mut;
use ricemath_special_capi as c;

#[test]
fn invalid_order_preserves_output_and_reports_input() {
    let mut out = 17.0;
    // SAFETY: the output is writable and detail is optional.
    let status = unsafe { c::rm_special_bessel_j_nu(201.0, 1.0, &raw mut out, null_mut()) };
    assert_eq!(
        c::rm_special_error_kind(status),
        c::RM_SPECIAL_INVALID_INPUT
    );
    assert_eq!(out, 17.0);
}
