#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_special as core_math;

    #[test]
    fn all_calls_match_core_bits_in_both_precisions() {
        macro_rules! check {
            ($id:literal, $f:ident, $($x:expr),+) => {{
                let args = [$($x),+];
                let mut out = vec![99.0, 98.0];
                assert!(call::<f64>($id, &args, &mut out).is_ok());
                assert_eq!(out.len(), 1);
                assert_eq!(out.first().map(|v| v.to_bits()),
                    core_math::$f::<f64>($($x),+).ok().map(f64::to_bits));
                assert!(call::<f32>($id, &args, &mut out).is_ok());
                assert_eq!(out.len(), 1);
                assert_eq!(out.first().map(|v| v.to_bits()),
                    core_math::$f::<f32>($(<f32 as Float>::from_f64($x)),+)
                        .ok().map(|v| f64::from(v).to_bits()));
            }};
        }
        check!(0, beta, 0.23123456789, 0.23123456789);
        check!(0, beta, 0.71456789123, 0.71456789123);
        check!(1, beta_inc, 0.23123456789, 0.23123456789, 0.23123456789);
        check!(1, beta_inc, 0.71456789123, 0.71456789123, 0.71456789123);
        check!(2, beta_inc_inv, 0.23123456789, 0.23123456789, 0.23123456789);
        check!(2, beta_inc_inv, 0.71456789123, 0.71456789123, 0.71456789123);
        check!(3, dawson, 0.23123456789);
        check!(3, dawson, 0.71456789123);
        check!(4, digamma, 0.23123456789);
        check!(4, digamma, 0.71456789123);
        check!(5, erf, 0.23123456789);
        check!(5, erf, 0.71456789123);
        check!(6, erf_inv, 0.23123456789);
        check!(6, erf_inv, 0.71456789123);
        check!(7, erfc, 0.23123456789);
        check!(7, erfc, 0.71456789123);
        check!(8, erfc_inv, 0.23123456789);
        check!(8, erfc_inv, 0.71456789123);
        check!(9, erfcx, 0.23123456789);
        check!(9, erfcx, 0.71456789123);
        check!(10, gamma, 0.23123456789);
        check!(10, gamma, 0.71456789123);
        check!(11, gamma_p, 0.23123456789, 0.23123456789);
        check!(11, gamma_p, 0.71456789123, 0.71456789123);
        check!(12, gamma_p_inv, 0.23123456789, 0.23123456789);
        check!(12, gamma_p_inv, 0.71456789123, 0.71456789123);
        check!(13, gamma_q, 0.23123456789, 0.23123456789);
        check!(13, gamma_q, 0.71456789123, 0.71456789123);
        check!(14, gamma_q_inv, 0.23123456789, 0.23123456789);
        check!(14, gamma_q_inv, 0.71456789123, 0.71456789123);
        check!(15, gamma_ratio, 0.23123456789, 0.23123456789);
        check!(15, gamma_ratio, 0.71456789123, 0.71456789123);
        check!(16, gamma_sign, 0.23123456789);
        check!(16, gamma_sign, 0.71456789123);
        check!(17, ln_beta, 0.23123456789, 0.23123456789);
        check!(17, ln_beta, 0.71456789123, 0.71456789123);
        check!(18, ln_gamma, 0.23123456789);
        check!(18, ln_gamma, 0.71456789123);
        check!(19, pochhammer, 0.23123456789, 0.23123456789);
        check!(19, pochhammer, 0.71456789123, 0.71456789123);
        check!(20, trigamma, 0.23123456789);
        check!(20, trigamma, 0.71456789123);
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
        let Err(e) = core_math::gamma_p(2.5, f64::NAN) else { return assert!(false) };
        STATE.with(|s| {
            let s = s.borrow();
            assert!(s.results.is_empty());
            assert_eq!(s.detail, fault_of(&e, &["a", "x"]).detail());
            assert_eq!(s.detail.field.first().copied(), Some(b'x'.into()));
        });
        set_args(&[-3.0]);
        assert_eq!(run::<f64>(10), 2);
        STATE.with(|s| {
            assert!(s.borrow().results.is_empty());
            assert_eq!(s.borrow().detail.field, [0; 32]);
        });
        set_args(&[0.5]);
        assert_eq!(run::<f64>(10), 0);
        STATE.with(|s| {
            assert_eq!(s.borrow().detail, empty_detail());
            assert_eq!(s.borrow().results.len(), 1);
        });
        assert_eq!(run::<f32>(10), 0);
        STATE.with(|s| assert_eq!(s.borrow().results,
            vec![f64::from(core_math::gamma(0.5_f32).unwrap_or(0.0))]));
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
                assert!(s.results.is_empty());
                assert_eq!(s.detail.code, 100);
                assert_eq!(s.detail.field, [0; 32]);
                let text: Vec<u8> = s.detail.reason.iter().map(|c| c.to_ne_bytes()[0])
                    .take_while(|&b| b != 0).collect();
                assert_eq!(text, reason.as_bytes());
            });
        }
    }

    #[test]
    fn names_follow_fixture_plan_and_metadata_matches() {
        let fixture = include_str!("../../tests/fixtures.rs");
        let plan = fixture.split("const PLAN: [&str; 21] = [").nth(1)
            .and_then(|s| s.split("]; ".trim()).next()).unwrap_or("");
        let names: Vec<_> = plan.lines().filter_map(|l| l.trim().strip_prefix('"')
            .and_then(|s| s.strip_suffix("\","))).collect();
        assert_eq!(FUNCTION_NAMES.map(|n| n.to_str().unwrap_or("")), names.as_slice());
        assert_eq!(rm_special_wasm_function_count(), 21);
        assert_eq!(rm_special_wasm_function_name(21), 0);
        assert_eq!(kind_name(100), c"bad_call".as_ptr());
        assert_eq!(kind_name(513), ricemath_special_capi::rm_special_error_kind_name(513));
        assert_eq!(rm_special_wasm_version(), ricemath_special_capi::rm_special_version() as usize as u32);
        assert_eq!(env!("CARGO_PKG_VERSION"), core_math::VERSION);
        assert_eq!(core::mem::size_of::<RmSpecialErrorDetail>(), 208);
    }
}
