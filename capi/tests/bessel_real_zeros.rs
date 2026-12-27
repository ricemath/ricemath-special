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

type Real<T> = unsafe extern "C" fn(T, T, *mut T, *mut c::RmSpecialErrorDetail) -> i32;
type Pair<T> = unsafe extern "C" fn(T, T, *mut T, *mut T, *mut c::RmSpecialErrorDetail) -> i32;
type Zero<T> = unsafe extern "C" fn(u32, u32, *mut T, *mut c::RmSpecialErrorDetail) -> i32;

fn detail() -> c::RmSpecialErrorDetail {
    // SAFETY: every field is a numeric scalar or an array of characters; zero is valid.
    unsafe { core::mem::zeroed() }
}

fn message(d: &c::RmSpecialErrorDetail) -> String {
    d.reason
        .iter()
        .take_while(|&&v| v != 0)
        .map(|&v| char::from(v.to_ne_bytes()[0]))
        .collect()
}

macro_rules! replay {
    ($test:ident, $edges:ident, $ty:ty, [$($real:path),+], [$($pair:path),+], [$($zero:path),+], $fill:path) => {
        #[test]
        fn $test() {
            let real: [Real<$ty>; 6] = [$($real),+];
            let pairs: [Pair<$ty>; 2] = [$($pair),+];
            let single = core::mem::size_of::<$ty>() == 4;
            let mut answered = 0;
            for (table, offset) in [(include_str!("../../tests/data/bessel_real/jy.tsv"), 0),
                                    (include_str!("../../tests/data/bessel_real/ik.tsv"), 2)] {
                for line in table.lines().filter(|line| line.starts_with("bessel_")) {
                    let fields: Vec<_> = line.split('\t').collect();
                    let nu: $ty = fields[1].parse().unwrap();
                    let x: $ty = fields[2].parse().unwrap();
                    let nf = f64::from(nu);
                    let xf = f64::from(x);
                    // The f32 reference uses inputs exactly representable in f32, as the Rust test does.
                    if single && (nf.to_bits() != fields[1].parse::<f64>().unwrap().to_bits() || xf.to_bits() != fields[2].parse::<f64>().unwrap().to_bits()) { continue; }
                    let mut results = Vec::new();
                    for (column, function) in real.iter().skip(offset).take(if offset == 0 { 2 } else { 4 }).enumerate() {
                        let mut out: $ty = 17.0;
                        let mut d = detail();
                        // SAFETY: both output records are live, writable and disjoint.
                        let status = unsafe { function(nu, x, &raw mut out, &raw mut d) };
                        results.push((status, out));
                        let Ok(want) = fields[column + 3].parse::<f64>() else { continue; };
                        if single && (want.abs() > f64::from(f32::MAX) || want.abs() < f64::from(f32::MIN_POSITIVE)) { continue; }
                        if status != 0 {
                            assert_eq!(out, 17.0);
                            assert_eq!(c::rm_special_error_kind(status), c::RM_SPECIAL_NO_VALUE);
                            assert!(offset == 0 && message(&d).starts_with("not supported"), "{line}: {}", message(&d));
                            let distance = (nf - nf.round()).abs();
                            assert!(!(distance < 1e-12 || (distance >= 0.25 && xf <= 1.5 * (nf.abs() + 1.0).sqrt())));
                            continue;
                        }
                        let bound = if single { 1e-6 } else if offset == 0 && (nf - nf.round()).abs() < 1e-12 { 1e-14 }
                            else if nf.abs() >= 1.0 && xf >= 0.5 * nf.abs() && xf <= 2.0 * nf.abs() { 1e-13 }
                            else if offset == 0 { 2.2e-15 } else { 5e-15 };
                        let error = (f64::from(out) - want).abs();
                        assert!(error <= bound * want.abs() || (offset == 0 && error <= 1e-15), "{line}: {out} vs {want}");
                        answered += 1;
                    }
                    let (mut a, mut b): ($ty, $ty) = (17.0, 19.0);
                    // SAFETY: the two outputs are live, writable and disjoint; detail is optional.
                    let status = unsafe { pairs[offset / 2](nu, x, &raw mut a, &raw mut b, null_mut()) };
                    if results[0].0 == 0 && results[1].0 == 0 {
                        assert_eq!(status, 0);
                        assert_eq!(a.to_bits(), results[0].1.to_bits());
                        assert_eq!(b.to_bits(), results[1].1.to_bits());
                    } else {
                        assert_ne!(status, 0);
                        assert_eq!((a, b), (17.0, 19.0));
                    }
                }
            }
            assert!(answered > 1000);
        }

        #[test]
        fn $edges() {
            let real: [Real<$ty>; 6] = [$($real),+];
            let pairs: [Pair<$ty>; 2] = [$($pair),+];
            let zeros: [Zero<$ty>; 3] = [$($zero),+];
            for function in real {
                let mut out: $ty = 17.0;
                let mut d = detail();
                // SAFETY: outputs are writable and disjoint.
                let code = unsafe { function(201.0, 1.0, &raw mut out, &raw mut d) };
                assert_eq!(code, c::RM_SPECIAL_INVALID_INPUT + 256);
                assert_eq!(out, 17.0);
                assert!(!message(&d).is_empty());
                // SAFETY: null pointers are explicitly accepted and reported as errors.
                assert_eq!(unsafe { function(0.5, 1.0, null_mut(), null_mut()) }, c::RM_SPECIAL_NULL_POINTER + 768);
            }
            for function in pairs {
                let mut out: $ty = 17.0;
                // SAFETY: the output is writable; null outputs are reported before the call.
                let code = unsafe { function(0.5, 1.0, &raw mut out, null_mut(), null_mut()) };
                assert_eq!(code, c::RM_SPECIAL_NULL_POINTER + 1024);
                assert_eq!(out, 17.0);
            }
            for line in include_str!("../../tests/data/bessel_zeros/zeros.tsv").lines().filter(|line| line.starts_with("bessel_")) {
                let fields: Vec<_> = line.split('\t').collect();
                let index = match fields[0] { "bessel_j_zero" | "bessel_j_zeros" => 0, "bessel_y_zero" => 1, "bessel_j_prime_zero" => 2, _ => panic!("unknown zero") };
                let (n, k) = (fields[1].parse().unwrap(), fields[2].parse().unwrap());
                let want: $ty = fields[3].parse().unwrap();
                let mut out: $ty = 0.0;
                // SAFETY: output is writable and detail is optional.
                assert_eq!(unsafe { zeros[index](n, k, &raw mut out, null_mut()) }, 0);
                let ulp = <$ty>::from_bits(want.to_bits() + 1) - want;
                assert!((out - want).abs() <= 4.0 * ulp, "{line}: {out}");
            }
            for function in zeros {
                for (n, k) in [(101, 1), (0, 0), (0, 1001)] {
                    let mut out: $ty = 17.0;
                    let mut d = detail();
                    // SAFETY: outputs are writable and disjoint.
                    let code = unsafe { function(n, k, &raw mut out, &raw mut d) };
                    assert_eq!(c::rm_special_error_kind(code), c::RM_SPECIAL_INVALID_INPUT);
                    assert!(message(&d).contains("not supported"));
                    assert_eq!(out, 17.0);
                }
            }
            let mut buffer: [$ty; 5] = [0.0; 5];
            // SAFETY: buffer has the declared capacity and detail is optional.
            assert_eq!(unsafe { $fill(3, buffer.as_mut_ptr(), 5, null_mut()) }, 0);
            for (i, value) in buffer.iter().enumerate() {
                let mut out: $ty = 0.0;
                // SAFETY: output is writable and detail is optional.
                assert_eq!(unsafe { zeros[0](3, u32::try_from(i).unwrap() + 1, &raw mut out, null_mut()) }, 0);
                assert_eq!(value.to_bits(), out.to_bits());
            }
            // SAFETY: the C boundary rejects null output buffers, including empty ones.
            assert_eq!(unsafe { $fill(0, null_mut(), 0, null_mut()) }, c::RM_SPECIAL_NULL_POINTER + 512);
            // SAFETY: null pointers are explicitly checked by the boundary.
            assert_eq!(unsafe { $fill(0, null_mut(), 1, null_mut()) }, c::RM_SPECIAL_NULL_POINTER + 512);
        }
    };
}

