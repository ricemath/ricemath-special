//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_special::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// The same as `run` for a function that has NaN as a permitted input and result: its documentation says that NaN goes
/// through. A panic and an infinite input that gives NaN still fail.
fn run_nan<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        let text = format!("{value:?}");
        assert!(
            a.iter().any(|x| x.is_nan()) || !text.contains("NaN"),
            "{name}{a:?} gave {text}"
        );
    }
}

/// A call that a check runs.
type Call<'a, R, E> = Box<dyn FnOnce() -> Result<R, E> + 'a>;

/// The check that a sweep applies to each call: its name, its arguments and the call.
type Check<R, E> = fn(&str, &[f64], Call<'_, R, E>);

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    check: Check<R, E>,
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    check(name, &a, Box::new(|| call(a)));
                }
            }
        }
    }
}

fn plain<R: Debug, E: Debug>(name: &str, a: &[f64], call: Call<'_, R, E>) {
    run(name, a, call);
}

fn nan_through<R: Debug, E: Debug>(name: &str, a: &[f64], call: Call<'_, R, E>) {
    run_nan(name, a, call);
}

/// A function with a bare number as result. NaN is permitted in the result and the input. A panic still fails.
fn undefined<R: Debug, E: Debug>(name: &str, a: &[f64], call: Call<'_, R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    assert!(result.is_ok(), "panic in {name}{a:?}");
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),*) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),*], plain, |[$($a),*]| $call);)+
    };
}

/// For the functions that have NaN as a permitted input and result.
macro_rules! sweeps_nan {
    ($($name:ident($($a:ident = $good:expr),*) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),*], nan_through, |[$($a),*]| $call);)+
    };
}

/// For the functions that return a bare number, so that NaN is the only way to say that the value is undefined.
macro_rules! sweeps_undefined {
    ($($name:ident($($a:ident = $good:expr),*) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),*], undefined, |[$($a),*]| $call);)+
    };
}

/// Whole-number arguments: 0, -1 and the smallest and the largest value of the type.
macro_rules! whole {
    ($($name:ident($v:ident: $t:ident) => $call:expr;)+) => {
        $({
            let mut values: Vec<i64> = vec![0, -1, i64::from($t::MIN), i64::from($t::MAX)];
            values.retain(|v| $t::try_from(*v).is_ok());
            for v in values {
                let $v = $t::try_from(v).unwrap();
                run(stringify!($name), &[], || $call);
            }
        })+
    };
}

