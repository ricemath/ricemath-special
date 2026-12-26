import { call, engine, errorCell } from "./engine.ts";

/** Reads the numbers of a range; a cell that is not a number is an error. */
function cells(range: number[][]): number[] {
  const values = range.flat();
  if (values.some((v: unknown): boolean => typeof v !== "number"))
    throw errorCell("#VALUE!", "xs: every cell must be a number");
  return values;
}

/**
 * Computes the error function.
 * @customfunction ERF
 * @param x Dimensionless finite real number.
 * @returns Dimensionless error function value.
 */
export function erf(x: number): number {
  return call((): number => engine().f64.erf(x));
}

/**
 * Computes the complementary error function.
 * @customfunction ERFC
 * @param x Dimensionless finite real number.
 * @returns Dimensionless complementary error function value.
 */
export function erfc(x: number): number {
  return call((): number => engine().f64.erfc(x));
}

/**
 * Computes the scaled complementary error function exp(x²) erfc(x).
 * @customfunction ERFCX
 * @param x Dimensionless finite real number; negative inputs can overflow.
 * @returns Dimensionless scaled complementary error function value.
 */
export function erfcx(x: number): number {
  return call((): number => engine().f64.erfcx(x));
}

/**
 * Computes the Dawson integral.
 * @customfunction DAWSON
 * @param x Dimensionless finite real number.
 * @returns Dimensionless Dawson integral value.
 */
export function dawson(x: number): number {
  return call((): number => engine().f64.dawson(x));
}

/**
 * Computes the imaginary error function.
 * @customfunction ERFI
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function erfi(x: number): number {
  return call((): number => engine().f64.erfi(x));
}
/**
 * Computes the natural logarithm of the complementary error function.
 * @customfunction LN_ERFC
 * @param x Dimensionless finite real number; positive infinity gives no value.
 * @returns Dimensionless value.
 */
export function ln_erfc(x: number): number {
  return call((): number => engine().f64.lnErfc(x));
}
/**
 * Computes the standard normal cumulative probability.
 * @customfunction NORMAL_CDF
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function normal_cdf(x: number): number {
  return call((): number => engine().f64.normalCdf(x));
}
/**
 * Computes the natural logarithm of the standard normal cumulative probability.
 * @customfunction LN_NORMAL_CDF
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function ln_normal_cdf(x: number): number {
  return call((): number => engine().f64.lnNormalCdf(x));
}
/**
 * Computes the inverse error function.
 * @customfunction ERF_INV
 * @param p Dimensionless finite probability in [-1, 1]; endpoints give no value.
 * @returns Dimensionless value.
 */
export function erf_inv(p: number): number {
  return call((): number => engine().f64.erfInv(p));
}
/**
 * Computes the inverse complementary error function.
 * @customfunction ERFC_INV
 * @param q Dimensionless finite probability in [0, 2]; endpoints give no value.
 * @returns Dimensionless value.
 */
export function erfc_inv(q: number): number {
  return call((): number => engine().f64.erfcInv(q));
}
/**
 * Computes the standard normal quantile.
 * @customfunction NORMAL_QUANTILE
 * @param p Dimensionless finite probability in [0, 1]; endpoints give no value.
 * @returns Dimensionless value.
 */
export function normal_quantile(p: number): number {
  return call((): number => engine().f64.normalQuantile(p));
}
/**
 * Computes the standard normal upper-tail quantile.
 * @customfunction NORMAL_QUANTILE_UPPER
 * @param q Dimensionless finite probability in [0, 1]; endpoints give no value.
 * @returns Dimensionless value.
 */
export function normal_quantile_upper(q: number): number {
  return call((): number => engine().f64.normalQuantileUpper(q));
}
/**
 * Computes the standard normal quantile from a log probability.
 * @customfunction LN_NORMAL_QUANTILE
 * @param ln_p Dimensionless finite natural log probability <= 0; zero gives no value.
 * @returns Dimensionless value.
 */
export function ln_normal_quantile(ln_p: number): number {
  return call((): number => engine().f64.lnNormalQuantile(ln_p));
}
/**
 * Computes the gamma function.
 * @customfunction GAMMA
 * @param x Dimensionless finite real number excluding zero and negative integers.
 * @returns Dimensionless value.
 */
export function gamma(x: number): number {
  return call((): number => engine().f64.gamma(x));
}
/**
 * Computes the natural logarithm of the absolute gamma function.
 * @customfunction LN_GAMMA
 * @param x Dimensionless finite real number excluding zero and negative integers.
 * @returns Dimensionless value.
 */
export function ln_gamma(x: number): number {
  return call((): number => engine().f64.lnGamma(x));
}
/**
 * Computes the sign of the gamma function.
 * @customfunction GAMMA_SIGN
 * @param x Dimensionless finite real number excluding zero and negative integers.
 * @returns Dimensionless value.
 */
