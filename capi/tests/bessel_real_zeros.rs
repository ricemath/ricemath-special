//! C Bessel bindings replay the Rust reference tables without copying reference values.
use ricemath_special_capi::{self as c, RmSpecialErrorDetail};

type Scalar = unsafe extern "C" fn(f64, f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;

#[test]
fn given_invalid_order_when_called_then_output_is_unchanged() {
    let functions: [Scalar; 6] = [
        c::rm_special_bessel_j_nu,
        c::rm_special_bessel_y_nu,
        c::rm_special_bessel_i_nu,
        c::rm_special_bessel_k_nu,
        c::rm_special_bessel_i_nu_scaled,
        c::rm_special_bessel_k_nu_scaled,
    ];
    for function in functions {
        let mut output = 42.0;
        // SAFETY: output is writable, and a null detail is permitted.
        let code = unsafe { function(201.0, 1.0, &raw mut output, core::ptr::null_mut()) };
        assert_eq!(code, c::RM_SPECIAL_INVALID_INPUT + 256);
        assert_eq!(output, 42.0);
    }
}