#[test]
fn special_values_in_each_float_argument_part_1() {
    sweeps! {
        airy_ai(x = 0.5) => airy::airy_ai::<f64>(x);
        airy_aip(x = 0.5) => airy::airy_aip::<f64>(x);
        airy_bi(x = 0.5) => airy::airy_bi::<f64>(x);
        airy_bip(x = 0.5) => airy::airy_bip::<f64>(x);
        airy_aie(x = 0.5) => airy::airy_aie::<f64>(x);
        airy_aipe(x = 0.5) => airy::airy_aipe::<f64>(x);
        airy_bie(x = 0.5) => airy::airy_bie::<f64>(x);
        airy_bipe(x = 0.5) => airy::airy_bipe::<f64>(x);
        airy(x = 0.5) => airy::airy::<f64>(x);
        airy_scaled(x = 0.5) => airy::airy_scaled::<f64>(x);
        bessel_jn(x = 0.5) => bessel::bessel_jn::<f64>(2, x);
        bessel_j0(x = 0.5) => bessel::bessel_j0::<f64>(x);
        bessel_j1(x = 0.5) => bessel::bessel_j1::<f64>(x);
        bessel_yn(x = 0.5) => bessel::bessel_yn::<f64>(2, x);
        bessel_y0(x = 0.5) => bessel::bessel_y0::<f64>(x);
        bessel_y1(x = 0.5) => bessel::bessel_y1::<f64>(x);
        bessel_in(x = 0.5) => bessel::bessel_in::<f64>(2, x);
        bessel_ine(x = 0.5) => bessel::bessel_ine::<f64>(2, x);
        bessel_i0(x = 0.5) => bessel::bessel_i0::<f64>(x);
        bessel_i1(x = 0.5) => bessel::bessel_i1::<f64>(x);
        bessel_i0e(x = 0.5) => bessel::bessel_i0e::<f64>(x);
        bessel_i1e(x = 0.5) => bessel::bessel_i1e::<f64>(x);
        bessel_kn(x = 0.5) => bessel::bessel_kn::<f64>(2, x);
        bessel_kne(x = 0.5) => bessel::bessel_kne::<f64>(2, x);
        bessel_k0(x = 0.5) => bessel::bessel_k0::<f64>(x);
        bessel_k1(x = 0.5) => bessel::bessel_k1::<f64>(x);
        bessel_k0e(x = 0.5) => bessel::bessel_k0e::<f64>(x);
        bessel_k1e(x = 0.5) => bessel::bessel_k1e::<f64>(x);
        spherical_bessel_j(x = 0.5) => bessel::spherical_bessel_j::<f64>(2, x);
        spherical_bessel_y(x = 0.5) => bessel::spherical_bessel_y::<f64>(2, x);
        bessel_i_nu(nu = 0.5, x = 0.5) => bessel_real::bessel_i_nu::<f64>(nu, x);
        bessel_i_nu_scaled(nu = 0.5, x = 0.5) => bessel_real::bessel_i_nu_scaled::<f64>(nu, x);
        bessel_k_nu(nu = 0.5, x = 0.5) => bessel_real::bessel_k_nu::<f64>(nu, x);
        bessel_k_nu_scaled(nu = 0.5, x = 0.5) => bessel_real::bessel_k_nu_scaled::<f64>(nu, x);
        bessel_ik_nu(nu = 0.5, x = 0.5) => bessel_real::bessel_ik_nu::<f64>(nu, x);
        bessel_j_nu(nu = 0.5, x = 0.5) => bessel_real::bessel_j_nu::<f64>(nu, x);
        bessel_y_nu(nu = 0.5, x = 0.5) => bessel_real::bessel_y_nu::<f64>(nu, x);
        bessel_jy_nu(nu = 0.5, x = 0.5) => bessel_real::bessel_jy_nu::<f64>(nu, x);
        bessel_j_zero() => bessel_zeros::bessel_j_zero::<f64>(2, 2);
        bessel_y_zero() => bessel_zeros::bessel_y_zero::<f64>(2, 2);
        bessel_j_prime_zero() => bessel_zeros::bessel_j_prime_zero::<f64>(2, 2);
        beta(a = 0.5, b = 0.5) => beta::<f64>(a, b);
        ln_beta(a = 0.5, b = 0.5) => ln_beta::<f64>(a, b);
        beta_inc_inv(a = 0.5, b = 0.5, p = 0.5) => beta_inc_inv::<f64>(a, b, p);
        chi2_cdf(x = 0.5, k = 0.5) => distributions::chi2_cdf::<f64>(x, k);
        chi2_sf(x = 0.5, k = 0.5) => distributions::chi2_sf::<f64>(x, k);
        chi_square_quantile(p = 0.5, k = 0.5) => distributions::chi_square_quantile::<f64>(p, k);
        chi_square_quantile_upper(q = 0.5, k = 0.5) => distributions::chi_square_quantile_upper::<f64>(q, k);
        gamma_dist_cdf(x = 0.5, shape = 0.5, scale = 0.5) => distributions::gamma_dist_cdf::<f64>(x, shape, scale);
        gamma_dist_sf(x = 0.5, shape = 0.5, scale = 0.5) => distributions::gamma_dist_sf::<f64>(x, shape, scale);
        gamma_dist_quantile(p = 0.5, shape = 0.5, scale = 0.5) => distributions::gamma_dist_quantile::<f64>(p, shape, scale);
        poisson_cdf(k = 2.0, mean = 3.0) => distributions::poisson_cdf::<f64>(k, mean);
        poisson_sf(k = 2.0, mean = 3.0) => distributions::poisson_sf::<f64>(k, mean);
        student_t_sf(t = 0.5, df = 0.5) => distributions::student_t_sf::<f64>(t, df);
        student_t_ppf(p = 0.5, df = 0.5) => distributions::student_t_ppf::<f64>(p, df);
    }
}

