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

## f_quantile_upper_u

Plain function: `distributions::f_quantile_upper`. Validation: `tests/uncertain_rest.rs::f_quantile_upper_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## binomial_sf_u

Plain function: `distributions::binomial_sf`. Validation: `tests/uncertain_rest.rs::binomial_sf_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## neg_binomial_cdf_u

Plain function: `distributions::neg_binomial_cdf`. Validation: `tests/uncertain_rest.rs::neg_binomial_cdf_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## voigt_profile_dx_u

Plain function: `faddeeva::voigt_profile_dx`. Validation: `tests/uncertain_rest.rs::voigt_profile_dx_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## voigt_profile_dsigma_u

Plain function: `faddeeva::voigt_profile_dsigma`. Validation: `tests/uncertain_rest.rs::voigt_profile_dsigma_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## voigt_profile_dgamma_u

Plain function: `faddeeva::voigt_profile_dgamma`. Validation: `tests/uncertain_rest.rs::voigt_profile_dgamma_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## fresnel_f_u

Plain function: `fresnel::fresnel_f`. Validation: `tests/uncertain_rest.rs::fresnel_f_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## fresnel_g_u

Plain function: `fresnel::fresnel_g`. Validation: `tests/uncertain_rest.rs::fresnel_g_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## hyp2f1_u

Plain function: `hyp2f1::hyp2f1`. Validation: `tests/uncertain_rest.rs::hyp2f1_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## hyp2f1_regularized_u

Plain function: `hyp2f1::hyp2f1_regularized`. Validation: `tests/uncertain_rest.rs::hyp2f1_regularized_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## lambert_w0_branch_u

Plain function: `lambert_w::lambert_w0_branch`. Validation: `tests/uncertain_rest.rs::lambert_w0_branch_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## lambert_wm1_branch_u

Plain function: `lambert_w::lambert_wm1_branch`. Validation: `tests/uncertain_rest.rs::lambert_wm1_branch_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## lambert_w0_prime_u

Plain function: `lambert_w::lambert_w0_prime`. Validation: `tests/uncertain_rest.rs::lambert_w0_prime_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## lambert_wm1_prime_u

Plain function: `lambert_w::lambert_wm1_prime`. Validation: `tests/uncertain_rest.rs::lambert_wm1_prime_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## lambert_w0_prime_branch_u

Plain function: `lambert_w::lambert_w0_prime_branch`. Validation: `tests/uncertain_rest.rs::lambert_w0_prime_branch_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## lambert_wm1_prime_branch_u

Plain function: `lambert_w::lambert_wm1_prime_branch`. Validation: `tests/uncertain_rest.rs::lambert_wm1_prime_branch_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## wright_omega_prime_u

Plain function: `lambert_w::wright_omega_prime`. Validation: `tests/uncertain_rest.rs::wright_omega_prime_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## fermi_dirac_minus_half_u

Plain function: `polylog::fermi_dirac_minus_half`. Validation: `tests/uncertain_rest.rs::fermi_dirac_minus_half_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## fermi_dirac_half_u

Plain function: `polylog::fermi_dirac_half`. Validation: `tests/uncertain_rest.rs::fermi_dirac_half_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## fermi_dirac_three_halves_u

Plain function: `polylog::fermi_dirac_three_halves`. Validation: `tests/uncertain_rest.rs::fermi_dirac_three_halves_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## log1mexp_u

Plain function: `stable::log1mexp`. Validation: `tests/uncertain_rest.rs::log1mexp_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## logaddexp_u

Plain function: `stable::logaddexp`. Validation: `tests/uncertain_rest.rs::logaddexp_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## logsubexp_u

Plain function: `stable::logsubexp`. Validation: `tests/uncertain_rest.rs::logsubexp_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## log_expit_u

Plain function: `stable::log_expit`. Validation: `tests/uncertain_rest.rs::log_expit_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## xlog1py_u

Plain function: `stable::xlog1py`. Validation: `tests/uncertain_rest.rs::xlog1py_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## entr_u

Plain function: `stable::entr`. Validation: `tests/uncertain_rest.rs::entr_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## rel_entr_u

Plain function: `stable::rel_entr`. Validation: `tests/uncertain_rest.rs::rel_entr_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## sinc_pi_u

Plain function: `stable::sinc_pi`. Validation: `tests/uncertain_rest.rs::sinc_pi_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## cosm1_u

