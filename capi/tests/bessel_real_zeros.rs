//! Bessel C boundary: reference replay, domain errors and caller-owned outputs.
use core::ptr;
use ricemath_special_capi::*;

type TestResult = Result<(), Box<dyn core::error::Error>>;
type Real = unsafe extern "C" fn(f64, f64, *mut f64, *mut RmSpecialErrorDetail) -> i32;

#[test]
fn given_real_reference_when_c_called_then_rust_tolerance_holds() -> TestResult {
    let functions: [Real; 4] = [
        rm_special_bessel_i_nu,
        rm_special_bessel_k_nu,
        rm_special_bessel_i_nu_scaled,
        rm_special_bessel_k_nu_scaled,
    ];
    let mut count = 0;
    for line in include_str!("../../tests/data/bessel_real/ik.tsv")
        .lines()
        .filter(|line| line.starts_with("bessel_"))
    {
        let mut fields = line.split('\t').skip(1);
        let nu: f64 = fields.next().ok_or("nu")?.parse()?;
        let x: f64 = fields.next().ok_or("x")?.parse()?;
        let tolerance = if nu.abs() >= 1.0 && x >= 0.5 * nu.abs() && x <= 2.0 * nu.abs() {
            1e-13
        } else {
            5e-15
        };
        for (function, field) in functions.iter().zip(fields) {
            let Ok(expected) = field.parse::<f64>() else {
                continue;
            };
            let mut output = 0.0;
            // SAFETY: output is writable and detail may be null.
            let status = unsafe { function(nu, x, &raw mut output, ptr::null_mut()) };
            assert_eq!(status, 0, "{line}");
            assert!(
                (output - expected).abs() <= tolerance * expected.abs(),
                "{line}"
            );
            count += 1;
        }
    }
    assert!(count > 1000);
    Ok(())
}
