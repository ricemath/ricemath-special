//! The C bulk call: bit equality with the Rust bulk call (which tests/bulk.rs proves equal to the
//! plain call), bad rows, errors in the call itself, the name lookup, and four threads.

use core::ffi::{CStr, c_char};
use ricemath_special::bulk::{FUNCTION_COUNT, call_batch, function_info};
use ricemath_special_capi::{
    rm_special_call_batch, rm_special_function_arity, rm_special_function_count,
    rm_special_function_id,
};
use std::thread;

type TestResult = Result<(), Box<dyn core::error::Error>>;

fn column(seed: usize, n: usize) -> Vec<f64> {
    let special = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        f64::NAN,
        f64::INFINITY,
        -1e300,
        1e-300,
        2.5,
    ];
    (0..n)
        .map(|k| {
            if k % 4 == 0 {
                special
                    .get((k / 4 + seed) % special.len())
                    .copied()
                    .unwrap_or(0.0)
            } else {
                // A Weyl sequence over [-5, 40): call arguments, not expected values.
                let t = (f64::from(u32::try_from(k * (seed + 3)).unwrap_or(0))
                    * 0.618_033_988_749_894_9)
                    % 1.0;
                -5.0 + 45.0 * t
            }
        })
        .collect()
}

fn c_call(function: usize, cols: &[Vec<f64>], out: &mut [f64], status: &mut [i32]) -> i32 {
    let ptrs: Vec<*const f64> = cols.iter().map(Vec::as_ptr).collect();
    let outs = [out.as_mut_ptr()];
    // SAFETY: the columns, the output and the status all have `out.len()` entries.
    unsafe {
        rm_special_call_batch(
            i32::try_from(function).unwrap_or(-1),
            out.len(),
            ptrs.len(),
            ptrs.as_ptr(),
            1,
            outs.as_ptr(),
            status.as_mut_ptr(),
        )
    }
}

#[test]
fn every_function_has_the_bits_of_the_plain_call() -> TestResult {
    assert_eq!(
        usize::try_from(rm_special_function_count())?,
        FUNCTION_COUNT
    );
    for id in 0..FUNCTION_COUNT {
        let info = function_info(id).ok_or("id")?;
        assert_eq!(
            usize::try_from(rm_special_function_arity(i32::try_from(id)?))?,
            info.inputs.len()
        );
        let cols: Vec<Vec<f64>> = (0..info.inputs.len()).map(|j| column(j, 61)).collect();
        let (mut out, mut status) = (vec![0.0; 61], vec![0; 61]);
        assert_eq!(c_call(id, &cols, &mut out, &mut status), 0, "{}", info.name);
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let (mut want, mut want_status) = (vec![0.0; 61], vec![0; 61]);
        call_batch(id, &refs, &mut [&mut want[..]], &mut want_status)?;
        for k in 0..61 {
            assert_eq!(out[k].to_bits(), want[k].to_bits(), "{} row {k}", info.name);
            assert_eq!(status[k], want_status[k], "{} row {k}", info.name);
            assert_eq!(status[k] != 0, out[k].is_nan() && status[k] != 0);
        }
    }
    Ok(())
}

#[test]
fn a_bad_row_gives_nan_and_a_status_and_the_others_are_unchanged() -> TestResult {
    let id = id_of(c"erf")?;
    let clean = vec![vec![0.1, 0.2, 0.3, 0.4]];
    let mut bad = clean.clone();
    bad[0][2] = f64::NAN;
    let (mut a, mut sa) = (vec![0.0; 4], vec![0; 4]);
    let (mut b, mut sb) = (vec![0.0; 4], vec![0; 4]);
    assert_eq!(c_call(id, &clean, &mut a, &mut sa), 0);
    assert_eq!(c_call(id, &bad, &mut b, &mut sb), 0);
    assert!(b[2].is_nan() && sb[2] != 0);
    for k in [0, 1, 3] {
        assert_eq!(a[k].to_bits(), b[k].to_bits());
        assert_eq!(sb[k], 0);
    }
    Ok(())
}

fn id_of(name: &CStr) -> Result<usize, Box<dyn core::error::Error>> {
    let mut id = -7;
    // SAFETY: name is NUL-terminated and id is writable.
    let code = unsafe { rm_special_function_id(name.as_ptr(), &raw mut id) };
    assert_eq!(code, 0);
    Ok(usize::try_from(id)?)
}

#[test]
fn the_name_lookup_gives_the_id_or_an_error_and_writes_nothing() -> TestResult {
    assert_eq!(
        id_of(c"erf")?,
        ricemath_special::bulk::function_id("erf").ok_or("erf")?
    );
    let mut id = -7;
    // SAFETY: the name is NUL-terminated and id is writable.
    let code = unsafe { rm_special_function_id(c"no_such_function".as_ptr(), &raw mut id) };
    assert_ne!(code, 0);
    assert_eq!(id, -7);
    // SAFETY: a null name is allowed and checked.
    let code = unsafe { rm_special_function_id(core::ptr::null::<c_char>(), &raw mut id) };
    assert_eq!(code, 4);
    assert_eq!(id, -7);
    Ok(())
}

#[test]
fn an_error_in_the_call_writes_nothing() -> TestResult {
    let id = id_of(c"erf")?;
    let cols = vec![vec![0.5; 3]];
    let (mut out, mut status) = (vec![9.0; 3], vec![9; 3]);
    assert_ne!(c_call(FUNCTION_COUNT + 5, &cols, &mut out, &mut status), 0);
    assert_ne!(c_call(id, &[], &mut out, &mut status), 0);
    let two = vec![vec![0.5; 3], vec![0.5; 3]];
    assert_ne!(c_call(id, &two, &mut out, &mut status), 0);
    assert_eq!(out, vec![9.0; 3]);
    assert_eq!(status, vec![9; 3]);
    Ok(())
}

#[test]
fn four_parts_on_four_threads_equal_one_call() -> TestResult {
    let id = id_of(c"gamma_p")?;
    let n = 400;
    let cols: Vec<Vec<f64>> = (0..2).map(|j| column(j, n)).collect();
    let (mut whole, mut ws) = (vec![0.0; n], vec![0; n]);
    assert_eq!(c_call(id, &cols, &mut whole, &mut ws), 0);
    let (mut out, mut status) = (vec![0.0; n], vec![0; n]);
    thread::scope(|s| {
        let parts = out.chunks_mut(100).zip(status.chunks_mut(100)).enumerate();
        for (p, (o, st)) in parts {
            let cols = &cols;
            s.spawn(move || {
                let part: Vec<Vec<f64>> = cols
                    .iter()
                    .map(|c| c[p * 100..(p + 1) * 100].to_vec())
                    .collect();
                assert_eq!(c_call(id, &part, o, st), 0);
            });
        }
    });
    for k in 0..n {
        assert_eq!(out[k].to_bits(), whole[k].to_bits());
        assert_eq!(status[k], ws[k]);
    }
    Ok(())
}