#[test]
fn special_values_in_each_float_argument_part_2() {
    sweeps! {
        student_t_two_sided_quantile(confidence = 0.5, df = 0.5) => distributions::student_t_two_sided_quantile::<f64>(confidence, df);
        f_quantile(p = 0.5, d1 = 0.5, d2 = 0.5) => distributions::f_quantile::<f64>(p, d1, d2);
        f_quantile_upper(q = 0.5, d1 = 0.5, d2 = 0.5) => distributions::f_quantile_upper::<f64>(q, d1, d2);
        binomial_sf(k = 2.0, n = 5.0, p = 0.5) => distributions::binomial_sf::<f64>(k, n, p);
        neg_binomial_cdf(k = 2.0, r = 3.0, p = 0.5) => distributions::neg_binomial_cdf::<f64>(k, r, p);
        erf(x = 0.5) => erf::<f64>(x);
        erfc(x = 0.5) => erfc::<f64>(x);
        erf_inv(p = 0.5) => erf_inv::<f64>(p);
        erfc_inv(q = 0.5) => erfc_inv::<f64>(q);
        normal_quantile(p = 0.5) => erf_inv::normal_quantile::<f64>(p);
        normal_quantile_upper(q = 0.5) => erf_inv::normal_quantile_upper::<f64>(q);
        ln_normal_quantile(ln_p = -0.7) => erf_inv::ln_normal_quantile::<f64>(ln_p);
        erfcx(x = 0.5) => erfcx::<f64>(x);
        dawson(x = 0.5) => dawson::<f64>(x);
        erfi(x = 0.5) => erfcx::erfi::<f64>(x);
        ln_erfc(x = 0.5) => erfcx::ln_erfc::<f64>(x);
        normal_cdf(x = 0.5) => erfcx::normal_cdf::<f64>(x);
        ln_normal_cdf(x = 0.5) => erfcx::ln_normal_cdf::<f64>(x);
        expint_ein(x = 0.5) => expint_ei::expint_ein::<f64>(x);
        expint_ei(x = 0.5) => expint_ei::expint_ei::<f64>(x);
        expint_ei_scaled(x = 0.5) => expint_ei::expint_ei_scaled::<f64>(x);
        log_integral(x = 0.5) => expint_ei::log_integral::<f64>(x);
        log_integral_offset(x = 3.0) => expint_ei::log_integral_offset::<f64>(x);
        faddeeva_w(re = 0.5, im = 0.5) => faddeeva::faddeeva_w::<f64>(re, im);
        erf_complex(re = 0.5, im = 0.5) => faddeeva::erf_complex::<f64>(re, im);
        erfc_complex(re = 0.5, im = 0.5) => faddeeva::erfc_complex::<f64>(re, im);
        erfi_complex(re = 0.5, im = 0.5) => faddeeva::erfi_complex::<f64>(re, im);
        voigt_profile(x = 0.5, sigma = 0.5, gamma = 0.5) => faddeeva::voigt_profile::<f64>(x, sigma, gamma);
        voigt_profile_dx(x = 0.5, sigma = 0.5, gamma = 0.5) => faddeeva::voigt_profile_dx::<f64>(x, sigma, gamma);
        voigt_profile_dsigma(x = 0.5, sigma = 0.5, gamma = 0.5) => faddeeva::voigt_profile_dsigma::<f64>(x, sigma, gamma);
        voigt_profile_dgamma(x = 0.5, sigma = 0.5, gamma = 0.5) => faddeeva::voigt_profile_dgamma::<f64>(x, sigma, gamma);
        fresnel_c(x = 0.5) => fresnel::fresnel_c::<f64>(x);
        fresnel_s(x = 0.5) => fresnel::fresnel_s::<f64>(x);
        fresnel(x = 0.5) => fresnel::fresnel::<f64>(x);
        fresnel_f(x = 0.5) => fresnel::fresnel_f::<f64>(x);
        fresnel_g(x = 0.5) => fresnel::fresnel_g::<f64>(x);
        gamma(x = 0.5) => gamma::<f64>(x);
        ln_gamma(x = 0.5) => ln_gamma::<f64>(x);
        gamma_sign(x = 0.5) => gamma_sign::<f64>(x);
        gamma_p_inv(a = 0.5, p = 0.5) => gamma_p_inv::<f64>(a, p);
        gamma_q_inv(a = 0.5, q = 0.5) => gamma_q_inv::<f64>(a, q);
        gamma_ratio(a = 0.5, b = 0.5) => gamma_ratio::<f64>(a, b);
        pochhammer(x = 0.5, n = 0.5) => pochhammer::<f64>(x, n);
        binomial(n = 0.5, k = 0.5) => gamma_ratio::binomial::<f64>(n, k);
        ln_binomial(n = 0.5, k = 0.5) => gamma_ratio::ln_binomial::<f64>(n, k);
        ln_pochhammer(x = 0.5, n = 0.5) => gamma_ratio::ln_pochhammer::<f64>(x, n);
        hyp2f1(a = 0.5, b = 0.5, c = 0.5, x = 0.5) => hyp2f1::hyp2f1::<f64>(a, b, c, x);
        hyp2f1_regularized(a = 0.5, b = 0.5, c = 0.5, x = 0.5) => hyp2f1::hyp2f1_regularized::<f64>(a, b, c, x);
        beta_inc(a = 0.5, b = 0.5, x = 0.5) => beta_inc::<f64>(a, b, x);
        beta_inc_c(a = 0.5, b = 0.5, x = 0.5) => incomplete_beta::beta_inc_c::<f64>(a, b, x);
        student_t_cdf(df = 0.5, t = 0.5) => incomplete_beta::student_t_cdf::<f64>(df, t);
        f_cdf(d1 = 0.5, d2 = 0.5, x = 0.5) => incomplete_beta::f_cdf::<f64>(d1, d2, x);
        f_sf(d1 = 0.5, d2 = 0.5, x = 0.5) => incomplete_beta::f_sf::<f64>(d1, d2, x);
        binomial_cdf(k = 2.0, n = 5.0, p = 0.5) => incomplete_beta::binomial_cdf::<f64>(k, n, p);
        expint_en(x = 0.5) => incomplete_gamma::expint_en::<f64>(2, x);
    }
}

