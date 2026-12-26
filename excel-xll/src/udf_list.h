/* The first inclusion is from xll_abi.h: declare each shape there. */
#ifndef RICEMATH_UDF_SHAPES
#define RICEMATH_UDF_SHAPES
#define PARAMS_unary double a
#define PARAMS_binary double a, double b
#define PARAMS_ternary double a, double b, double c
#define PARAMS_order PARAMS_binary
#define PASS_unary a
#define PASS_binary a, b
#define PASS_ternary a, b, c
#define PASS_order PASS_binary
#define TYPE_unary "QB$"
#define TYPE_binary "QBB$"
#define TYPE_ternary "QBBB$"
#define TYPE_order TYPE_binary
#define NAMES_unary "x"
#define NAMES_binary "a,b"
#define NAMES_ternary "a,b,c"
#define NAMES_order "n,x"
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