export function gamma_sign(x: number): number {
  return call((): number => engine().f64.gammaSign(x));
}
/**
 * Computes the beta function.
 * @customfunction BETA
 * @param a Dimensionless finite shape > 0.
 * @param b Dimensionless finite shape > 0.
 * @returns Dimensionless value.
 */
export function beta(a: number, b: number): number {
  return call((): number => engine().f64.beta(a, b));
}
/**
 * Computes the natural logarithm of the beta function.
 * @customfunction LN_BETA
 * @param a Dimensionless finite shape > 0.
 * @param b Dimensionless finite shape > 0.
 * @returns Dimensionless value.
 */
export function ln_beta(a: number, b: number): number {
  return call((): number => engine().f64.lnBeta(a, b));
}
/**
 * Computes Gamma(a) divided by Gamma(b).
 * @customfunction GAMMA_RATIO
 * @param a Dimensionless finite real number > 0.
 * @param b Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function gamma_ratio(a: number, b: number): number {
  return call((): number => engine().f64.gammaRatio(a, b));
}
/**
 * Computes the rising factorial.
 * @customfunction POCHHAMMER
 * @param x Dimensionless finite real number > 0.
 * @param n Dimensionless finite real increment >= 0.
 * @returns Dimensionless value.
 */
export function pochhammer(x: number, n: number): number {
  return call((): number => engine().f64.pochhammer(x, n));
}
/**
 * Computes the real binomial coefficient.
 * @customfunction BINOMIAL
 * @param n Dimensionless finite real number > -1; n - k > -1.
 * @param k Dimensionless finite real number > -1; n - k > -1.
 * @returns Dimensionless value.
 */
export function binomial(n: number, k: number): number {
  return call((): number => engine().f64.binomial(n, k));
}
/**
 * Computes the natural logarithm of the real binomial coefficient.
 * @customfunction LN_BINOMIAL
 * @param n Dimensionless finite real number > -1; n - k > -1.
 * @param k Dimensionless finite real number > -1; n - k > -1.
 * @returns Dimensionless value.
 */
export function ln_binomial(n: number, k: number): number {
  return call((): number => engine().f64.lnBinomial(n, k));
}
/**
 * Computes the natural logarithm of the rising factorial.
 * @customfunction LN_POCHHAMMER
 * @param x Dimensionless finite real number > 0.
 * @param n Dimensionless finite real increment >= 0.
 * @returns Dimensionless value.
 */
export function ln_pochhammer(x: number, n: number): number {
  return call((): number => engine().f64.lnPochhammer(x, n));
}
/**
 * Computes the regularized incomplete beta cumulative probability.
 * @customfunction BETA_INC
 * @param a Dimensionless finite shape > 0.
 * @param b Dimensionless finite shape > 0.
 * @param x Dimensionless finite coordinate in [0, 1].
 * @returns Dimensionless value.
 */
export function beta_inc(a: number, b: number, x: number): number {
  return call((): number => engine().f64.betaInc(a, b, x));
}
/**
 * Computes the regularized incomplete beta upper tail.
 * @customfunction BETA_INC_C
 * @param a Dimensionless finite shape > 0.
 * @param b Dimensionless finite shape > 0.
 * @param x Dimensionless finite coordinate in [0, 1].
 * @returns Dimensionless value.
 */
export function beta_inc_c(a: number, b: number, x: number): number {
  return call((): number => engine().f64.betaIncC(a, b, x));
}
/**
 * Computes the Student t cumulative probability.
 * @customfunction STUDENT_T_CDF
 * @param df Dimensionless finite degrees of freedom > 0.
 * @param t Dimensionless finite real coordinate.
 * @returns Dimensionless value.
 */
export function student_t_cdf(df: number, t: number): number {
  return call((): number => engine().f64.studentTCdf(df, t));
}
/**
 * Computes the F distribution cumulative probability.
 * @customfunction F_CDF
 * @param d1 Dimensionless finite numerator degrees > 0.
 * @param d2 Dimensionless finite denominator degrees > 0.
 * @param x Dimensionless finite coordinate >= 0.
 * @returns Dimensionless value.
 */
export function f_cdf(d1: number, d2: number, x: number): number {
  return call((): number => engine().f64.fCdf(d1, d2, x));
}
/**
 * Computes the F distribution survival probability.
 * @customfunction F_SF
 * @param d1 Dimensionless finite numerator degrees > 0.
 * @param d2 Dimensionless finite denominator degrees > 0.
 * @param x Dimensionless finite coordinate >= 0.
 * @returns Dimensionless value.
 */
export function f_sf(d1: number, d2: number, x: number): number {
  return call((): number => engine().f64.fSf(d1, d2, x));
}
/**
 * Computes the binomial cumulative probability.
 * @customfunction BINOMIAL_CDF
 * @param k Dimensionless finite whole threshold.
 * @param n Dimensionless finite whole trial count >= 0.
 * @param p Dimensionless finite probability in [0, 1].
 * @returns Dimensionless value.
 */
