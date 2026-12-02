//! Numbered C ABI calls for all special functions, with no host callbacks.
//! One instance is for one thread; a Rust panic is a trap. The module allocates its lists.
#![expect(
    clippy::cast_possible_truncation,
    reason = "ABI addresses are wasm32 offsets; native tests do not dereference them"
)]
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_special::Float;
use ricemath_special_capi::{RmSpecialErrorDetail, error_code, fault_of};

/// Function names in the fixture plan order; each name is nul-terminated.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 21] = [
    c"beta", c"beta_inc", c"beta_inc_inv", c"dawson", c"digamma", c"erf", c"erf_inv",
    c"erfc", c"erfc_inv", c"erfcx", c"gamma", c"gamma_p", c"gamma_p_inv", c"gamma_q",
    c"gamma_q_inv", c"gamma_ratio", c"gamma_sign", c"ln_beta", c"ln_gamma", c"pochhammer", c"trigamma",
];
/// Core argument names in C signature order for each function number.
#[rustfmt::skip]
pub const ARGUMENT_NAMES: [&[&str]; 21] = [
    &["a", "b"], &["a", "b", "x"], &["a", "b", "p"], &["x"], &["x"], &["x"], &["p"],
    &["x"], &["q"], &["x"], &["x"], &["a", "x"], &["a", "p"], &["a", "x"], &["a", "q"],
    &["a", "b"], &["x"], &["a", "b"], &["x"], &["x", "n"], &["x"],
];
/// Unknown function number or incorrect argument count.
pub const RM_SPECIAL_WASM_BAD_CALL: i32 = 100;

/// Failure of dispatch or of the selected core function.
#[derive(Debug)]
pub enum CallError {
    /// Invalid number or argument count.
    BadCall(&'static str),
    /// Error returned by the core function.
    Core(ricemath_special::Error),
}

/// Calls a numbered function with arguments rounded to `T`, replacing `out` on success.
///
/// # Errors
/// Returns `BadCall` for an invalid number or count, or `Core` for a core error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), CallError> {
    let names = ARGUMENT_NAMES
        .get(function as usize)
        .ok_or(CallError::BadCall("unknown function number"))?;
    if args.len() != names.len() {
        return Err(CallError::BadCall("wrong argument count"));
    }
    let result = match (function, args) {
        (0, [a, b]) => ricemath_special::beta::beta(T::from_f64(*a), T::from_f64(*b)),
        (1, [a, b, x]) => ricemath_special::incomplete_beta::beta_inc(
            T::from_f64(*a),
            T::from_f64(*b),
            T::from_f64(*x),
        ),
        (2, [a, b, x]) => ricemath_special::beta_inc_inv::beta_inc_inv(
            T::from_f64(*a),
            T::from_f64(*b),
            T::from_f64(*x),
        ),
        (3, [a]) => ricemath_special::erfcx::dawson(T::from_f64(*a)),
        (4, [a]) => ricemath_special::polygamma::digamma(T::from_f64(*a)),
        (5, [a]) => ricemath_special::erf::erf(T::from_f64(*a)),
        (6, [a]) => ricemath_special::erf_inv::erf_inv(T::from_f64(*a)),
        (7, [a]) => ricemath_special::erf::erfc(T::from_f64(*a)),
        (8, [a]) => ricemath_special::erf_inv::erfc_inv(T::from_f64(*a)),
        (9, [a]) => ricemath_special::erfcx::erfcx(T::from_f64(*a)),
        (10, [a]) => ricemath_special::gamma::gamma(T::from_f64(*a)),
        (11, [a, b]) => {
            ricemath_special::incomplete_gamma::gamma_p(T::from_f64(*a), T::from_f64(*b))
        }
        (12, [a, b]) => ricemath_special::gamma_inv::gamma_p_inv(T::from_f64(*a), T::from_f64(*b)),
        (13, [a, b]) => {
            ricemath_special::incomplete_gamma::gamma_q(T::from_f64(*a), T::from_f64(*b))
        }
        (14, [a, b]) => ricemath_special::gamma_inv::gamma_q_inv(T::from_f64(*a), T::from_f64(*b)),
        (15, [a, b]) => {
            ricemath_special::gamma_ratio::gamma_ratio(T::from_f64(*a), T::from_f64(*b))
        }
        (16, [a]) => ricemath_special::gamma::gamma_sign(T::from_f64(*a)),
        (17, [a, b]) => ricemath_special::beta::ln_beta(T::from_f64(*a), T::from_f64(*b)),
        (18, [a]) => ricemath_special::gamma::ln_gamma(T::from_f64(*a)),
        (19, [a, b]) => ricemath_special::gamma_ratio::pochhammer(T::from_f64(*a), T::from_f64(*b)),
        (20, [a]) => ricemath_special::polygamma::trigamma(T::from_f64(*a)),
        _ => return Err(CallError::BadCall("wrong argument count")),
    }
    .map_err(CallError::Core)?;
    out.clear();
    out.push(result.to_f64());
    Ok(())
}