#[test]
fn special_values_in_each_float_argument_part_3() {
    sweeps! {
        expint_e1(x = 0.5) => incomplete_gamma::expint_e1::<f64>(x);
        gamma_p(a = 0.5, x = 0.5) => gamma_p::<f64>(a, x);
        gamma_q(a = 0.5, x = 0.5) => gamma_q::<f64>(a, x);
        lambert_w0(x = 0.5) => lambert_w::lambert_w0::<f64>(x);
        lambert_wm1(x = -0.2) => lambert_w::lambert_wm1::<f64>(x);
        lambert_w0_branch(p = 0.5) => lambert_w::lambert_w0_branch::<f64>(p);
        lambert_wm1_branch(p = 0.2) => lambert_w::lambert_wm1_branch::<f64>(p);
        lambert_w0_prime(x = 0.5) => lambert_w::lambert_w0_prime::<f64>(x);
        lambert_wm1_prime(x = -0.2) => lambert_w::lambert_wm1_prime::<f64>(x);
        lambert_w0_prime_branch(p = 0.5) => lambert_w::lambert_w0_prime_branch::<f64>(p);
        lambert_wm1_prime_branch(p = 0.2) => lambert_w::lambert_wm1_prime_branch::<f64>(p);
        wright_omega(x = 0.5) => lambert_w::wright_omega::<f64>(x);
        wright_omega_prime(x = 0.5) => lambert_w::wright_omega_prime::<f64>(x);
        digamma(x = 0.5) => digamma::<f64>(x);
        trigamma(x = 0.5) => trigamma::<f64>(x);
        polygamma(x = 0.5) => polygamma::polygamma::<f64>(2, x);
        hurwitz_zeta(s = 2.0, q = 1.0) => polygamma::hurwitz_zeta::<f64>(s, q);
        zeta(s = 0.5) => polygamma::zeta::<f64>(s);
        zetac(s = 0.5) => polygamma::zetac::<f64>(s);
        dilog(x = 0.5) => polygamma::dilog::<f64>(x);
        dirichlet_eta(s = 0.5) => polygamma::dirichlet_eta::<f64>(s);
        polylog(s = 0.5, x = 0.5) => polylog::polylog::<f64>(s, x);
        fermi_dirac(s = 0.5, x = 0.5) => polylog::fermi_dirac::<f64>(s, x);
        fermi_dirac_minus_half(x = 0.5) => polylog::fermi_dirac_minus_half::<f64>(x);
        fermi_dirac_half(x = 0.5) => polylog::fermi_dirac_half::<f64>(x);
        fermi_dirac_three_halves(x = 0.5) => polylog::fermi_dirac_three_halves::<f64>(x);
        bose_einstein(s = 2.0, x = -1.0) => polylog::bose_einstein::<f64>(s, x);
        log1mexp(x = -1.0) => stable::log1mexp::<f64>(x);
        logsubexp(a = 0.5, b = 0.5) => stable::logsubexp::<f64>(a, b);
        logit(p = 0.5) => stable::logit::<f64>(p);
        powm1(x = 0.5, y = 0.5) => stable::powm1::<f64>(x, y);
        sqrt1pm1(x = 0.5) => stable::sqrt1pm1::<f64>(x);
        log1pmx(x = 0.5) => stable::log1pmx::<f64>(x);
        struve_h0(x = 0.5) => struve::struve_h0::<f64>(x);
        struve_h1(x = 0.5) => struve::struve_h1::<f64>(x);
        struve_l0(x = 0.5) => struve::struve_l0::<f64>(x);
        struve_l1(x = 0.5) => struve::struve_l1::<f64>(x);
        sin_integral(x = 0.5) => trig_integrals::sin_integral::<f64>(x);
        sin_integral_si(x = 0.5) => trig_integrals::sin_integral_si::<f64>(x);
        cos_integral(x = 0.5) => trig_integrals::cos_integral::<f64>(x);
        cos_integral_cin(x = 0.5) => trig_integrals::cos_integral_cin::<f64>(x);
        sinh_integral(x = 0.5) => trig_integrals::sinh_integral::<f64>(x);
        cosh_integral(x = 0.5) => trig_integrals::cosh_integral::<f64>(x);
        sin_cos_integral(x = 0.5) => trig_integrals::sin_cos_integral::<f64>(x);
        trig_integral_f(x = 0.5) => trig_integrals::trig_integral_f::<f64>(x);
        trig_integral_g(x = 0.5) => trig_integrals::trig_integral_g::<f64>(x);
        zeta_complex(re = 0.5, im = 0.5) => zeta_complex::zeta_complex::<f64>(re, im);
        hurwitz_zeta_complex(re = 0.5, im = 0.5, a = 0.5) => zeta_complex::hurwitz_zeta_complex::<f64>(re, im, a);
        riemann_siegel_theta(t = 0.5) => zeta_complex::riemann_siegel_theta::<f64>(t);
        hardy_z(t = 0.5) => zeta_complex::hardy_z::<f64>(t);
        gram_point() => zeta_complex::gram_point::<f64>(2);
        zeta_zero() => zeta_complex::zeta_zero::<f64>(2);
        stieltjes_gamma() => zeta_complex::stieltjes_gamma::<f64>(2);
    }
}

