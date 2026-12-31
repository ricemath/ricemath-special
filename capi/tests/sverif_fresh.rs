//! Independent fresh oracle rows replayed through every scoped C symbol in both types.
use ricemath_special_capi as capi;
use std::collections::BTreeSet;

macro_rules! dispatch {
    ($name:ident, $ty:ty, $($core:ident => $export:ident($($arg:expr),+));+ $(;)?) => {
        fn $name(function: &str, a: &[$ty], order: u32) -> $ty {
            let mut out = <$ty>::NAN;
            let status = match function {
                $(stringify!($core) => {
                    // SAFETY: out is aligned writable storage; null detail is allowed by the ABI.
                    unsafe { capi::$export($($arg(a, order),)+ &raw mut out, core::ptr::null_mut()) }
                },)+
                _ => panic!("unknown scoped symbol {function}"),
            };
            assert_eq!(status, 0, "{function}");
            out
        }
    };
}

fn first<T: Copy>(a: &[T], _: u32) -> T {
    match a {
        [x, ..] => *x,
        _ => std::process::abort(),
    }
}
fn second<T: Copy>(a: &[T], _: u32) -> T {
    match a {
        [_, x, ..] => *x,
        _ => std::process::abort(),
    }
}
fn third<T: Copy>(a: &[T], _: u32) -> T {
    match a {
        [_, _, x, ..] => *x,
        _ => std::process::abort(),
    }
}
fn integer<T>(_: &[T], order: u32) -> u32 {
    order
}

dispatch! { call_f64, f64,
    beta => rm_special_beta(first, second);
    beta_inc => rm_special_beta_inc(first, second, third);
    beta_inc_c => rm_special_beta_inc_c(first, second, third);
    beta_inc_inv => rm_special_beta_inc_inv(first, second, third);
    binomial => rm_special_binomial(first, second);
    binomial_cdf => rm_special_binomial_cdf(first, second, third);
    dawson => rm_special_dawson(first);
    digamma => rm_special_digamma(first);
    dilog => rm_special_dilog(first);
    dirichlet_eta => rm_special_dirichlet_eta(first);
    erf => rm_special_erf(first);
    erf_inv => rm_special_erf_inv(first);
    erfc => rm_special_erfc(first);
    erfc_inv => rm_special_erfc_inv(first);
    erfcx => rm_special_erfcx(first);
    erfi => rm_special_erfi(first);
    expint_e1 => rm_special_expint_e1(first);
    expint_en => rm_special_expint_en(integer, second);
    f_cdf => rm_special_f_cdf(first, second, third);
    f_sf => rm_special_f_sf(first, second, third);
    gamma => rm_special_gamma(first);
    gamma_p => rm_special_gamma_p(first, second);
    gamma_p_inv => rm_special_gamma_p_inv(first, second);
    gamma_q => rm_special_gamma_q(first, second);
    gamma_q_inv => rm_special_gamma_q_inv(first, second);
    gamma_ratio => rm_special_gamma_ratio(first, second);
    gamma_sign => rm_special_gamma_sign(first);
    hurwitz_zeta => rm_special_hurwitz_zeta(first, second);
    ln_beta => rm_special_ln_beta(first, second);
    ln_binomial => rm_special_ln_binomial(first, second);
    ln_erfc => rm_special_ln_erfc(first);
    ln_gamma => rm_special_ln_gamma(first);
    ln_normal_cdf => rm_special_ln_normal_cdf(first);
    ln_normal_quantile => rm_special_ln_normal_quantile(first);
    ln_pochhammer => rm_special_ln_pochhammer(first, second);
    normal_cdf => rm_special_normal_cdf(first);
    normal_quantile => rm_special_normal_quantile(first);
    normal_quantile_upper => rm_special_normal_quantile_upper(first);
    pochhammer => rm_special_pochhammer(first, second);
    polygamma => rm_special_polygamma(integer, second);
    student_t_cdf => rm_special_student_t_cdf(first, second);
    trigamma => rm_special_trigamma(first);
    zeta => rm_special_zeta(first);
    zetac => rm_special_zetac(first);
}