Plain function: `stable::cosm1`. Validation: `tests/uncertain_rest.rs::cosm1_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## powm1_u

Plain function: `stable::powm1`. Validation: `tests/uncertain_rest.rs::powm1_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## sqrt1pm1_u

Plain function: `stable::sqrt1pm1`. Validation: `tests/uncertain_rest.rs::sqrt1pm1_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## log1pmx_u

Plain function: `stable::log1pmx`. Validation: `tests/uncertain_rest.rs::log1pmx_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## hypot3_u

Plain function: `stable::hypot3`. Validation: `tests/uncertain_rest.rs::hypot3_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## sin_integral_si_u

Plain function: `trig_integrals::sin_integral_si`. Validation: `tests/uncertain_rest.rs::sin_integral_si_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## cos_integral_cin_u

Plain function: `trig_integrals::cos_integral_cin`. Validation: `tests/uncertain_rest.rs::cos_integral_cin_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## trig_integral_f_u

Plain function: `trig_integrals::trig_integral_f`. Validation: `tests/uncertain_rest.rs::trig_integral_f_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## faddeeva_w_u

Plain function: `faddeeva::faddeeva_w`. Validation: `tests/uncertain_rest.rs::faddeeva_w_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## erf_complex_u

Plain function: `faddeeva::erf_complex`. Validation: `tests/uncertain_rest.rs::erf_complex_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## erfc_complex_u

Plain function: `faddeeva::erfc_complex`. Validation: `tests/uncertain_rest.rs::erfc_complex_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## erfi_complex_u

Plain function: `faddeeva::erfi_complex`. Validation: `tests/uncertain_rest.rs::erfi_complex_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## fresnel_u

Plain function: `fresnel::fresnel`. Validation: `tests/uncertain_rest.rs::fresnel_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## sin_cos_integral_u

Plain function: `trig_integrals::sin_cos_integral`. Validation: `tests/uncertain_rest.rs::sin_cos_integral_u_agrees_with_monte_carlo`,
4000 fixed-seed samples, a 5 percent bound, and exact-input bit checks in f64 and f32.

## hyp1f1_regularized_u

Plain function: `hyp1f1::hyp1f1_regularized`. Validation: `tests/uncertain_rest_hyp1f1.rs::hyp1f1_regularized_u_matches_analytic_slope`,
the analytic slope `a * reg(a + 1, b + 1, x)` for the measured `x`.

## trig_integral_g_u

The derivative is `g'(x) = f(x) - 1/x`, obtained by differentiating the defining auxiliary integrals.

Precision: first-order propagation. The nominal value is the plain result bit for bit;
slopes use f64 and the spread is converted to the result type.
Validation: `tests/uncertain_rest.rs::trig_integral_g_u_agrees_with_monte_carlo`,
4000 fixed-seed samples with a 5 percent bound and exact-input bit checks in f64 and f32.

## zeta_complex_u

Checked central differences propagate independent real inputs to each output. The character is an exact setting. The two output uncertainties are marginal standard deviations; their outputs can be correlated.

Precision: first-order propagation. The nominal value is the plain result bit for bit;
slopes use f64 and the spread is converted to the result type.
Validation: `tests/uncertain_rest.rs::zeta_complex_u_agrees_with_monte_carlo`,
4000 fixed-seed samples with a 5 percent bound and exact-input bit checks in f64 and f32.

## hurwitz_zeta_complex_u

Checked central differences propagate independent real inputs to each output. The character is an exact setting. The two output uncertainties are marginal standard deviations; their outputs can be correlated.

Precision: first-order propagation. The nominal value is the plain result bit for bit;
slopes use f64 and the spread is converted to the result type.
Validation: `tests/uncertain_rest.rs::hurwitz_zeta_complex_u_agrees_with_monte_carlo`,
4000 fixed-seed samples with a 5 percent bound and exact-input bit checks in f64 and f32.

## dirichlet_l_u

Checked central differences propagate independent real inputs to each output. The character is an exact setting. The two output uncertainties are marginal standard deviations; their outputs can be correlated.

Precision: first-order propagation. The nominal value is the plain result bit for bit;
slopes use f64 and the spread is converted to the result type.
Validation: `tests/uncertain_rest.rs::dirichlet_l_u_agrees_with_monte_carlo`,
4000 fixed-seed samples with a 5 percent bound and exact-input bit checks in f64 and f32.