#[test]
fn nan_through_functions_keep_nan_only_for_nan_input() {
    sweeps_nan! {
        log1pexp(x = 0.5) => Ok::<_, Error>(stable::log1pexp::<f64>(x));
        logaddexp(a = 0.5, b = 0.5) => Ok::<_, Error>(stable::logaddexp::<f64>(a, b));
        expit(x = 0.5) => Ok::<_, Error>(stable::expit::<f64>(x));
        log_expit(x = 0.5) => Ok::<_, Error>(stable::log_expit::<f64>(x));
        entr(x = 0.5) => Ok::<_, Error>(stable::entr::<f64>(x));
        sinc(x = 0.5) => Ok::<_, Error>(stable::sinc::<f64>(x));
        sinc_pi(x = 0.5) => Ok::<_, Error>(stable::sinc_pi::<f64>(x));
        exprel(x = 0.5) => Ok::<_, Error>(stable::exprel::<f64>(x));
        hypot3(x = 0.5, y = 0.5, z = 0.5) => Ok::<_, Error>(stable::hypot3::<f64>(x, y, z));
    }
}

// Reason: these functions return a bare number and have no error value. The documentation of `cosm1` gives NaN for NaN; for
// `xlogy`, `xlog1py` and `rel_entr` it says "x ln y" and the like, which is undefined for a negative argument and for
// infinity against infinity, so NaN is the result there.
#[test]
fn undefined_result_is_nan_for_bare_number_functions() {
    sweeps_undefined! {
        cosm1(x = 0.5) => Ok::<_, Error>(stable::cosm1::<f64>(x));
        xlogy(x = 0.5, y = 0.5) => Ok::<_, Error>(stable::xlogy::<f64>(x, y));
        xlog1py(x = 0.5, y = 0.5) => Ok::<_, Error>(stable::xlog1py::<f64>(x, y));
        rel_entr(x = 0.5, y = 0.5) => Ok::<_, Error>(stable::rel_entr::<f64>(x, y));
    }
}