fn empty_detail() -> RmSpecialErrorDetail {
    RmSpecialErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
struct State {
    args: Vec<f64>,
    results: Vec<f64>,
    detail: RmSpecialErrorDetail,
}
std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        args: Vec::new(), results: Vec::new(), detail: empty_detail(),
    });
}
fn args_ptr(count: u32) -> *mut f64 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.args.clear();
        s.args.resize(count as usize, 0.0);
        s.args.as_mut_ptr()
    })
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let State {
            args,
            results,
            detail,
        } = &mut *s.borrow_mut();
        results.clear();
        *detail = match call::<T>(function, args, results) {
            Ok(()) => empty_detail(),
            Err(CallError::Core(e)) => {
                let names = ARGUMENT_NAMES
                    .get(function as usize)
                    .copied()
                    .unwrap_or(&[]);
                let f = fault_of(&e, names);
                debug_assert_eq!(f.detail().code, error_code(&e, names));
                f.detail()
            }
            Err(CallError::BadCall(reason)) => {
                let mut d = empty_detail();
                d.code = RM_SPECIAL_WASM_BAD_CALL;
                for (out, b) in d.reason.iter_mut().take(127).zip(reason.bytes()) {
                    *out = c_char::from_ne_bytes([b]);
                }
                d
            }
        };
        detail.code
    })
}
/// Allocates and zeros `count` f64 arguments; returns their memory address.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_wasm_args(count: u32) -> u32 {
    args_ptr(count) as usize as u32
}
/// Runs a numbered function in f64 precision.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Runs a numbered function in f32 precision, widening the result to f64.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Returns the address of the last call's f64 results.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_wasm_result_ptr() -> u32 {
    STATE.with(|s| s.borrow().results.as_ptr() as usize as u32)
}
/// Returns one on success, zero after a failed call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_wasm_result_len() -> u32 {
    STATE.with(|s| u32::try_from(s.borrow().results.len()).unwrap_or(0))
}
/// Returns the address of the last call's 208-byte error detail.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_wasm_detail_ptr() -> u32 {
    STATE.with(|s| core::ptr::from_ref(&s.borrow().detail) as usize as u32)
}
/// Returns the number of callable functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_wasm_function_count() -> u32 {
    21
}
/// Returns a nul-terminated function name, or zero for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_wasm_function_name(function: u32) -> u32 {
    FUNCTION_NAMES
        .get(function as usize)
        .map_or(0, |n| n.as_ptr() as usize as u32)
}
fn kind_name(code: i32) -> *const c_char {
    if code == RM_SPECIAL_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        ricemath_special_capi::rm_special_error_kind_name(code)
    }
}
/// Returns the nul-terminated error kind name, including `bad_call` for code 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_wasm_kind_name(code: i32) -> u32 {
    kind_name(code) as usize as u32
}
/// Returns the nul-terminated core library version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_wasm_version() -> u32 {
    ricemath_special_capi::rm_special_version() as usize as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_special as core_math;

    macro_rules! check {
        ($id:literal, $f:ident, $($x:ident),+) => {
            #[test]
            fn $f() {
                for value in [0.231_234_567_89, 0.714_567_891_23] {
                    $(let $x = value;)+
                    let mut out = vec![99.0, 98.0];
                    assert!(call::<f64>($id, &[$($x),+], &mut out).is_ok());
                    assert_eq!(out.len(), 1);
                    assert_eq!(out.first().map(|v| v.to_bits()),
                        core_math::$f::<f64>($($x),+).ok().map(f64::to_bits));
                    assert!(call::<f32>($id, &[$($x),+], &mut out).is_ok());
                    assert_eq!(out.len(), 1);
                    assert_eq!(out.first().map(|v| v.to_bits()),
                        core_math::$f::<f32>($(<f32 as Float>::from_f64($x)),+)
                            .ok().map(|v| f64::from(v).to_bits()));
                }
            }
        };
    }
    check!(0, beta, a, b);
    check!(1, beta_inc, a, b, x);
    check!(2, beta_inc_inv, a, b, x);
    check!(3, dawson, a);
    check!(4, digamma, a);
    check!(5, erf, a);
    check!(6, erf_inv, a);
    check!(7, erfc, a);
    check!(8, erfc_inv, a);
    check!(9, erfcx, a);
    check!(10, gamma, a);
    check!(11, gamma_p, a, b);
    check!(12, gamma_p_inv, a, b);
    check!(13, gamma_q, a, b);
    check!(14, gamma_q_inv, a, b);
    check!(15, gamma_ratio, a, b);
    check!(16, gamma_sign, a);
    check!(17, ln_beta, a, b);
    check!(18, ln_gamma, a);
    check!(19, pochhammer, a, b);
    check!(20, trigamma, a);

    fn set_args(values: &[f64]) {
        let ptr = args_ptr(u32::try_from(values.len()).unwrap_or(0));
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            assert_eq!(ptr, s.args.as_mut_ptr());
            s.args.copy_from_slice(values);
        });
    }

    #[test]
    fn core_errors_and_success_replace_state() {
        set_args(&[2.5, f64::NAN]);
        assert_eq!(run::<f64>(11), 513);
        let e = core_math::gamma_p(2.5, f64::NAN).err();
        assert!(e.is_some());
        let Some(e) = e else { return };
        STATE.with(|s| {
            let s = s.borrow();
            assert_eq!(s.results.len(), 0);
            assert_eq!(s.detail, fault_of(&e, &["a", "x"]).detail());
            assert_eq!(
                s.detail.field.first().copied(),
                Some(c_char::from_ne_bytes(*b"x"))
            );
        });
        set_args(&[-3.0]);
        assert_eq!(run::<f64>(10), 2);
        STATE.with(|s| {
            assert_eq!(s.borrow().results.len(), 0);
            assert_eq!(s.borrow().detail.field, [0; 32]);
        });
        set_args(&[0.5]);
        assert_eq!(run::<f64>(10), 0);
        STATE.with(|s| {
            assert_eq!(s.borrow().detail, empty_detail());
            assert_eq!(s.borrow().results.len(), 1);
        });
        assert_eq!(run::<f32>(10), 0);
        STATE.with(|s| {
            assert_eq!(
                s.borrow().results,
                vec![f64::from(core_math::gamma(0.5_f32).unwrap_or(0.0))]
            );
        });
    }

    #[test]
    fn bad_calls_clear_results_and_record_reason() {
        for (id, args, reason) in [
            (21, vec![0.5], "unknown function number"),
            (10, vec![0.5, 0.5], "wrong argument count"),
            (1, vec![0.5, 0.5], "wrong argument count"),
        ] {
            set_args(&[0.5]);
            assert_eq!(run::<f64>(10), 0);
            set_args(&args);
            assert_eq!(run::<f64>(id), 100);
            STATE.with(|s| {
                let s = s.borrow();
                assert_eq!(s.results.len(), 0);
                assert_eq!(s.detail.code, 100);
                assert_eq!(s.detail.field, [0; 32]);
                let text: Vec<u8> = s
                    .detail
                    .reason
                    .iter()
                    .map(|c| c.to_ne_bytes()[0])
                    .take_while(|&b| b != 0)
                    .collect();
                assert_eq!(text, reason.as_bytes());
            });
        }
    }

    #[test]
    fn names_follow_fixture_plan_and_metadata_matches() {
        let fixture = include_str!("../../tests/fixtures.rs");
        let plan = fixture
            .split("const PLAN: [&str; 21] = [")
            .nth(1)
            .and_then(|s| s.split("];").next())
            .unwrap_or("");
        let names: Vec<_> = plan
            .lines()
            .filter_map(|l| {
                l.trim()
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix("\","))
            })
            .collect();
        assert_eq!(
            FUNCTION_NAMES.map(|n| n.to_str().unwrap_or("")),
            names.as_slice()
        );
        assert_eq!(rm_special_wasm_function_count(), 21);
        assert_eq!(rm_special_wasm_function_name(21), 0);
        assert_eq!(kind_name(100), c"bad_call".as_ptr());
        assert_eq!(
            kind_name(513),
            ricemath_special_capi::rm_special_error_kind_name(513)
        );
        assert_eq!(
            rm_special_wasm_version(),
            ricemath_special_capi::rm_special_version() as usize as u32
        );
        assert_eq!(env!("CARGO_PKG_VERSION"), core_math::VERSION);
        assert_eq!(size_of::<RmSpecialErrorDetail>(), 208);
    }
}