export function binomial_cdf(k: number, n: number, p: number): number {
  return call((): number => engine().f64.binomialCdf(k, n, p));
}
/**
 * Computes the inverse regularized incomplete beta.
 * @customfunction BETA_INC_INV
 * @param a Dimensionless finite shape > 0.
 * @param b Dimensionless finite shape > 0.
 * @param p Dimensionless finite probability in [0, 1].
 * @returns Dimensionless value.
 */
export function beta_inc_inv(a: number, b: number, p: number): number {
  return call((): number => engine().f64.betaIncInv(a, b, p));
}
/**
 * Computes the exponential integral of integer order.
 * @customfunction EXPINT_EN
 * @param n Dimensionless whole order in [0, 1000].
 * @param x Dimensionless finite coordinate >= 0; zero is a pole for n <= 1.
 * @returns Dimensionless value.
 */
export function expint_en(n: number, x: number): number {
  return call((): number => engine().f64.expintEn(n, x));
}
/**
 * Computes the exponential integral of order one.
 * @customfunction EXPINT_E1
 * @param x Dimensionless finite coordinate >= 0; zero is a pole.
 * @returns Dimensionless value.
 */
export function expint_e1(x: number): number {
  return call((): number => engine().f64.expintE1(x));
}
/**
 * Computes the regularized lower incomplete gamma probability.
 * @customfunction GAMMA_P
 * @param a Dimensionless finite shape > 0.
 * @param x Dimensionless finite coordinate >= 0; negative zero is invalid.
 * @returns Dimensionless value.
 */
export function gamma_p(a: number, x: number): number {
  return call((): number => engine().f64.gammaP(a, x));
}
/**
 * Computes the regularized upper incomplete gamma probability.
 * @customfunction GAMMA_Q
 * @param a Dimensionless finite shape > 0.
 * @param x Dimensionless finite coordinate >= 0; negative zero is invalid.
 * @returns Dimensionless value.
 */
export function gamma_q(a: number, x: number): number {
  return call((): number => engine().f64.gammaQ(a, x));
}
/**
 * Computes the inverse lower incomplete gamma probability.
 * @customfunction GAMMA_P_INV
 * @param a Dimensionless finite shape > 0.
 * @param p Dimensionless finite probability in [0, 1]; one gives no value.
 * @returns Dimensionless value.
 */
export function gamma_p_inv(a: number, p: number): number {
  return call((): number => engine().f64.gammaPInv(a, p));
}
/**
 * Computes the inverse upper incomplete gamma probability.
 * @customfunction GAMMA_Q_INV
 * @param a Dimensionless finite shape > 0.
 * @param q Dimensionless finite probability in [0, 1]; zero gives no value.
 * @returns Dimensionless value.
 */
export function gamma_q_inv(a: number, q: number): number {
  return call((): number => engine().f64.gammaQInv(a, q));
}
/**
 * Computes the logarithmic derivative of gamma.
 * @customfunction DIGAMMA
 * @param x Dimensionless finite real coordinate excluding zero and negative integers.
 * @returns Dimensionless value.
 */
export function digamma(x: number): number {
  return call((): number => engine().f64.digamma(x));
}
/**
 * Computes the derivative of digamma.
 * @customfunction TRIGAMMA
 * @param x Dimensionless finite real coordinate excluding zero and negative integers.
 * @returns Dimensionless value.
 */
export function trigamma(x: number): number {
  return call((): number => engine().f64.trigamma(x));
}
/**
 * Computes the order n derivative of digamma.
 * @customfunction POLYGAMMA
 * @param n Dimensionless whole order in [0, 64].
 * @param x Dimensionless finite coordinate; x > 0 for n >= 2; no poles.
 * @returns Dimensionless value.
 */
export function polygamma(n: number, x: number): number {
  return call((): number => engine().f64.polygamma(n, x));
}
/**
 * Computes the Hurwitz zeta function.
 * @customfunction HURWITZ_ZETA
 * @param s Dimensionless finite exponent > 1.
 * @param q Dimensionless finite shift > 0.
 * @returns Dimensionless value.
 */
export function hurwitz_zeta(s: number, q: number): number {
  return call((): number => engine().f64.hurwitzZeta(s, q));
}
/**
 * Computes the Riemann zeta function.
 * @customfunction ZETA
 * @param s Dimensionless finite real exponent; one is a pole.
 * @returns Dimensionless value.
 */
export function zeta(s: number): number {
  return call((): number => engine().f64.zeta(s));
}
/**
 * Computes the Riemann zeta function minus one.
 * @customfunction ZETAC
 * @param s Dimensionless finite real exponent; one is a pole.
 * @returns Dimensionless value.
 */
