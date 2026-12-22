//! Numbered C ABI calls for all special functions, with no host callbacks.
//! One instance is for one thread; a Rust panic is a trap. The module allocates its lists.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_special::Float;
use ricemath_special_capi::{RmSpecialErrorDetail, fault_of};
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
// One registry keeps names, arities, dispatch and bit-equivalence tests together.
macro_rules! functions {
    ($(($id:literal, $name:literal, $module:ident, $f:ident, $($arg:ident),+));+ ;
     after_order: $(($tid:literal, $tname:literal, $tmodule:ident, $tf:ident, $($targ:ident),+));+ $(;)?) => {
        /// Function names in fixture plan order, each nul-terminated.
        pub const FUNCTION_NAMES: [&CStr; 48] = [$($name),+, c"expint_en", c"polygamma", $($tname),+];
        /// Core argument names in C signature order for each number.
        pub const ARGUMENT_NAMES: [&[&str]; 48] = [$(&[$(stringify!($arg)),+]),+, &["n", "x"], &["n", "x"], $(&[$(stringify!($targ)),+]),+];
        /// Calls a numbered function, rounding arguments to `T` and replacing `out` on success.
        ///
        /// # Errors
        /// Returns `BadCall` for an invalid number or count, or `Core` for a core error.
        pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), CallError> {
            let names = ARGUMENT_NAMES.get(function as usize)
                .ok_or(CallError::BadCall("unknown function number"))?;
            if args.len() != names.len() {
                return Err(CallError::BadCall("wrong argument count"));
            }
            let result = match (function, args) {
                (42 | 43, [n, x]) => {
                    let n = checked_order(*n).map_err(CallError::Core)?;
                    if function == 42 {
                        ricemath_special::incomplete_gamma::expint_en(n, T::from_f64(*x))
                    } else {
                        ricemath_special::polygamma::polygamma(n, T::from_f64(*x))
                    }
                }
                $(($id, [$($arg),+]) => ricemath_special::$module::$f($(T::from_f64(*$arg)),+),)+
                $(($tid, [$($targ),+]) => ricemath_special::$tmodule::$tf($(T::from_f64(*$targ)),+),)+
                _ => return Err(CallError::BadCall("wrong argument count")),
            }.map_err(CallError::Core)?;
            out.clear();
            out.push(result.to_f64());
            Ok(())
        }
        #[cfg(test)]
        mod dispatch_tests {
            use super::*;
            $(#[test]
            fn $f() {
                for value in [0.231_234_567_89, 0.714_567_891_23] {
                    let mut values = [value, value + 0.05, value + 0.1].into_iter();
                    $(let $arg = if stringify!($arg) == "ln_p" { -value } else if stringify!($arg) == "s" { value + 2.0 } else if stringify!($arg) == "k" { 0.0 } else if stringify!($arg) == "n" { 2.0 } else { values.next().unwrap_or(0.0) };)+
                    let mut out = vec![99.0, 98.0];
                    assert!(call::<f64>($id, &[$($arg),+], &mut out).is_ok());
                    assert_eq!(out.len(), 1);
                    assert_eq!(out.first().map(|v| v.to_bits()),
                        ricemath_special::$module::$f::<f64>($($arg),+).ok().map(f64::to_bits));
                    assert!(call::<f32>($id, &[$($arg),+], &mut out).is_ok());
                    assert_eq!(out.len(), 1);
                    assert_eq!(out.first().map(|v| v.to_bits()),
                        ricemath_special::$module::$f::<f32>($(<f32 as Float>::from_f64($arg)),+)
                            .ok().map(|v| f64::from(v).to_bits()));
                }
            })+
        }
    };
}
functions! {
    (0, c"beta", beta, beta, a, b);
    (1, c"beta_inc", incomplete_beta, beta_inc, a, b, x);
    (2, c"beta_inc_inv", beta_inc_inv, beta_inc_inv, a, b, p);
    (3, c"dawson", erfcx, dawson, x);
    (4, c"digamma", polygamma, digamma, x);
    (5, c"erf", erf, erf, x);
    (6, c"erf_inv", erf_inv, erf_inv, p);
    (7, c"erfc", erf, erfc, x);
    (8, c"erfc_inv", erf_inv, erfc_inv, q);
    (9, c"erfcx", erfcx, erfcx, x);
    (10, c"gamma", gamma, gamma, x);
    (11, c"gamma_p", incomplete_gamma, gamma_p, a, x);
    (12, c"gamma_p_inv", gamma_inv, gamma_p_inv, a, p);
    (13, c"gamma_q", incomplete_gamma, gamma_q, a, x);
    (14, c"gamma_q_inv", gamma_inv, gamma_q_inv, a, q);
    (15, c"gamma_ratio", gamma_ratio, gamma_ratio, a, b);
    (16, c"gamma_sign", gamma, gamma_sign, x);
    (17, c"ln_beta", beta, ln_beta, a, b);
    (18, c"ln_gamma", gamma, ln_gamma, x);
    (19, c"pochhammer", gamma_ratio, pochhammer, x, n);
    (20, c"trigamma", polygamma, trigamma, x);
    (21, c"erfi", erfcx, erfi, x);
    (22, c"ln_erfc", erfcx, ln_erfc, x);
    (23, c"normal_cdf", erfcx, normal_cdf, x);
    (24, c"ln_normal_cdf", erfcx, ln_normal_cdf, x);
    (25, c"normal_quantile", erf_inv, normal_quantile, p);
    (26, c"normal_quantile_upper", erf_inv, normal_quantile_upper, q);
    (27, c"ln_normal_quantile", erf_inv, ln_normal_quantile, ln_p);
    (28, c"binomial", gamma_ratio, binomial, n, k);
    (29, c"ln_binomial", gamma_ratio, ln_binomial, n, k);
    (30, c"ln_pochhammer", gamma_ratio, ln_pochhammer, x, n);
    (31, c"beta_inc_c", incomplete_beta, beta_inc_c, a, b, x);
    (32, c"student_t_cdf", incomplete_beta, student_t_cdf, df, t);
    (33, c"f_cdf", incomplete_beta, f_cdf, d1, d2, x);
    (34, c"f_sf", incomplete_beta, f_sf, d1, d2, x);
    (35, c"binomial_cdf", incomplete_beta, binomial_cdf, k, n, p);
    (36, c"expint_e1", incomplete_gamma, expint_e1, x);
    (37, c"hurwitz_zeta", polygamma, hurwitz_zeta, s, q);
    (38, c"zeta", polygamma, zeta, s);
    (39, c"zetac", polygamma, zetac, s);
    (40, c"dilog", polygamma, dilog, x);
    (41, c"dirichlet_eta", polygamma, dirichlet_eta, s);
    after_order:
    (44, c"struve_h0", struve, struve_h0, x);
    (45, c"struve_h1", struve, struve_h1, x);
    (46, c"struve_l0", struve, struve_l0, x);
    (47, c"struve_l1", struve, struve_l1, x);
}
fn checked_order(n: f64) -> Result<u32, ricemath_special::Error> {
    if !n.is_finite() || n < 0.0 || n > f64::from(u32::MAX) || n - Float::floor(n) > 0.0 {
        return Err(ricemath_special::Error::InvalidInput {
            name: "n",
            reason: "must be a whole order in range",
        });
    }
    if n == 0.0 {
        return Ok(0);
    }
    n.to_string()
        .parse()
        .map_err(|_| ricemath_special::Error::InvalidInput {
            name: "n",
            reason: "must be a whole order in range",
        })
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
                fault_of(&e, names).detail()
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
// The ABI uses wasm32 offsets. Native callers keep the same low address bits
// for metadata checks and must not dereference the returned offsets.
fn wasm_address<T>(pointer: *const T) -> u32 {
    let [a, b, c, d, ..] = (pointer as usize).to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}
macro_rules! exports {
    ($($doc:literal, $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $value:expr);+ $(;)?) => {
        $(#[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $value })+
    };
}
exports! {
    "Allocates and zeros f64 arguments; returns their address.",
    rm_special_wasm_args(count: u32) -> u32, wasm_address(args_ptr(count));
    "Runs a numbered function in f64 precision.",
    rm_special_wasm_call(function: u32) -> i32, run::<f64>(function);
    "Runs in f32 precision, widening the result to f64.",
    rm_special_wasm_call_f32(function: u32) -> i32, run::<f32>(function);
    "Returns the address of the last call's f64 results.",
    rm_special_wasm_result_ptr() -> u32, STATE.with(|s| wasm_address(s.borrow().results.as_ptr()));
    "Returns one on success, zero after a failed call.",
    rm_special_wasm_result_len() -> u32, STATE.with(|s| u32::try_from(s.borrow().results.len()).unwrap_or(0));
    "Returns the address of the last call's 208-byte detail.",
    rm_special_wasm_detail_ptr() -> u32, STATE.with(|s| wasm_address(core::ptr::from_ref(&s.borrow().detail)));
    "Returns the number of callable functions.", rm_special_wasm_function_count() -> u32, 48;
    "Returns a nul-terminated function name, or zero for an unknown number.",
    rm_special_wasm_function_name(function: u32) -> u32,
    FUNCTION_NAMES.get(function as usize).map_or(0, |n| wasm_address(n.as_ptr()));
    "Returns the nul-terminated error kind name, including `bad_call` for code 100.",
    rm_special_wasm_kind_name(code: i32) -> u32, wasm_address(kind_name(code));
    "Returns the nul-terminated core library version.",
    rm_special_wasm_version() -> u32, wasm_address(ricemath_special_capi::rm_special_version());
}
fn kind_name(code: i32) -> *const c_char {
    if code == RM_SPECIAL_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        ricemath_special_capi::rm_special_error_kind_name(code)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_special as core_math;
    #[test]
    fn wasm_addresses_preserve_low_32_bits() {
        for (address, expected) in [
            (0, 0),
            (1, 1),
            (0x1234_5678, 0x1234_5678),
            (0xffff_ffff, u32::MAX),
            (usize::MAX, u32::MAX),
        ] {
            let pointer = core::ptr::without_provenance::<u8>(address);
            assert_eq!(wasm_address(pointer), expected);
        }
    }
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
            assert_eq!(s.detail.field.first().map(|c| c.to_ne_bytes()), Some(*b"x"));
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
            (48, vec![0.5], "unknown function number"),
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
            FUNCTION_NAMES[..21]
                .iter()
                .map(|n| n.to_str().unwrap_or(""))
                .collect::<Vec<_>>(),
            names.as_slice()
        );
        assert_eq!(rm_special_wasm_function_count(), 48);
        assert_eq!(rm_special_wasm_function_name(48), 0);
        // SAFETY: kind_name returns a static, null-terminated C string.
        let name = unsafe { core::ffi::CStr::from_ptr(kind_name(100)) };
        assert_eq!(name.to_bytes(), b"bad_call");
        assert_eq!(
            kind_name(513),
            ricemath_special_capi::rm_special_error_kind_name(513)
        );
        assert_eq!(
            rm_special_wasm_version(),
            wasm_address(ricemath_special_capi::rm_special_version())
        );
        assert_eq!(env!("CARGO_PKG_VERSION"), core_math::VERSION);
        assert_eq!(size_of::<RmSpecialErrorDetail>(), 208);
    }
}
