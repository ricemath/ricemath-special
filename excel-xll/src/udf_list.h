/* The first inclusion is from xll_abi.h: declare each shape there. */
#ifndef RICEMATH_UDF_SHAPES
#define RICEMATH_UDF_SHAPES
#define PARAMS_unary double a
#define PARAMS_binary double a, double b
#define PARAMS_ternary double a, double b, double c
#define PARAMS_quaternary double a, double b, double c, double d
#define PARAMS_unsigned_index double a
#define PARAMS_signed_index double a
#define PARAMS_order PARAMS_binary
#define PARAMS_zero PARAMS_binary
#define PARAMS_nu_x PARAMS_binary
#define PASS_unary a
#define PASS_binary a, b
#define PASS_ternary a, b, c
#define PASS_quaternary a, b, c, d
#define PASS_unsigned_index a
#define PASS_signed_index a
#define PASS_order PASS_binary
#define PASS_zero PASS_binary
#define PASS_nu_x PASS_binary
#define TYPE_unary "QB$"
#define TYPE_binary "QBB$"
#define TYPE_ternary "QBBB$"
#define TYPE_quaternary "QBBBB$"
#define TYPE_unsigned_index TYPE_unary
#define TYPE_signed_index TYPE_unary
#define TYPE_order TYPE_binary
#define TYPE_zero TYPE_binary
#define TYPE_nu_x TYPE_binary
#define NAMES_unary "x"
#define NAMES_binary "a,b"
#define NAMES_ternary "a,b,c"
#define NAMES_quaternary "a,b,c,x"
#define NAMES_unsigned_index "n"
#define NAMES_signed_index "n"
#define NAMES_order "n,x"
#define NAMES_zero "n,k"
#define NAMES_nu_x "nu,x"
#undef UDF
#define UDF(name, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(PARAMS_##shape);
#endif
/* C name, Excel id, calling shape, function help (dimensionless units). */
UDF(erf, ERF, unary, "Computes the error function. Dimensionless error function value.")
UDF(erfc, ERFC, unary, "Computes the complementary error function. Dimensionless complementary error function value.")
UDF(erfcx, ERFCX, unary, "Computes the scaled complementary error function exp(x²) erfc(x). Dimensionless scaled complementary error function value.")
UDF(dawson, DAWSON, unary, "Computes the Dawson integral. Dimensionless Dawson integral value.")
UDF(erfi, ERFI, unary, "Imaginary error function. Dimensionless arguments and result.")
UDF(ln_erfc, LN_ERFC, unary, "Logarithm of the complementary error function. Dimensionless arguments and result.")
UDF(normal_cdf, NORMAL_CDF, unary, "Standard normal lower tail probability. Dimensionless arguments and result.")
UDF(ln_normal_cdf, LN_NORMAL_CDF, unary, "Logarithm of standard normal lower tail probability. Dimensionless arguments and result.")
UDF(erf_inv, ERF_INV, unary, "Inverse error function. Dimensionless arguments and result.")
UDF(erfc_inv, ERFC_INV, unary, "Inverse complementary error function. Dimensionless arguments and result.")
UDF(normal_quantile, NORMAL_QUANTILE, unary, "Standard normal lower tail quantile. Dimensionless arguments and result.")
UDF(normal_quantile_upper, NORMAL_QUANTILE_UPPER, unary, "Standard normal upper tail quantile. Dimensionless arguments and result.")
UDF(ln_normal_quantile, LN_NORMAL_QUANTILE, unary, "Standard normal quantile from log probability. Dimensionless arguments and result.")
UDF(gamma, GAMMA, unary, "Gamma function. Dimensionless arguments and result.")
UDF(ln_gamma, LN_GAMMA, unary, "Logarithm of absolute Gamma. Dimensionless arguments and result.")
UDF(gamma_sign, GAMMA_SIGN, unary, "Sign of Gamma. Dimensionless arguments and result.")
UDF(beta, BETA, binary, "Beta function. Dimensionless arguments and result.")
UDF(ln_beta, LN_BETA, binary, "Logarithm of Beta. Dimensionless arguments and result.")
UDF(gamma_ratio, GAMMA_RATIO, binary, "Ratio of Gamma values. Dimensionless arguments and result.")
UDF(pochhammer, POCHHAMMER, binary, "Rising factorial. Dimensionless arguments and result.")
UDF(binomial, BINOMIAL, binary, "Binomial coefficient. Dimensionless arguments and result.")
UDF(ln_binomial, LN_BINOMIAL, binary, "Logarithm of binomial coefficient. Dimensionless arguments and result.")
UDF(ln_pochhammer, LN_POCHHAMMER, binary, "Logarithm of rising factorial. Dimensionless arguments and result.")
UDF(beta_inc, BETA_INC, ternary, "Regularized incomplete Beta lower tail. Dimensionless arguments and result.")
UDF(beta_inc_c, BETA_INC_C, ternary, "Regularized incomplete Beta upper tail. Dimensionless arguments and result.")
UDF(student_t_cdf, STUDENT_T_CDF, binary, "Student t lower tail probability. Dimensionless arguments and result.")
UDF(f_cdf, F_CDF, ternary, "F distribution lower tail probability. Dimensionless arguments and result.")
UDF(f_sf, F_SF, ternary, "F distribution upper tail probability. Dimensionless arguments and result.")
UDF(binomial_cdf, BINOMIAL_CDF, ternary, "Binomial lower tail probability. Dimensionless arguments and result.")
UDF(chi2_cdf, CHI2_CDF, binary, "Chi-square lower tail probability. Dimensionless arguments and result.")
UDF(chi2_sf, CHI2_SF, binary, "Chi-square upper tail probability. Dimensionless arguments and result.")
UDF(chi_square_quantile, CHI_SQUARE_QUANTILE, binary, "Chi-square quantile from the lower tail. Dimensionless arguments and result.")
UDF(chi_square_quantile_upper, CHI_SQUARE_QUANTILE_UPPER, binary, "Chi-square quantile from the upper tail. Dimensionless arguments and result.")
UDF(poisson_cdf, POISSON_CDF, binary, "Poisson lower tail probability. Dimensionless arguments and result.")
UDF(poisson_sf, POISSON_SF, binary, "Poisson upper tail probability. Dimensionless arguments and result.")
UDF(student_t_sf, STUDENT_T_SF, binary, "Student t upper tail probability. Dimensionless arguments and result.")
UDF(student_t_ppf, STUDENT_T_PPF, binary, "Student t quantile. Dimensionless arguments and result.")
UDF(student_t_two_sided_quantile, STUDENT_T_TWO_SIDED_QUANTILE, binary, "Student t two-sided quantile. Dimensionless arguments and result.")
UDF(gamma_dist_cdf, GAMMA_DIST_CDF, ternary, "Gamma distribution lower tail probability. Dimensionless arguments and result.")
UDF(gamma_dist_sf, GAMMA_DIST_SF, ternary, "Gamma distribution upper tail probability. Dimensionless arguments and result.")
UDF(gamma_dist_quantile, GAMMA_DIST_QUANTILE, ternary, "Gamma distribution quantile. Dimensionless arguments and result.")
UDF(f_quantile, F_QUANTILE, ternary, "F distribution quantile from the lower tail. Dimensionless arguments and result.")
UDF(f_quantile_upper, F_QUANTILE_UPPER, ternary, "F distribution quantile from the upper tail. Dimensionless arguments and result.")
UDF(binomial_sf, BINOMIAL_SF, ternary, "Binomial upper tail probability. Dimensionless arguments and result.")
UDF(neg_binomial_cdf, NEG_BINOMIAL_CDF, ternary, "Negative binomial lower tail probability. Dimensionless arguments and result.")
UDF(beta_inc_inv, BETA_INC_INV, ternary, "Inverse regularized incomplete Beta. Dimensionless arguments and result.")
UDF(expint_en, EXPINT_EN, order, "Generalized exponential integral with unsigned integer order. Dimensionless arguments and result.")
UDF(expint_e1, EXPINT_E1, unary, "Exponential integral E1. Dimensionless arguments and result.")
UDF(gamma_p, GAMMA_P, binary, "Regularized incomplete Gamma lower tail. Dimensionless arguments and result.")
UDF(gamma_q, GAMMA_Q, binary, "Regularized incomplete Gamma upper tail. Dimensionless arguments and result.")
UDF(gamma_p_inv, GAMMA_P_INV, binary, "Inverse incomplete Gamma lower tail. Dimensionless arguments and result.")
UDF(gamma_q_inv, GAMMA_Q_INV, binary, "Inverse incomplete Gamma upper tail. Dimensionless arguments and result.")
UDF(digamma, DIGAMMA, unary, "Digamma function. Dimensionless arguments and result.")
UDF(trigamma, TRIGAMMA, unary, "Trigamma function. Dimensionless arguments and result.")
UDF(polygamma, POLYGAMMA, order, "Polygamma with unsigned integer order. Dimensionless arguments and result.")
UDF(hurwitz_zeta, HURWITZ_ZETA, binary, "Hurwitz zeta function. Dimensionless arguments and result.")
UDF(zeta, ZETA, unary, "Riemann zeta function. Dimensionless arguments and result.")
UDF(zetac, ZETAC, unary, "Riemann zeta minus one. Dimensionless arguments and result.")
UDF(dilog, DILOG, unary, "Real dilogarithm. Dimensionless arguments and result.")
UDF(dirichlet_eta, DIRICHLET_ETA, unary, "Dirichlet eta function. Dimensionless arguments and result.")
UDF(struve_h0, STRUVE_H0, unary, "Struve function H0. Dimensionless arguments and result.")
UDF(struve_h1, STRUVE_H1, unary, "Struve function H1. Dimensionless arguments and result.")
UDF(struve_l0, STRUVE_L0, unary, "Modified Struve function L0. Dimensionless arguments and result.")
UDF(struve_l1, STRUVE_L1, unary, "Modified Struve function L1. Dimensionless arguments and result.")
UDF(bessel_j_nu, BESSEL_J_NU, nu_x, "Bessel function J of real order nu; arguments are the order nu and x. Dimensionless arguments and result.")
UDF(bessel_y_nu, BESSEL_Y_NU, nu_x, "Bessel function Y of real order nu; arguments are the order nu and x. Dimensionless arguments and result.")
UDF(bessel_i_nu, BESSEL_I_NU, nu_x, "Modified Bessel function I of real order nu; arguments are the order nu and x. Dimensionless arguments and result.")
UDF(bessel_k_nu, BESSEL_K_NU, nu_x, "Modified Bessel function K of real order nu; arguments are the order nu and x. Dimensionless arguments and result.")
UDF(bessel_i_nu_scaled, BESSEL_I_NU_SCALED, nu_x, "Exponentially scaled modified Bessel function exp(-x) I of real order nu; arguments are the order nu and x. Dimensionless arguments and result.")
UDF(bessel_k_nu_scaled, BESSEL_K_NU_SCALED, nu_x, "Exponentially scaled modified Bessel function exp(x) K of real order nu; arguments are the order nu and x. Dimensionless arguments and result.")
UDF(bessel_j_zero, BESSEL_J_ZERO, zero, "The k-th positive zero of the Bessel function J of whole order n; n is at most 100 and k is from 1 to 1000. Dimensionless arguments and result.")
UDF(bessel_y_zero, BESSEL_Y_ZERO, zero, "The k-th positive zero of the Bessel function Y of whole order n; n is at most 100 and k is from 1 to 1000. Dimensionless arguments and result.")
UDF(bessel_j_prime_zero, BESSEL_J_PRIME_ZERO, zero, "The k-th positive zero of the derivative of the Bessel function J of whole order n; n is at most 100 and k is from 1 to 1000. Dimensionless arguments and result.")
UDF(airy_ai, AIRY_AI, unary, "Airy function Ai. Dimensionless arguments and result.")
UDF(airy_aip, AIRY_AIP, unary, "Derivative of the Airy function Ai. Dimensionless arguments and result.")
UDF(airy_bi, AIRY_BI, unary, "Airy function Bi. Dimensionless arguments and result.")
UDF(airy_bip, AIRY_BIP, unary, "Derivative of the Airy function Bi. Dimensionless arguments and result.")
UDF(airy_aie, AIRY_AIE, unary, "Exponentially scaled Airy function Ai. Dimensionless arguments and result.")
UDF(airy_aipe, AIRY_AIPE, unary, "Exponentially scaled derivative of Ai. Dimensionless arguments and result.")
UDF(airy_bie, AIRY_BIE, unary, "Exponentially scaled Airy function Bi. Dimensionless arguments and result.")
UDF(airy_bipe, AIRY_BIPE, unary, "Exponentially scaled derivative of Bi. Dimensionless arguments and result.")
UDF(bessel_j0, BESSEL_J0, unary, "Bessel function J0. Dimensionless arguments and result.")
UDF(bessel_j1, BESSEL_J1, unary, "Bessel function J1. Dimensionless arguments and result.")
UDF(bessel_y0, BESSEL_Y0, unary, "Bessel function Y0. Dimensionless arguments and result.")
UDF(bessel_y1, BESSEL_Y1, unary, "Bessel function Y1. Dimensionless arguments and result.")
UDF(bessel_i0, BESSEL_I0, unary, "Modified Bessel function I0. Dimensionless arguments and result.")
UDF(bessel_i1, BESSEL_I1, unary, "Modified Bessel function I1. Dimensionless arguments and result.")
UDF(bessel_i0e, BESSEL_I0E, unary, "Exponentially scaled modified Bessel function I0. Dimensionless arguments and result.")
UDF(bessel_i1e, BESSEL_I1E, unary, "Exponentially scaled modified Bessel function I1. Dimensionless arguments and result.")
UDF(bessel_k0, BESSEL_K0, unary, "Modified Bessel function K0. Dimensionless arguments and result.")
UDF(bessel_k1, BESSEL_K1, unary, "Modified Bessel function K1. Dimensionless arguments and result.")
UDF(bessel_k0e, BESSEL_K0E, unary, "Exponentially scaled modified Bessel function K0. Dimensionless arguments and result.")
UDF(bessel_k1e, BESSEL_K1E, unary, "Exponentially scaled modified Bessel function K1. Dimensionless arguments and result.")
UDF(cosm1, COSM1, unary, "cos(x) - 1 without cancellation. Dimensionless arguments and result.")
UDF(entr, ENTR, unary, "Entropy term -x ln(x). Dimensionless arguments and result.")
UDF(expit, EXPIT, unary, "Logistic function 1 / (1 + exp(-x)). Dimensionless arguments and result.")
UDF(exprel, EXPREL, unary, "Relative exponential (exp(x) - 1) / x. Dimensionless arguments and result.")
UDF(hypot3, HYPOT3, ternary, "Euclidean length sqrt(a² + b² + c²) without overflow. Dimensionless arguments and result.")
UDF(log1mexp, LOG1MEXP, unary, "ln(1 - exp(x)) for negative x. Dimensionless arguments and result.")
UDF(log1pexp, LOG1PEXP, unary, "ln(1 + exp(x)) without overflow. Dimensionless arguments and result.")
UDF(log1pmx, LOG1PMX, unary, "ln(1 + x) - x without cancellation. Dimensionless arguments and result.")
UDF(log_expit, LOG_EXPIT, unary, "Logarithm of the logistic function. Dimensionless arguments and result.")
UDF(logaddexp, LOGADDEXP, binary, "ln(exp(a) + exp(b)) without overflow. Dimensionless arguments and result.")
UDF(logit, LOGIT, unary, "Logit ln(p / (1 - p)). Dimensionless arguments and result.")
UDF(spherical_bessel_j, SPHERICAL_BESSEL_J, order, "Spherical Bessel function j of the unsigned integer order n. Dimensionless arguments and result.")
UDF(spherical_bessel_y, SPHERICAL_BESSEL_Y, order, "Spherical Bessel function y of the unsigned integer order n. Dimensionless arguments and result.")
UDF(logsubexp, LOGSUBEXP, binary, "ln(exp(a) - exp(b)) without overflow, for a at least b. Dimensionless arguments and result.")
UDF(powm1, POWM1, binary, "x^y - 1 without cancellation. Dimensionless arguments and result.")
UDF(rel_entr, REL_ENTR, binary, "Relative entropy term x ln(x / y). Dimensionless arguments and result.")
UDF(sinc, SINC, unary, "Unnormalized sinc sin(x) / x. Dimensionless arguments and result.")
UDF(sinc_pi, SINC_PI, unary, "Normalized sinc sin(pi x) / (pi x). Dimensionless arguments and result.")
UDF(sqrt1pm1, SQRT1PM1, unary, "sqrt(1 + x) - 1 without cancellation. Dimensionless arguments and result.")
UDF(xlog1py, XLOG1PY, binary, "x ln(1 + y), with 0 when x is 0. Dimensionless arguments and result.")
UDF(xlogy, XLOGY, binary, "x ln(y), with 0 when x is 0. Dimensionless arguments and result.")
UDF(bose_einstein, BOSE_EINSTEIN, binary, "Bose-Einstein integral; arguments s and x. Dimensionless arguments and result.")
UDF(cos_integral, COS_INTEGRAL, unary, "Cosine integral Ci. Dimensionless arguments and result.")
UDF(cos_integral_cin, COS_INTEGRAL_CIN, unary, "Entire cosine integral Cin. Dimensionless arguments and result.")
UDF(cosh_integral, COSH_INTEGRAL, unary, "Hyperbolic cosine integral Chi. Dimensionless arguments and result.")
UDF(expint_ei, EXPINT_EI, unary, "Exponential integral Ei. Dimensionless arguments and result.")
UDF(expint_ei_scaled, EXPINT_EI_SCALED, unary, "Exponentially scaled exponential integral Ei. Dimensionless arguments and result.")
UDF(expint_ein, EXPINT_EIN, unary, "Entire exponential integral Ein. Dimensionless arguments and result.")
UDF(fermi_dirac_half, FERMI_DIRAC_HALF, unary, "fermi dirac half. Dimensionless finite inputs and result.")
UDF(fermi_dirac_minus_half, FERMI_DIRAC_MINUS_HALF, unary, "fermi dirac minus half. Dimensionless finite inputs and result.")
UDF(fermi_dirac_three_halves, FERMI_DIRAC_THREE_HALVES, unary, "fermi dirac three halves. Dimensionless finite inputs and result.")
UDF(fresnel_c, FRESNEL_C, unary, "Cosine integral with quadratic phase. Dimensionless finite inputs and result.")
UDF(fresnel_s, FRESNEL_S, unary, "Sine integral with quadratic phase. Dimensionless finite inputs and result.")
UDF(fresnel_f, FRESNEL_F, unary, "Auxiliary F integral with quadratic phase. Dimensionless finite inputs and result.")
UDF(fresnel_g, FRESNEL_G, unary, "Auxiliary G integral with quadratic phase. Dimensionless finite inputs and result.")
UDF(hardy_z, HARDY_Z, unary, "hardy z. Dimensionless finite inputs and result.")
UDF(lambert_w0, LAMBERT_W0, unary, "lambert w0. Dimensionless finite inputs and result.")
UDF(lambert_w0_branch, LAMBERT_W0_BRANCH, unary, "lambert w0 branch. Dimensionless finite inputs and result.")
UDF(lambert_w0_prime, LAMBERT_W0_PRIME, unary, "lambert w0 prime. Dimensionless finite inputs and result.")
UDF(lambert_w0_prime_branch, LAMBERT_W0_PRIME_BRANCH, unary, "lambert w0 prime branch. Dimensionless finite inputs and result.")
UDF(lambert_wm1, LAMBERT_WM1, unary, "lambert wm1. Dimensionless finite inputs and result.")
UDF(lambert_wm1_branch, LAMBERT_WM1_BRANCH, unary, "lambert wm1 branch. Dimensionless finite inputs and result.")
UDF(lambert_wm1_prime, LAMBERT_WM1_PRIME, unary, "lambert wm1 prime. Dimensionless finite inputs and result.")
UDF(lambert_wm1_prime_branch, LAMBERT_WM1_PRIME_BRANCH, unary, "lambert wm1 prime branch. Dimensionless finite inputs and result.")
UDF(fermi_dirac, FERMI_DIRAC, binary, "fermi dirac. Dimensionless finite inputs and result.")
UDF(gram_point, GRAM_POINT, signed_index, "gram point. Dimensionless finite inputs and result.")
UDF(hyp1f1, HYP1F1, ternary, "hyp1f1. Dimensionless finite inputs and result.")
UDF(hyp1f1_regularized, HYP1F1_REGULARIZED, ternary, "hyp1f1 regularized. Dimensionless finite inputs and result.")
UDF(hyperu, HYPERU, ternary, "hyperu. Dimensionless finite inputs and result.")
UDF(hyp2f1, HYP2F1, quaternary, "hyp2f1. Dimensionless finite inputs and result.")
UDF(hyp2f1_regularized, HYP2F1_REGULARIZED, quaternary, "hyp2f1 regularized. Dimensionless finite inputs and result.")
UDF(ln_hyp1f1, LN_HYP1F1, ternary, "Logarithm of absolute Kummer M. Dimensionless arguments and result.")
UDF(log_integral, LOG_INTEGRAL, unary, "Logarithmic integral. Dimensionless arguments and result.")
UDF(log_integral_offset, LOG_INTEGRAL_OFFSET, unary, "Offset logarithmic integral. Dimensionless arguments and result.")
UDF(polylog, POLYLOG, binary, "Real polylogarithm; order s and x. Dimensionless arguments and result.")
UDF(riemann_siegel_theta, RIEMANN_SIEGEL_THETA, unary, "Riemann Siegel theta. Dimensionless arguments and result.")
UDF(sin_integral, SIN_INTEGRAL, unary, "Sine integral Si. Dimensionless arguments and result.")
UDF(sin_integral_si, SIN_INTEGRAL_SI, unary, "Shifted sine integral si. Dimensionless arguments and result.")
UDF(sinh_integral, SINH_INTEGRAL, unary, "Hyperbolic sine integral. Dimensionless arguments and result.")
UDF(stieltjes_gamma, STIELTJES_GAMMA, unsigned_index, "Stieltjes constant at whole index n. Dimensionless arguments and result.")
UDF(trig_integral_f, TRIG_INTEGRAL_F, unary, "Auxiliary trigonometric integral f. Dimensionless arguments and result.")
UDF(trig_integral_g, TRIG_INTEGRAL_G, unary, "Auxiliary trigonometric integral g. Dimensionless arguments and result.")
UDF(voigt_profile, VOIGT_PROFILE, ternary, "Voigt profile; x, sigma, gamma. Dimensionless arguments and result.")
UDF(voigt_profile_dgamma, VOIGT_PROFILE_DGAMMA, ternary, "Voigt derivative in gamma; x, sigma, gamma. Dimensionless arguments and result.")
UDF(voigt_profile_dsigma, VOIGT_PROFILE_DSIGMA, ternary, "Voigt derivative in sigma; x, sigma, gamma. Dimensionless arguments and result.")
UDF(voigt_profile_dx, VOIGT_PROFILE_DX, ternary, "Voigt derivative in x; x, sigma, gamma. Dimensionless arguments and result.")
UDF(wright_omega, WRIGHT_OMEGA, unary, "Wright omega. Dimensionless arguments and result.")
UDF(wright_omega_prime, WRIGHT_OMEGA_PRIME, unary, "Derivative of Wright omega. Dimensionless arguments and result.")
UDF(zeta_zero, ZETA_ZERO, unsigned_index, "Positive zeta zero at whole index n. Dimensionless arguments and result.")