export function zetac(s: number): number {
  return call((): number => engine().f64.zetac(s));
}
/**
 * Computes the real dilogarithm.
 * @customfunction DILOG
 * @param x Dimensionless finite coordinate <= 1.
 * @returns Dimensionless value.
 */
export function dilog(x: number): number {
  return call((): number => engine().f64.dilog(x));
}
/**
 * Computes the Dirichlet eta function.
 * @customfunction DIRICHLET_ETA
 * @param s Dimensionless finite real exponent.
 * @returns Dimensionless value.
 */
export function dirichlet_eta(s: number): number {
  return call((): number => engine().f64.dirichletEta(s));
}
/**
 * Computes the Struve function H0, an odd function of x.
 * @customfunction STRUVE_H0
 * @param x Dimensionless finite coordinate.
 * @returns Dimensionless value.
 */
export function struve_h0(x: number): number {
  return call((): number => engine().f64.struveH0(x));
}
/**
 * Computes the Struve function H1, an even function of x.
 * @customfunction STRUVE_H1
 * @param x Dimensionless finite coordinate.
 * @returns Dimensionless value.
 */
export function struve_h1(x: number): number {
  return call((): number => engine().f64.struveH1(x));
}
/**
 * Computes the modified Struve function L0, an odd function of x.
 * @customfunction STRUVE_L0
 * @param x Dimensionless finite coordinate.
 * @returns Dimensionless value.
 */
export function struve_l0(x: number): number {
  return call((): number => engine().f64.struveL0(x));
}
/**
 * Computes the modified Struve function L1, an even function of x.
 * @customfunction STRUVE_L1
 * @param x Dimensionless finite coordinate.
 * @returns Dimensionless value.
 */
export function struve_l1(x: number): number {
  return call((): number => engine().f64.struveL1(x));
}

/**
 * Computes the Fresnel integral C(x).
 * @customfunction FRESNEL_C
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function fresnel_c(x: number): number {
  return call((): number => engine().f64.fresnelC(x));
}

/**
 * Computes the Fresnel integral S(x).
 * @customfunction FRESNEL_S
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function fresnel_s(x: number): number {
  return call((): number => engine().f64.fresnelS(x));
}

/**
 * Computes the Fresnel auxiliary function f(x).
 * @customfunction FRESNEL_F
 * @param x Dimensionless finite real number >= 0.
 * @returns Dimensionless value.
 */
export function fresnel_f(x: number): number {
  return call((): number => engine().f64.fresnelF(x));
}

/**
 * Computes the Fresnel auxiliary function g(x).
 * @customfunction FRESNEL_G
 * @param x Dimensionless finite real number >= 0.
 * @returns Dimensionless value.
 */
export function fresnel_g(x: number): number {
  return call((): number => engine().f64.fresnelG(x));
}

/**
 * Computes the sine integral Si(x).
 * @customfunction SIN_INTEGRAL
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function sin_integral(x: number): number {
  return call((): number => engine().f64.sinIntegral(x));
}

/**
 * Computes si(x) = Si(x) - pi/2.
 * @customfunction SIN_INTEGRAL_SI
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function sin_integral_si(x: number): number {
  return call((): number => engine().f64.sinIntegralSi(x));
}

/**
 * Computes the cosine integral Ci(x).
 * @customfunction COS_INTEGRAL
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function cos_integral(x: number): number {
  return call((): number => engine().f64.cosIntegral(x));
}

/**
 * Computes Cin(x) = gamma + ln x - Ci(x).
 * @customfunction COS_INTEGRAL_CIN
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function cos_integral_cin(x: number): number {
  return call((): number => engine().f64.cosIntegralCin(x));
}

/**
 * Computes the hyperbolic sine integral Shi(x).
 * @customfunction SINH_INTEGRAL
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function sinh_integral(x: number): number {
  return call((): number => engine().f64.sinhIntegral(x));
}

/**
 * Computes the hyperbolic cosine integral Chi(x).
 * @customfunction COSH_INTEGRAL
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function cosh_integral(x: number): number {
  return call((): number => engine().f64.coshIntegral(x));
}

/**
 * Computes the auxiliary function f(x) of the sine and cosine integrals.
 * @customfunction TRIG_INTEGRAL_F
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function trig_integral_f(x: number): number {
  return call((): number => engine().f64.trigIntegralF(x));
}

/**
 * Computes the auxiliary function g(x) of the sine and cosine integrals.
 * @customfunction TRIG_INTEGRAL_G
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function trig_integral_g(x: number): number {
  return call((): number => engine().f64.trigIntegralG(x));
}

/**
 * Computes the entire exponential integral Ein(x).
 * @customfunction EXPINT_EIN
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function expint_ein(x: number): number {
  return call((): number => engine().f64.expintEin(x));
}

/**
 * Computes the exponential integral Ei(x), the principal value.
 * @customfunction EXPINT_EI
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function expint_ei(x: number): number {
  return call((): number => engine().f64.expintEi(x));
}

/**
 * Computes exp(-x) Ei(x).
 * @customfunction EXPINT_EI_SCALED
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function expint_ei_scaled(x: number): number {
  return call((): number => engine().f64.expintEiScaled(x));
}

/**
 * Computes the logarithmic integral li(x).
 * @customfunction LOG_INTEGRAL
 * @param x Dimensionless finite real number >= 0.
 * @returns Dimensionless value.
 */