#[test]
fn whole_number_arguments() {
    whole! {
        bessel_jn(v: i32) => bessel::bessel_jn::<f64>(v, 0.5);
        bessel_yn(v: i32) => bessel::bessel_yn::<f64>(v, 0.5);
        bessel_in(v: i32) => bessel::bessel_in::<f64>(v, 0.5);
        bessel_ine(v: i32) => bessel::bessel_ine::<f64>(v, 0.5);
        bessel_kn(v: i32) => bessel::bessel_kn::<f64>(v, 0.5);
        bessel_kne(v: i32) => bessel::bessel_kne::<f64>(v, 0.5);
        spherical_bessel_j(v: u32) => bessel::spherical_bessel_j::<f64>(v, 0.5);
        spherical_bessel_y(v: u32) => bessel::spherical_bessel_y::<f64>(v, 0.5);
        bessel_j_zero(v: u32) => bessel_zeros::bessel_j_zero::<f64>(v, 2);
        bessel_j_zero(v: u32) => bessel_zeros::bessel_j_zero::<f64>(2, v);
        bessel_y_zero(v: u32) => bessel_zeros::bessel_y_zero::<f64>(v, 2);
        bessel_y_zero(v: u32) => bessel_zeros::bessel_y_zero::<f64>(2, v);
        bessel_j_prime_zero(v: u32) => bessel_zeros::bessel_j_prime_zero::<f64>(v, 2);
        bessel_j_prime_zero(v: u32) => bessel_zeros::bessel_j_prime_zero::<f64>(2, v);
        expint_en(v: u32) => incomplete_gamma::expint_en::<f64>(v, 0.5);
        polygamma(v: u32) => polygamma::polygamma::<f64>(v, 0.5);
        gram_point(v: i32) => zeta_complex::gram_point::<f64>(v);
        zeta_zero(v: u32) => zeta_complex::zeta_zero::<f64>(v);
        stieltjes_gamma(v: u32) => zeta_complex::stieltjes_gamma::<f64>(v);
    }
}

#[test]
fn hypergeometric_functions_of_three_arguments() {
    sweeps! {
        hyp1f1(a = 1.0, b = 2.0, x = 0.5) => hyp1f1::hyp1f1(a, b, x);
        hyp1f1_regularized(a = 1.0, b = 2.0, x = 0.5) => hyp1f1::hyp1f1_regularized(a, b, x);
        ln_hyp1f1(a = 1.0, b = 2.0, x = 0.5) => hyp1f1::ln_hyp1f1(a, b, x);
        hyperu(a = 1.0, b = 2.0, x = 0.5) => hyperu_call(a, b, x);
    }
}