dispatch! { call_f32, f32,
    beta => rm_special_beta_f32(first, second);
    beta_inc => rm_special_beta_inc_f32(first, second, third);
    beta_inc_c => rm_special_beta_inc_c_f32(first, second, third);
    beta_inc_inv => rm_special_beta_inc_inv_f32(first, second, third);
    binomial => rm_special_binomial_f32(first, second);
    binomial_cdf => rm_special_binomial_cdf_f32(first, second, third);
    dawson => rm_special_dawson_f32(first);
    digamma => rm_special_digamma_f32(first);
    dilog => rm_special_dilog_f32(first);
    dirichlet_eta => rm_special_dirichlet_eta_f32(first);
    erf => rm_special_erf_f32(first);
    erf_inv => rm_special_erf_inv_f32(first);
    erfc => rm_special_erfc_f32(first);
    erfc_inv => rm_special_erfc_inv_f32(first);
    erfcx => rm_special_erfcx_f32(first);
    erfi => rm_special_erfi_f32(first);
    expint_e1 => rm_special_expint_e1_f32(first);
    expint_en => rm_special_expint_en_f32(integer, second);
    f_cdf => rm_special_f_cdf_f32(first, second, third);
    f_sf => rm_special_f_sf_f32(first, second, third);
    gamma => rm_special_gamma_f32(first);
    gamma_p => rm_special_gamma_p_f32(first, second);
    gamma_p_inv => rm_special_gamma_p_inv_f32(first, second);
    gamma_q => rm_special_gamma_q_f32(first, second);
    gamma_q_inv => rm_special_gamma_q_inv_f32(first, second);
    gamma_ratio => rm_special_gamma_ratio_f32(first, second);
    gamma_sign => rm_special_gamma_sign_f32(first);
    hurwitz_zeta => rm_special_hurwitz_zeta_f32(first, second);
    ln_beta => rm_special_ln_beta_f32(first, second);
    ln_binomial => rm_special_ln_binomial_f32(first, second);
    ln_erfc => rm_special_ln_erfc_f32(first);
    ln_gamma => rm_special_ln_gamma_f32(first);
    ln_normal_cdf => rm_special_ln_normal_cdf_f32(first);
    ln_normal_quantile => rm_special_ln_normal_quantile_f32(first);
    ln_pochhammer => rm_special_ln_pochhammer_f32(first, second);
    normal_cdf => rm_special_normal_cdf_f32(first);
    normal_quantile => rm_special_normal_quantile_f32(first);
    normal_quantile_upper => rm_special_normal_quantile_upper_f32(first);
    pochhammer => rm_special_pochhammer_f32(first, second);
    polygamma => rm_special_polygamma_f32(integer, second);
    student_t_cdf => rm_special_student_t_cdf_f32(first, second);
    trigamma => rm_special_trigamma_f32(first);
    zeta => rm_special_zeta_f32(first);
    zetac => rm_special_zetac_f32(first);
}

#[test]
fn all_44_c_symbols_replay_independent_fresh_rows() {
    let mut covered = BTreeSet::new();
    for line in include_str!("../../tests/sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: Vec<_> = line.split('\t').collect();
        let a: Vec<f64> = c[1..4]
            .iter()
            .filter(|v| **v != "-")
            .map(|v| v.parse().unwrap())
            .collect();
        let b: Vec<f32> = c[1..4]
            .iter()
            .filter(|v| **v != "-")
            .map(|v| v.parse().unwrap())
            .collect();
        let order = if matches!(c[0], "expint_en" | "polygamma") {
            c[1].parse::<f64>().unwrap().to_string().parse().unwrap()
        } else {
            0
        };
        let oracle: f64 = c[4].parse().unwrap();
        let k: f64 = c[7].parse().unwrap();
        for (y, epsilon, col) in [
            (call_f64(c[0], &a, order), f64::EPSILON, 5),
            (
                f64::from(call_f32(c[0], &b, order)),
                f64::from(f32::EPSILON),
                6,
            ),
        ] {
            let scale: f64 = c[col].parse().unwrap();
            assert!(
                (y - oracle).abs() <= k * epsilon * scale,
                "{}: {y} vs {oracle}",
                c[0]
            );
            covered.insert((c[0], col));
        }
    }
    assert_eq!(covered.len(), 88);
}