export function log_integral(x: number): number {
  return call((): number => engine().f64.logIntegral(x));
}

/**
 * Computes li(x) - li(2).
 * @customfunction LOG_INTEGRAL_OFFSET
 * @param x Dimensionless finite real number >= 2.
 * @returns Dimensionless value.
 */
export function log_integral_offset(x: number): number {
  return call((): number => engine().f64.logIntegralOffset(x));
}

/**
 * Computes the Fresnel integrals S(x) and C(x) as one row of two cells.
 * @customfunction FRESNEL
 * @param x Dimensionless finite real number.
 * @returns One row of two dimensionless cells.
 */
export function fresnel(x: number): number[][] {
  return call((): number[][] => {
    const pair = engine().f64.fresnel(x);
    return [[pair[0], pair[1]]];
  });
}

/**
 * Computes the sine and cosine integrals Si(x) and Ci(x) as one row of two cells.
 * @customfunction SIN_COS_INTEGRAL
 * @param x Dimensionless finite real number > 0.
 * @returns One row of two dimensionless cells.
 */
export function sin_cos_integral(x: number): number[][] {
  return call((): number[][] => {
    const pair = engine().f64.sinCosIntegral(x);
    return [[pair[0], pair[1]]];
  });
}

/**
 * Computes the Bessel function of the first kind J of real order nu.
 * @customfunction BESSEL_J_NU
 * @param nu Real order, |nu| at most 200.
 * @param x Dimensionless coordinate from 0 to 100000.
 * @returns Dimensionless value.
 */
export function bessel_j_nu(nu: number, x: number): number {
  return call((): number => engine().f64.besselJNu(nu, x));
}
/**
 * Computes the Bessel function of the second kind Y of real order nu.
 * @customfunction BESSEL_Y_NU
 * @param nu Real order, |nu| at most 200.
 * @param x Dimensionless coordinate from 0 to 100000.
 * @returns Dimensionless value.
 */
export function bessel_y_nu(nu: number, x: number): number {
  return call((): number => engine().f64.besselYNu(nu, x));
}
/**
 * Computes the modified Bessel function of the first kind I of real order nu.
 * @customfunction BESSEL_I_NU
 * @param nu Real order, |nu| at most 200.
 * @param x Dimensionless coordinate from 0 to 100000.
 * @returns Dimensionless value.
 */
export function bessel_i_nu(nu: number, x: number): number {
  return call((): number => engine().f64.besselINu(nu, x));
}
/**
 * Computes the modified Bessel function of the second kind K of real order nu.
 * @customfunction BESSEL_K_NU
 * @param nu Real order, |nu| at most 200.
 * @param x Dimensionless coordinate from 0 to 100000.
 * @returns Dimensionless value.
 */
export function bessel_k_nu(nu: number, x: number): number {
  return call((): number => engine().f64.besselKNu(nu, x));
}
/**
 * Computes exp(-x) times the modified Bessel function I of real order nu.
 * @customfunction BESSEL_I_NU_SCALED
 * @param nu Real order, |nu| at most 200.
 * @param x Dimensionless coordinate from 0 to 100000.
 * @returns Dimensionless value.
 */
export function bessel_i_nu_scaled(nu: number, x: number): number {
  return call((): number => engine().f64.besselINuScaled(nu, x));
}
/**
 * Computes exp(x) times the modified Bessel function K of real order nu.
 * @customfunction BESSEL_K_NU_SCALED
 * @param nu Real order, |nu| at most 200.
 * @param x Dimensionless coordinate from 0 to 100000.
 * @returns Dimensionless value.
 */
export function bessel_k_nu_scaled(nu: number, x: number): number {
  return call((): number => engine().f64.besselKNuScaled(nu, x));
}
/**
 * Computes the k-th positive zero of the Bessel function J of whole order n.
 * @customfunction BESSEL_J_ZERO
 * @param n Whole order from 0 to 100.
 * @param k Zero index from 1 to 1000.
 * @returns Dimensionless value.
 */
export function bessel_j_zero(n: number, k: number): number {
  return call((): number => engine().f64.besselJZero(n, k));
}
/**
 * Computes the k-th positive zero of the Bessel function Y of whole order n.
 * @customfunction BESSEL_Y_ZERO
 * @param n Whole order from 0 to 100.
 * @param k Zero index from 1 to 1000.
 * @returns Dimensionless value.
 */