fn hyperu_call(a: f64, b: f64, x: f64) -> Result<f64, Error> {
    hyp1f1::hyperu(a, b, x)
}

#[test]
fn dirichlet_functions() {
    let chi = zeta_complex::DirichletCharacter::new(5, 1).unwrap();
    sweeps! {
        dirichlet_l(re = 2.0, im = 0.5) => zeta_complex::dirichlet_l::<f64>(re, im, &chi);
    }
    for q in [0, 1, 2, 5, 1000, 1001, u32::MAX] {
        for n in [0, 1, 2, 4, 5, 999, u32::MAX] {
            run("dirichlet_character_info", &[], || {
                zeta_complex::DirichletCharacter::new(q, n).map(|c| {
                    (
                        c.is_principal(),
                        c.is_even(),
                        c.order(),
                        c.conductor(),
                        c.modulus(),
                    )
                })
            });
            if let Ok(c) = zeta_complex::DirichletCharacter::new(q, n) {
                for m in [0, 1, 2, u32::MAX] {
                    let value = c.value::<f64>(m);
                    assert!(
                        !value.0.is_nan() && !value.1.is_nan(),
                        "dirichlet_character_value({q}, {n}, {m}) gave {value:?}"
                    );
                }
            }
        }
    }
}

/// A function that fills a list from the number of an order.
type Zeros = fn(&mut [f64]) -> Result<(), Error>;

type Fill = fn(f64, &mut [f64]) -> Result<(), Error>;

#[test]
fn functions_that_fill_a_list() {
    let fills: [(&str, Fill); 6] = [
        ("bessel_j_fill", bessel::bessel_j_fill::<f64>),
        ("bessel_y_fill", bessel::bessel_y_fill::<f64>),
        ("bessel_i_fill", bessel::bessel_i_fill::<f64>),
        ("bessel_ie_fill", bessel::bessel_ie_fill::<f64>),
        ("bessel_k_fill", bessel::bessel_k_fill::<f64>),
        ("bessel_ke_fill", bessel::bessel_ke_fill::<f64>),
    ];
    for (name, fill) in fills {
        for x in SPECIAL.into_iter().chain([0.5, 100.0]) {
            for length in [0, 1, 4] {
                let mut out = vec![0.0; length];
                run(name, &[x], || fill(x, &mut out).map(|()| out.clone()));
            }
        }
    }
    let zeros: [(&str, Zeros); 4] = [
        ("airy_ai_zeros", airy::airy_ai_zeros::<f64>),
        ("airy_aip_zeros", airy::airy_aip_zeros::<f64>),
        ("airy_bi_zeros", airy::airy_bi_zeros::<f64>),
        ("airy_bip_zeros", airy::airy_bip_zeros::<f64>),
    ];
    for (name, zero) in zeros {
        for length in [0, 1, 3] {
            let mut out = vec![0.0; length];
            run(name, &[], || zero(&mut out).map(|()| out.clone()));
        }
    }
    for n in [0, 1, 2, u32::MAX] {
        for length in [0, 1, 3] {
            let mut out = vec![0.0; length];
            run("bessel_j_zeros", &[], || {
                bessel_zeros::bessel_j_zeros::<f64>(n, &mut out).map(|()| out.clone())
            });
        }
    }
}

