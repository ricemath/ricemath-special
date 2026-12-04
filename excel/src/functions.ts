import { call, engine } from "./engine.ts";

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