export function bessel_y_zero(n: number, k: number): number {
  return call((): number => engine().f64.besselYZero(n, k));
}
/**
 * Computes the k-th positive zero of the derivative of the Bessel function J of whole order n.
 * @customfunction BESSEL_J_PRIME_ZERO
 * @param n Whole order from 0 to 100.
 * @param k Zero index from 1 to 1000.
 * @returns Dimensionless value.
 */
export function bessel_j_prime_zero(n: number, k: number): number {
  return call((): number => engine().f64.besselJPrimeZero(n, k));
}
/**
 * Computes ln(1 + e^x) without overflow.
 * @customfunction LOG1PEXP
 * @param x Dimensionless real number.
 * @returns Dimensionless value.
 */
export function log1pexp(x: number): number {
  return call((): number => engine().f64.log1pexp(x));
}
/**
 * Computes ln(1 - e^x) for x at most 0.
 * @customfunction LOG1MEXP
 * @param x Dimensionless real number at most 0; 0 gives minus infinity.
 * @returns Dimensionless value.
 */
export function log1mexp(x: number): number {
  return call((): number => engine().f64.log1mexp(x));
}
/**
 * Computes ln(e^a + e^b) without overflow.
 * @customfunction LOGADDEXP
 * @param a Dimensionless real number.
 * @param b Dimensionless real number.
 * @returns Dimensionless value.
 */
export function logaddexp(a: number, b: number): number {
  return call((): number => engine().f64.logaddexp(a, b));
}
/**
 * Computes ln(e^a - e^b) for a at least b.
 * @customfunction LOGSUBEXP
 * @param a Dimensionless real number, at least b.
 * @param b Dimensionless real number, at most a.
 * @returns Dimensionless value.
 */
export function logsubexp(a: number, b: number): number {
  return call((): number => engine().f64.logsubexp(a, b));
}
/**
 * Computes ln of the sum of e^x over one range, without overflow.
 * @customfunction LOGSUMEXP
 * @param xs One range of dimensionless real numbers; an empty range gives minus infinity.
 * @returns Dimensionless value.
 */
export function logsumexp(xs: number[][]): number {
  return call((): number => engine().f64.logsumexp(cells(xs)));
}
/**
 * Computes ln|s| and the sign of s for s = sum of w e^x, over two ranges of the same size; the result is one row with ln|s| and the sign.
 * @customfunction LOGSUMEXP_WEIGHTED
 * @param xs One range of dimensionless real numbers.
 * @param weights One range of real weights, the same size as xs.
 * @returns One row: ln|s| and the sign of s (1, -1, or 0 when s is 0).
 */
export function logsumexp_weighted(xs: number[][], weights: number[][]): number[][] {
  return call((): number[][] => {
    const r = engine().f64.logsumexpWeighted(cells(xs), cells(weights));
    return [[r.log, r.sign]];
  });
}
/**
 * Computes the log-odds ln(p / (1 - p)).
 * @customfunction LOGIT
 * @param p Dimensionless probability from 0 to 1.
 * @returns Dimensionless value.
 */
export function logit(p: number): number {
  return call((): number => engine().f64.logit(p));
}
/**
 * Computes the logistic function 1 / (1 + e^-x).
 * @customfunction EXPIT
 * @param x Dimensionless real number.
 * @returns Dimensionless value.
 */
export function expit(x: number): number {
  return call((): number => engine().f64.expit(x));
}
/**
 * Computes ln of the logistic function without overflow.
 * @customfunction LOG_EXPIT
 * @param x Dimensionless real number.
 * @returns Dimensionless value.
 */
export function log_expit(x: number): number {
  return call((): number => engine().f64.logExpit(x));
}
/**
 * Computes x ln y, and 0 when x is 0.
 * @customfunction XLOGY
 * @param x Dimensionless real number.
 * @param y Dimensionless real number.
 * @returns Dimensionless value.
 */
export function xlogy(x: number, y: number): number {
  return call((): number => engine().f64.xlogy(x, y));
}
/**
 * Computes x ln(1 + y), and 0 when x is 0.
 * @customfunction XLOG1PY
 * @param x Dimensionless real number.
 * @param y Dimensionless real number.
 * @returns Dimensionless value.
 */
export function xlog1py(x: number, y: number): number {
  return call((): number => engine().f64.xlog1py(x, y));
}
/**
 * Computes the entropy term -x ln x; 0 at 0 and minus infinity below 0.
 * @customfunction ENTR
 * @param x Dimensionless real number.
 * @returns Dimensionless value.
 */
export function entr(x: number): number {
  return call((): number => engine().f64.entr(x));
}
/**
 * Computes the relative entropy term x ln(x / y).
 * @customfunction REL_ENTR
 * @param x Dimensionless real number.
 * @param y Dimensionless real number.
 * @returns Dimensionless value.
 */