#[test]
fn lists_that_are_empty_or_of_a_wrong_length() {
    for x in SPECIAL {
        for y in SPECIAL {
            let list = [x, y];
            run_nan("logsumexp", &list, || {
                Ok::<_, Error>(stable::logsumexp(&list))
            });
            run("logsumexp_weighted", &list, || {
                stable::logsumexp_weighted(&list, &list)
            });
            run("logsumexp_weighted", &list, || {
                stable::logsumexp_weighted(&list, &list[..1])
            });
            run("logsumexp_weighted", &list, || {
                stable::logsumexp_weighted(&list[..1], &list)
            });
        }
    }
    let none: [f64; 0] = [];
    run_nan("logsumexp", &[], || {
        Ok::<_, Error>(stable::logsumexp(&none))
    });
    run("logsumexp_weighted", &[], || {
        stable::logsumexp_weighted(&none, &none)
    });
    run("logsumexp_weighted", &[], || {
        stable::logsumexp_weighted(&none, &[1.0])
    });
}

#[test]
fn bulk_calls_with_wrong_shapes() {
    let erf = bulk::function_id("erf").unwrap();
    assert!(bulk::function_id("").is_none() && bulk::function_info(usize::MAX).is_none());
    assert_eq!(bulk::function_info(erf).unwrap().inputs.len(), 1);
    assert!(erf < bulk::FUNCTION_COUNT);
    for function in [erf, usize::MAX] {
        let x = [0.5, f64::NAN, f64::INFINITY];
        // (input columns, output columns, length of an input, length of an output, length of the status list)
        for (n_in, n_out, in_len, out_len, status_len) in [
            (1, 1, 3, 3, 3),
            (0, 1, 3, 3, 3),
            (2, 1, 3, 3, 3),
            (1, 0, 3, 3, 3),
            (1, 1, 2, 2, 2),
            (1, 1, 0, 0, 0),
            (1, 1, 3, 2, 3),
            (1, 1, 3, 3, 2),
        ] {
            let column = vec![x[0]; in_len];
            let inputs: Vec<&[f64]> = (0..n_in).map(|_| column.as_slice()).collect();
            let mut data = vec![vec![0.0; out_len]; n_out];
            let mut outputs: Vec<&mut [f64]> = data.iter_mut().map(Vec::as_mut_slice).collect();
            let mut status = vec![0_i32; status_len];
            run("call_batch", &[], || {
                bulk::call_batch(function, &inputs, &mut outputs, &mut status)
            });
        }
        let mut stats = num_core::bulk::BulkStatistics::default();
        run("call_batch_stats", &[], || {
            bulk::call_batch_stats(function, &[&x[..]], 3, 0, None, None, &mut stats)
        });
        run("call_batch_stats", &[], || {
            bulk::call_batch_stats(function, &[], 3, 0, None, None, &mut stats)
        });
        let mut small = [0.0; 1];
        run("call_batch_stats", &[], || {
            bulk::call_batch_stats(
                function,
                &[&x[..]],
                3,
                u64::MAX,
                Some(&mut small[..]),
                None,
                &mut stats,
            )
        });
    }
    for code in [
        bulk::STATUS_INVALID_INPUT,
        bulk::STATUS_NO_VALUE,
        bulk::STATUS_NO_CONVERGENCE,
    ] {
        assert!(code > bulk::STATUS_OK);
    }
}

// not here: error_kind: only in the C library (capi/include); its Rust twin `bulk::status_code` is used by the bulk calls above
// not here: error_kind_name: only in the C library (capi/include); it names a status code and takes no number
// not here: function_arity: only in the C library (capi/include); the Rust call is `bulk::function_info(id).inputs.len()`, tested above
// not here: function_count: only in the C library (capi/include); the Rust constant `bulk::FUNCTION_COUNT` is compared above
// not here: function_name: only in the C library (capi/include); it copies the text of `bulk::function_info(id).name`
// not here: version: only in the C library (capi/include); it gives a fixed text and takes no argument
// not here: note_text: only in the C library (capi/include); it gives a fixed text for a note number
// not here: summary_init: only in the C library (capi/include); the Rust type is `RunningSummary::new` of the shared number crate
// not here: summary_merge: only in the C library (capi/include); the Rust type is `RunningSummary` of the shared number crate
// not here: summary_values_get: only in the C library (capi/include); it reads a `RunningSummary` of the shared number crate
// not here: bulk_stats_merge: only in the C library (capi/include); the Rust type is `BulkStatistics` of the shared number crate
