\name{ricemathspecial-functions}
\alias{ricemathspecial-functions}
\alias{rm_gamma}
\alias{rm_gamma_f32}
\alias{rm_ln_gamma}
\alias{rm_ln_gamma_f32}
\alias{rm_gamma_sign}
\alias{rm_gamma_sign_f32}
\alias{rm_digamma}
\alias{rm_digamma_f32}
\alias{rm_trigamma}
\alias{rm_trigamma_f32}
\alias{rm_erf}
\alias{rm_erf_f32}
\alias{rm_erfc}
\alias{rm_erfc_f32}
\alias{rm_erfcx}
\alias{rm_erfcx_f32}
\alias{rm_dawson}
\alias{rm_dawson_f32}
\alias{rm_erf_inv}
\alias{rm_erf_inv_f32}
\alias{rm_erfc_inv}
\alias{rm_erfc_inv_f32}
\alias{rm_beta}
\alias{rm_beta_f32}
\alias{rm_ln_beta}
\alias{rm_ln_beta_f32}
\alias{rm_gamma_ratio}
\alias{rm_gamma_ratio_f32}
\alias{rm_pochhammer}
\alias{rm_pochhammer_f32}
\alias{rm_gamma_p}
\alias{rm_gamma_p_f32}
\alias{rm_gamma_q}
\alias{rm_gamma_q_f32}
\alias{rm_gamma_p_inv}
\alias{rm_gamma_p_inv_f32}
\alias{rm_gamma_q_inv}
\alias{rm_gamma_q_inv_f32}
\alias{rm_beta_inc}
\alias{rm_beta_inc_f32}
\alias{rm_beta_inc_inv}
\alias{rm_beta_inc_inv_f32}
\alias{rm_erfi}
\alias{rm_erfi_f32}
\alias{rm_ln_erfc}
\alias{rm_ln_erfc_f32}
\alias{rm_normal_cdf}
\alias{rm_normal_cdf_f32}
\alias{rm_ln_normal_cdf}
\alias{rm_ln_normal_cdf_f32}
\alias{rm_normal_quantile}
\alias{rm_normal_quantile_f32}
\alias{rm_normal_quantile_upper}
\alias{rm_normal_quantile_upper_f32}
\alias{rm_ln_normal_quantile}
\alias{rm_ln_normal_quantile_f32}
\alias{rm_binomial}
\alias{rm_binomial_f32}
\alias{rm_ln_binomial}
\alias{rm_ln_binomial_f32}
\alias{rm_ln_pochhammer}
\alias{rm_ln_pochhammer_f32}
\alias{rm_beta_inc_c}
\alias{rm_beta_inc_c_f32}
\alias{rm_student_t_cdf}
\alias{rm_student_t_cdf_f32}
\alias{rm_f_cdf}
\alias{rm_f_cdf_f32}
\alias{rm_f_sf}
\alias{rm_f_sf_f32}
\alias{rm_binomial_cdf}
\alias{rm_binomial_cdf_f32}
\alias{rm_expint_en}
\alias{rm_expint_en_f32}
\alias{rm_expint_e1}
\alias{rm_expint_e1_f32}
\alias{rm_polygamma}
\alias{rm_polygamma_f32}
\alias{rm_hurwitz_zeta}
\alias{rm_hurwitz_zeta_f32}
\alias{rm_zeta}
\alias{rm_zeta_f32}
\alias{rm_zetac}
\alias{rm_zetac_f32}
\alias{rm_dilog}
\alias{rm_dilog_f32}
\alias{rm_dirichlet_eta}
\alias{rm_dirichlet_eta_f32}
\alias{rm_struve_h0}
\alias{rm_struve_h0_f32}
\alias{rm_struve_h1}
\alias{rm_struve_h1_f32}
\alias{rm_struve_l0}
\alias{rm_struve_l0_f32}
\alias{rm_struve_l1}
\alias{rm_struve_l1_f32}
\alias{rm_version}
\title{Special functions}
\description{
Special functions on real numbers. The names with \code{_f32} calculate in single
precision. The file README.md of this package says what each function does.
}
\usage{
rm_gamma(x)
rm_gamma_f32(x)
rm_ln_gamma(x)
rm_ln_gamma_f32(x)
rm_gamma_sign(x)
rm_gamma_sign_f32(x)
rm_digamma(x)
rm_digamma_f32(x)
rm_trigamma(x)
rm_trigamma_f32(x)
rm_erf(x)
rm_erf_f32(x)
rm_erfc(x)
rm_erfc_f32(x)
rm_erfcx(x)
rm_erfcx_f32(x)
rm_dawson(x)
rm_dawson_f32(x)
rm_erf_inv(p)
rm_erf_inv_f32(p)
rm_erfc_inv(q)
rm_erfc_inv_f32(q)
rm_beta(a, b)
rm_beta_f32(a, b)
rm_ln_beta(a, b)
rm_ln_beta_f32(a, b)
rm_gamma_ratio(a, b)
rm_gamma_ratio_f32(a, b)
rm_pochhammer(x, n)
rm_pochhammer_f32(x, n)
rm_gamma_p(a, x)
rm_gamma_p_f32(a, x)
rm_gamma_q(a, x)
rm_gamma_q_f32(a, x)
rm_gamma_p_inv(a, p)
rm_gamma_p_inv_f32(a, p)
rm_gamma_q_inv(a, q)
rm_gamma_q_inv_f32(a, q)
rm_beta_inc(a, b, x)
rm_beta_inc_f32(a, b, x)
rm_beta_inc_inv(a, b, p)
rm_beta_inc_inv_f32(a, b, p)
rm_erfi(x)
rm_erfi_f32(x)
rm_ln_erfc(x)
rm_ln_erfc_f32(x)
rm_normal_cdf(x)
rm_normal_cdf_f32(x)
rm_ln_normal_cdf(x)
rm_ln_normal_cdf_f32(x)
rm_normal_quantile(p)
rm_normal_quantile_f32(p)
rm_normal_quantile_upper(q)
rm_normal_quantile_upper_f32(q)
rm_ln_normal_quantile(ln_p)
rm_ln_normal_quantile_f32(ln_p)
rm_binomial(n, k)
rm_binomial_f32(n, k)
rm_ln_binomial(n, k)
rm_ln_binomial_f32(n, k)
rm_ln_pochhammer(x, n)
rm_ln_pochhammer_f32(x, n)
rm_beta_inc_c(a, b, x)
rm_beta_inc_c_f32(a, b, x)
rm_student_t_cdf(df, t)
rm_student_t_cdf_f32(df, t)
rm_f_cdf(d1, d2, x)
rm_f_cdf_f32(d1, d2, x)
rm_f_sf(d1, d2, x)
rm_f_sf_f32(d1, d2, x)
rm_binomial_cdf(k, n, p)
rm_binomial_cdf_f32(k, n, p)
rm_expint_en(n, x)
rm_expint_en_f32(n, x)
rm_expint_e1(x)
rm_expint_e1_f32(x)
rm_polygamma(n, x)
rm_polygamma_f32(n, x)
rm_hurwitz_zeta(s, q)
rm_hurwitz_zeta_f32(s, q)
rm_zeta(s)
rm_zeta_f32(s)
rm_zetac(s)
rm_zetac_f32(s)
rm_dilog(x)
rm_dilog_f32(x)
rm_dirichlet_eta(s)
rm_dirichlet_eta_f32(s)
rm_struve_h0(x)
rm_struve_h0_f32(x)
rm_struve_h1(x)
rm_struve_h1_f32(x)
rm_struve_l0(x)
rm_struve_l0_f32(x)
rm_struve_l1(x)
rm_struve_l1_f32(x)
rm_version()
}
\arguments{
\item{a}{One number with no unit.}
\item{b}{One number with no unit.}
\item{d1}{One number with no unit.}
\item{d2}{One number with no unit.}
\item{df}{One number with no unit.}
\item{k}{One number with no unit.}
\item{ln_p}{One number with no unit.}
\item{n}{One number with no unit.}
\item{p}{One number with no unit.}
\item{q}{One number with no unit.}
\item{s}{One number with no unit.}
\item{t}{One number with no unit.}
\item{x}{One number with no unit.}
}
\value{
One number. \code{rm_version} gives the version text of the C library.
}
\section{Errors}{
A rejected input raises a condition of class \code{ricemath_error}
and of one of \code{ricemath_invalid_input}, \code{ricemath_no_value} or
\code{ricemath_no_convergence}.
}
\examples{
rm_gamma(5)
rm_gamma_q(2.5, 7)
}