export function rel_entr(x: number, y: number): number {
  return call((): number => engine().f64.relEntr(x, y));
}
/**
 * Computes sin(x) / x, with 1 at 0.
 * @customfunction SINC
 * @param x Angle in radian.
 * @returns Dimensionless value.
 */
export function sinc(x: number): number {
  return call((): number => engine().f64.sinc(x));
}
/**
 * Computes sin(pi x) / (pi x), with 1 at 0.
 * @customfunction SINC_PI
 * @param x Angle in half turns.
 * @returns Dimensionless value.
 */
export function sinc_pi(x: number): number {
  return call((): number => engine().f64.sincPi(x));
}
/**
 * Computes cos(x) - 1 without cancellation.
 * @customfunction COSM1
 * @param x Angle in radian.
 * @returns Dimensionless value.
 */
export function cosm1(x: number): number {
  return call((): number => engine().f64.cosm1(x));
}
/**
 * Computes (e^x - 1) / x, with 1 at 0.
 * @customfunction EXPREL
 * @param x Dimensionless real number.
 * @returns Dimensionless value.
 */
export function exprel(x: number): number {
  return call((): number => engine().f64.exprel(x));
}
/**
 * Computes x^y - 1 without cancellation.
 * @customfunction POWM1
 * @param x Dimensionless base; below 0 needs a whole y.
 * @param y Dimensionless exponent.
 * @returns Dimensionless value.
 */
export function powm1(x: number, y: number): number {
  return call((): number => engine().f64.powm1(x, y));
}
/**
 * Computes sqrt(1 + x) - 1 without cancellation.
 * @customfunction SQRT1PM1
 * @param x Dimensionless real number, at least -1.
 * @returns Dimensionless value.
 */
export function sqrt1pm1(x: number): number {
  return call((): number => engine().f64.sqrt1pm1(x));
}
/**
 * Computes ln(1 + x) - x without cancellation.
 * @customfunction LOG1PMX
 * @param x Dimensionless real number above -1.
 * @returns Dimensionless value.
 */
export function log1pmx(x: number): number {
  return call((): number => engine().f64.log1pmx(x));
}
/**
 * Computes sqrt(x² + y² + z²) without overflow or underflow.
 * @customfunction HYPOT3
 * @param x Dimensionless real number.
 * @param y Dimensionless real number.
 * @param z Dimensionless real number.
 * @returns Dimensionless value.
 */
export function hypot3(x: number, y: number, z: number): number {
  return call((): number => engine().f64.hypot3(x, y, z));
}
/**
 * Computes the chi-square probability P(X <= x).
 * @customfunction CHI2_CDF
 * @param x Dimensionless chi-square value, at least 0.
 * @param k Dimensionless degrees of freedom above 0.
 * @returns Dimensionless value.
 */
export function chi2_cdf(x: number, k: number): number {
  return call((): number => engine().f64.chi2Cdf(x, k));
}
/**
 * Computes the chi-square upper-tail probability P(X > x); a tiny tail keeps its digits.
 * @customfunction CHI2_SF
 * @param x Dimensionless chi-square value, at least 0.
 * @param k Dimensionless degrees of freedom above 0.
 * @returns Dimensionless value.
 */
export function chi2_sf(x: number, k: number): number {
  return call((): number => engine().f64.chi2Sf(x, k));
}
/**
 * Computes the chi-square value x with P(X <= x) = p.
 * @customfunction CHI_SQUARE_QUANTILE
 * @param p Dimensionless probability in [0, 1].
 * @param k Dimensionless degrees of freedom above 0.
 * @returns Dimensionless value.
 */
export function chi_square_quantile(p: number, k: number): number {
  return call((): number => engine().f64.chiSquareQuantile(p, k));
}
/**
 * Computes the chi-square value x with P(X > x) = q.
 * @customfunction CHI_SQUARE_QUANTILE_UPPER
 * @param q Dimensionless upper-tail probability in [0, 1].
 * @param k Dimensionless degrees of freedom above 0.
 * @returns Dimensionless value.
 */
export function chi_square_quantile_upper(q: number, k: number): number {
  return call((): number => engine().f64.chiSquareQuantileUpper(q, k));
}
/**
 * Computes the gamma distribution probability P(X <= x).
 * @customfunction GAMMA_DIST_CDF
 * @param x Value of the gamma variable, in the unit of scale.
 * @param shape Dimensionless shape above 0.
 * @param scale Scale above 0, in the unit of x.
 * @returns Dimensionless value.
 */
export function gamma_dist_cdf(x: number, shape: number, scale: number): number {
  return call((): number => engine().f64.gammaDistCdf(x, shape, scale));
}
/**
 * Computes the gamma distribution upper-tail probability P(X > x).
 * @customfunction GAMMA_DIST_SF
 * @param x Value of the gamma variable, in the unit of scale.
 * @param shape Dimensionless shape above 0.
 * @param scale Scale above 0, in the unit of x.
 * @returns Dimensionless value.
 */
