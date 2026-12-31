# Uncertainty forms for Airy, Bessel and distribution functions

The nominal value is obtained by the plain call without recomputation or rounding.
Independent measured inputs use first-order propagation: the standard deviation is
`hypot(df/dx_1 s_1, df/dx_2 s_2, ...)`. No external source text was read.

Airy and the low-order unscaled Bessel forms use analytic derivatives from the
definitions and recurrence relations already implemented in their modules. Remaining
scalar forms use checked central differences, including one-sided estimates at a
domain edge. A corner, discontinuity or nonfinite slope gives an unavailable error.

Integer Bessel orders and the real order of paired Bessel outputs are exact settings.
Poisson counts must have zero standard deviation: a positive deviation cannot yield
a slope on the discrete count domain. Paired outputs share one input and are correlated;
the returned uncertainties are their marginal standard deviations.

## airy_ai_u

Plain function: `airy::airy_ai`. Validation: `tests/uncertain_rest.rs::airy_ai_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## airy_aip_u

Plain function: `airy::airy_aip`. Validation: `tests/uncertain_rest.rs::airy_aip_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## airy_bi_u

Plain function: `airy::airy_bi`. Validation: `tests/uncertain_rest.rs::airy_bi_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## airy_bip_u

Plain function: `airy::airy_bip`. Validation: `tests/uncertain_rest.rs::airy_bip_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## airy_aie_u

Plain function: `airy::airy_aie`. Validation: `tests/uncertain_rest.rs::airy_aie_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## airy_aipe_u

Plain function: `airy::airy_aipe`. Validation: `tests/uncertain_rest.rs::airy_aipe_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## airy_bie_u

Plain function: `airy::airy_bie`. Validation: `tests/uncertain_rest.rs::airy_bie_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## airy_bipe_u

Plain function: `airy::airy_bipe`. Validation: `tests/uncertain_rest.rs::airy_bipe_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## airy_u

Plain function: `airy::airy`. Validation: `tests/uncertain_rest.rs::airy_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## airy_scaled_u

Plain function: `airy::airy_scaled`. Validation: `tests/uncertain_rest.rs::airy_scaled_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_jn_u

Plain function: `bessel::bessel_jn`. Validation: `tests/uncertain_rest.rs::bessel_jn_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_j0_u

Plain function: `bessel::bessel_j0`. Validation: `tests/uncertain_rest.rs::bessel_j0_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_j1_u

Plain function: `bessel::bessel_j1`. Validation: `tests/uncertain_rest.rs::bessel_j1_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_yn_u

Plain function: `bessel::bessel_yn`. Validation: `tests/uncertain_rest.rs::bessel_yn_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_y0_u

Plain function: `bessel::bessel_y0`. Validation: `tests/uncertain_rest.rs::bessel_y0_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_y1_u

Plain function: `bessel::bessel_y1`. Validation: `tests/uncertain_rest.rs::bessel_y1_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_in_u

Plain function: `bessel::bessel_in`. Validation: `tests/uncertain_rest.rs::bessel_in_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_ine_u

Plain function: `bessel::bessel_ine`. Validation: `tests/uncertain_rest.rs::bessel_ine_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_i0_u

Plain function: `bessel::bessel_i0`. Validation: `tests/uncertain_rest.rs::bessel_i0_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_i1_u

Plain function: `bessel::bessel_i1`. Validation: `tests/uncertain_rest.rs::bessel_i1_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_i0e_u

Plain function: `bessel::bessel_i0e`. Validation: `tests/uncertain_rest.rs::bessel_i0e_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_i1e_u

Plain function: `bessel::bessel_i1e`. Validation: `tests/uncertain_rest.rs::bessel_i1e_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_kn_u

Plain function: `bessel::bessel_kn`. Validation: `tests/uncertain_rest.rs::bessel_kn_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_kne_u

Plain function: `bessel::bessel_kne`. Validation: `tests/uncertain_rest.rs::bessel_kne_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_k0_u

Plain function: `bessel::bessel_k0`. Validation: `tests/uncertain_rest.rs::bessel_k0_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_k1_u

Plain function: `bessel::bessel_k1`. Validation: `tests/uncertain_rest.rs::bessel_k1_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_k0e_u

Plain function: `bessel::bessel_k0e`. Validation: `tests/uncertain_rest.rs::bessel_k0e_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_k1e_u

Plain function: `bessel::bessel_k1e`. Validation: `tests/uncertain_rest.rs::bessel_k1e_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## spherical_bessel_j_u

Plain function: `bessel::spherical_bessel_j`. Validation: `tests/uncertain_rest.rs::spherical_bessel_j_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## spherical_bessel_y_u

Plain function: `bessel::spherical_bessel_y`. Validation: `tests/uncertain_rest.rs::spherical_bessel_y_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_ik_nu_u

Plain function: `bessel_real::bessel_ik_nu`. Validation: `tests/uncertain_rest.rs::bessel_ik_nu_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## bessel_jy_nu_u

Plain function: `bessel_real::bessel_jy_nu`. Validation: `tests/uncertain_rest.rs::bessel_jy_nu_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## chi2_cdf_u

Plain function: `distributions::chi2_cdf`. Validation: `tests/uncertain_rest.rs::chi2_cdf_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## chi2_sf_u

Plain function: `distributions::chi2_sf`. Validation: `tests/uncertain_rest.rs::chi2_sf_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## chi_square_quantile_u

Plain function: `distributions::chi_square_quantile`. Validation: `tests/uncertain_rest.rs::chi_square_quantile_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## chi_square_quantile_upper_u

Plain function: `distributions::chi_square_quantile_upper`. Validation: `tests/uncertain_rest.rs::chi_square_quantile_upper_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## gamma_dist_cdf_u

Plain function: `distributions::gamma_dist_cdf`. Validation: `tests/uncertain_rest.rs::gamma_dist_cdf_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## gamma_dist_sf_u

Plain function: `distributions::gamma_dist_sf`. Validation: `tests/uncertain_rest.rs::gamma_dist_sf_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## gamma_dist_quantile_u

Plain function: `distributions::gamma_dist_quantile`. Validation: `tests/uncertain_rest.rs::gamma_dist_quantile_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## poisson_cdf_u

Plain function: `distributions::poisson_cdf`. Validation: `tests/uncertain_rest.rs::poisson_cdf_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## poisson_sf_u

Plain function: `distributions::poisson_sf`. Validation: `tests/uncertain_rest.rs::poisson_sf_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## student_t_sf_u

Plain function: `distributions::student_t_sf`. Validation: `tests/uncertain_rest.rs::student_t_sf_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## student_t_ppf_u

Plain function: `distributions::student_t_ppf`. Validation: `tests/uncertain_rest.rs::student_t_ppf_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## student_t_two_sided_quantile_u

Plain function: `distributions::student_t_two_sided_quantile`. Validation: `tests/uncertain_rest.rs::student_t_two_sided_quantile_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## f_quantile_u

Plain function: `distributions::f_quantile`. Validation: `tests/uncertain_rest.rs::f_quantile_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.