replay!(
    reference_f64,
    zeros_and_errors_f64,
    f64,
    [
        c::rm_special_bessel_j_nu,
        c::rm_special_bessel_y_nu,
        c::rm_special_bessel_i_nu,
        c::rm_special_bessel_k_nu,
        c::rm_special_bessel_i_nu_scaled,
        c::rm_special_bessel_k_nu_scaled
    ],
    [c::rm_special_bessel_jy_nu, c::rm_special_bessel_ik_nu],
    [
        c::rm_special_bessel_j_zero,
        c::rm_special_bessel_y_zero,
        c::rm_special_bessel_j_prime_zero
    ],
    c::rm_special_bessel_j_zeros
);

replay!(
    reference_f32,
    zeros_and_errors_f32,
    f32,
    [
        c::rm_special_bessel_j_nu_f32,
        c::rm_special_bessel_y_nu_f32,
        c::rm_special_bessel_i_nu_f32,
        c::rm_special_bessel_k_nu_f32,
        c::rm_special_bessel_i_nu_scaled_f32,
        c::rm_special_bessel_k_nu_scaled_f32
    ],
    [
        c::rm_special_bessel_jy_nu_f32,
        c::rm_special_bessel_ik_nu_f32
    ],
    [
        c::rm_special_bessel_j_zero_f32,
        c::rm_special_bessel_y_zero_f32,
        c::rm_special_bessel_j_prime_zero_f32
    ],
    c::rm_special_bessel_j_zeros_f32
);