export function gamma_dist_sf(x: number, shape: number, scale: number): number {
  return call((): number => engine().f64.gammaDistSf(x, shape, scale));
}
/**
 * Computes the gamma distribution value x with P(X <= x) = p, in the unit of scale.
 * @customfunction GAMMA_DIST_QUANTILE
 * @param p Dimensionless probability in [0, 1].
 * @param shape Dimensionless shape above 0.
 * @param scale Scale above 0, in the unit of x.
 * @returns Dimensionless value.
 */
export function gamma_dist_quantile(p: number, shape: number, scale: number): number {
  return call((): number => engine().f64.gammaDistQuantile(p, shape, scale));
}
/**
 * Computes the Poisson probability P(X <= k).
 * @customfunction POISSON_CDF
 * @param k Dimensionless count, a whole number at least 0.
 * @param mean Dimensionless mean count at least 0.
 * @returns Dimensionless value.
 */
export function poisson_cdf(k: number, mean: number): number {
  return call((): number => engine().f64.poissonCdf(k, mean));
}
/**
 * Computes the Poisson upper-tail probability P(X > k).
 * @customfunction POISSON_SF
 * @param k Dimensionless count, a whole number at least 0.
 * @param mean Dimensionless mean count at least 0.
 * @returns Dimensionless value.
 */
export function poisson_sf(k: number, mean: number): number {
  return call((): number => engine().f64.poissonSf(k, mean));
}
/**
 * Computes the Student t upper-tail probability P(T > t).
 * @customfunction STUDENT_T_SF
 * @param t Dimensionless Student t value.
 * @param df Dimensionless degrees of freedom above 0.
 * @returns Dimensionless value.
 */
export function student_t_sf(t: number, df: number): number {
  return call((): number => engine().f64.studentTSf(t, df));
}
/**
 * Computes the Student t value t with P(T <= t) = p; p = 0 or 1 gives no value.
 * @customfunction STUDENT_T_PPF
 * @param p Dimensionless probability in [0, 1].
 * @param df Dimensionless degrees of freedom above 0.
 * @returns Dimensionless value.
 */
export function student_t_ppf(p: number, df: number): number {
  return call((): number => engine().f64.studentTPpf(p, df));
}
/**
 * Computes the two-sided Student t critical value for a confidence level.
 * @customfunction STUDENT_T_TWO_SIDED_QUANTILE
 * @param confidence Dimensionless confidence level in [0, 1].
 * @param df Dimensionless degrees of freedom above 0.
 * @returns Dimensionless value.
 */
export function student_t_two_sided_quantile(confidence: number, df: number): number {
  return call((): number => engine().f64.studentTTwoSidedQuantile(confidence, df));
}
/**
 * Computes the F value x with P(F <= x) = p.
 * @customfunction F_QUANTILE
 * @param p Dimensionless probability in [0, 1].
 * @param d1 Dimensionless numerator degrees of freedom above 0.
 * @param d2 Dimensionless denominator degrees of freedom above 0.
 * @returns Dimensionless value.
 */
export function f_quantile(p: number, d1: number, d2: number): number {
  return call((): number => engine().f64.fQuantile(p, d1, d2));
}
/**
 * Computes the F value x with P(F > x) = q.
 * @customfunction F_QUANTILE_UPPER
 * @param q Dimensionless upper-tail probability in [0, 1].
 * @param d1 Dimensionless numerator degrees of freedom above 0.
 * @param d2 Dimensionless denominator degrees of freedom above 0.
 * @returns Dimensionless value.
 */
export function f_quantile_upper(q: number, d1: number, d2: number): number {
  return call((): number => engine().f64.fQuantileUpper(q, d1, d2));
}
/**
 * Computes the binomial upper-tail probability P(X > k) for n trials.
 * @customfunction BINOMIAL_SF
 * @param k Dimensionless count, a whole number at least 0.
 * @param n Dimensionless number of trials, a whole number at least 0.
 * @param p Dimensionless success probability in [0, 1].
 * @returns Dimensionless value.
 */
export function binomial_sf(k: number, n: number, p: number): number {
  return call((): number => engine().f64.binomialSf(k, n, p));
}
/**
 * Computes the negative binomial probability P(X <= k): k failures before the r-th success.
 * @customfunction NEG_BINOMIAL_CDF
 * @param k Dimensionless count, a whole number at least 0.
 * @param r Dimensionless number of successes above 0.
 * @param p Dimensionless success probability in [0, 1].
 * @returns Dimensionless value.
 */
export function neg_binomial_cdf(k: number, r: number, p: number): number {
  return call((): number => engine().f64.negBinomialCdf(k, r, p));
}
