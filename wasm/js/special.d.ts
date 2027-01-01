import type { NumberForms } from './number-forms.js';
export type { Ratio, RatioInput } from './number-forms.js';

export declare const KIND: Readonly<{
  OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NO_CONVERGENCE: 3;
  NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100;
}>;

export declare class SpecialError extends Error {
  name: string;
  code: number;
  kind: number;
  kindName: string;
  position: number;
  field: string;
  reason: string;
  constructor(code: number, kindName: string, field?: string, reason?: string);
}

/** File name of the module that the npm package holds next to special.js. */
export declare const WASM_FILE: "ricemath_special_wasm.wasm";

/** With no argument, load the .wasm file packaged next to special.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Special>;

/** A measured input: a nominal value and its standard deviation, in the units of the input. */
export interface Measured {
  value: number;
  stdDev: number;
}

/** A warning of a measured call. */
export interface MeasuredWarning {
  kind: "near_limit";
  input: string;
}

/** Result of a call with a measured input: the value, its standard deviation and the gradient. */
export interface MeasuredResult {
  value: number;
  stdDev: number;
  /** Partial derivative of the value for each argument, in argument order. */
  gradient: number[];
  warnings: MeasuredWarning[];
  unavailable: string[];
}

/** The options of a bulk call with statistics. Every part is optional. */
export interface BulkStatisticsOptions {
  limits?: number[];
  histogram?: { low: number; high: number; bins: number };
  groups?: { ids: ArrayLike<number>; count: number };
  firstRow?: number;
}
/** The numbers of one summary of the results; a value that is not finite is counted in `failed`. */
export interface BulkSummary {
  count: number; failed: number; mean: number; stdDev: number;
  minRow: number; min: number; maxRow: number; max: number;
}
/** The statistics of a bulk call. */
export interface BulkStatistics {
  summary: BulkSummary;
  limits: { limit: number; below: number; atOrAbove: number }[];
  histogram?: { low: number; high: number; below: number; above: number; counts: number[] };
  groups: BulkSummary[];
}
export interface Functions extends NumberForms {
  betaIncC(a: number, b: number, x: number): number;
  betaIncC(a: number | Measured, b: number | Measured, x: number | Measured): MeasuredResult;
  studentTCdf(df: number, t: number): number;
  studentTCdf(df: number | Measured, t: number | Measured): MeasuredResult;
  fCdf(d1: number, d2: number, x: number): number;
  fCdf(d1: number | Measured, d2: number | Measured, x: number | Measured): MeasuredResult;
  fSf(d1: number, d2: number, x: number): number;
  fSf(d1: number | Measured, d2: number | Measured, x: number | Measured): MeasuredResult;
  binomialCdf(k: number, n: number, p: number): number;
  binomialCdf(k: number | Measured, n: number | Measured, p: number | Measured): MeasuredResult;
  expintEn(n: number, x: number): number;
  expintEn(n: number | Measured, x: number | Measured): MeasuredResult;
  expintE1(x: number): number;
  expintE1(x: number | Measured): MeasuredResult;
  polygamma(n: number, x: number): number;
  polygamma(n: number | Measured, x: number | Measured): MeasuredResult;
  hurwitzZeta(s: number, q: number): number;
  hurwitzZeta(s: number | Measured, q: number | Measured): MeasuredResult;
  zeta(s: number): number;
  zeta(s: number | Measured): MeasuredResult;
  zetac(s: number): number;
  zetac(s: number | Measured): MeasuredResult;
  dilog(x: number): number;
  dilog(x: number | Measured): MeasuredResult;
  dirichletEta(s: number): number;
  dirichletEta(s: number | Measured): MeasuredResult;
  struveH0(x: number): number;
  struveH0(x: number | Measured): MeasuredResult;
  struveH1(x: number): number;
  struveH1(x: number | Measured): MeasuredResult;
  struveL0(x: number): number;
  struveL0(x: number | Measured): MeasuredResult;
  struveL1(x: number): number;
  struveL1(x: number | Measured): MeasuredResult;
  /** Airy: Ai, Ai', Bi, Bi' in this order. airyScaled: the same four, scaled. The `*Fill` members return orders 0 to len - 1; the `*Zeros` members return the first len zeros. */
  airyAi(x: number): number;
  airyAip(x: number): number;
  airyBi(x: number): number;
  airyBip(x: number): number;
  airyAie(x: number): number;
  airyAipe(x: number): number;
  airyBie(x: number): number;
  airyBipe(x: number): number;
  besselJ0(x: number): number;
  besselJ1(x: number): number;
  besselY0(x: number): number;
  besselY1(x: number): number;
  besselI0(x: number): number;
  besselI1(x: number): number;
  besselI0e(x: number): number;
  besselI1e(x: number): number;
  besselK0(x: number): number;
  besselK1(x: number): number;
  besselK0e(x: number): number;
  besselK1e(x: number): number;
  sphericalBesselJ(n: number, x: number): number;
  sphericalBesselY(n: number, x: number): number;
  besselJn(n: number, x: number): number;
  besselYn(n: number, x: number): number;
  besselIn(n: number, x: number): number;
  besselIne(n: number, x: number): number;
  besselKn(n: number, x: number): number;
  besselKne(n: number, x: number): number;
  airy(x: number): Float64Array;
  airyScaled(x: number): Float64Array;
  besselJFill(x: number, len: number): Float64Array;
  besselYFill(x: number, len: number): Float64Array;
  besselIFill(x: number, len: number): Float64Array;
  besselIeFill(x: number, len: number): Float64Array;
  besselKFill(x: number, len: number): Float64Array;
  besselKeFill(x: number, len: number): Float64Array;
  airyAiZeros(len: number): Float64Array;
  airyAipZeros(len: number): Float64Array;
  airyBiZeros(len: number): Float64Array;
  airyBipZeros(len: number): Float64Array;
  fresnelC(x: number): number;
  fresnelC(x: number | Measured): MeasuredResult;
  fresnelS(x: number): number;
  fresnelS(x: number | Measured): MeasuredResult;
  fresnelF(x: number): number;
  fresnelF(x: number | Measured): MeasuredResult;
  fresnelG(x: number): number;
  fresnelG(x: number | Measured): MeasuredResult;
  sinIntegral(x: number): number;
  sinIntegral(x: number | Measured): MeasuredResult;
  sinIntegralSi(x: number): number;
  sinIntegralSi(x: number | Measured): MeasuredResult;
  cosIntegral(x: number): number;
  cosIntegral(x: number | Measured): MeasuredResult;
  cosIntegralCin(x: number): number;
  cosIntegralCin(x: number | Measured): MeasuredResult;
  sinhIntegral(x: number): number;
  sinhIntegral(x: number | Measured): MeasuredResult;
  coshIntegral(x: number): number;
  coshIntegral(x: number | Measured): MeasuredResult;
  trigIntegralF(x: number): number;
  trigIntegralF(x: number | Measured): MeasuredResult;
  trigIntegralG(x: number): number;
  trigIntegralG(x: number | Measured): MeasuredResult;
  expintEin(x: number): number;
  expintEin(x: number | Measured): MeasuredResult;
  expintEi(x: number): number;
  expintEi(x: number | Measured): MeasuredResult;
  expintEiScaled(x: number): number;
  expintEiScaled(x: number | Measured): MeasuredResult;
  logIntegral(x: number): number;
  logIntegral(x: number | Measured): MeasuredResult;
  logIntegralOffset(x: number): number;
  logIntegralOffset(x: number | Measured): MeasuredResult;
  /** The pair [S(x), C(x)] of the Fresnel integrals. */
  fresnel(x: number): [number, number];
  /** The pair [Si(x), Ci(x)] for x > 0. */
  sinCosIntegral(x: number): [number, number];

  erfi(x: number): number;
  erfi(x: number | Measured): MeasuredResult;
  lnErfc(x: number): number;
  lnErfc(x: number | Measured): MeasuredResult;
  normalCdf(x: number): number;
  normalCdf(x: number | Measured): MeasuredResult;
  lnNormalCdf(x: number): number;
  lnNormalCdf(x: number | Measured): MeasuredResult;
  normalQuantile(p: number): number;
  normalQuantile(p: number | Measured): MeasuredResult;
  normalQuantileUpper(q: number): number;
  normalQuantileUpper(q: number | Measured): MeasuredResult;
  lnNormalQuantile(ln_p: number): number;
  lnNormalQuantile(ln_p: number | Measured): MeasuredResult;
  binomial(n: number, k: number): number;
  binomial(n: number | Measured, k: number | Measured): MeasuredResult;
  lnBinomial(n: number, k: number): number;
  lnBinomial(n: number | Measured, k: number | Measured): MeasuredResult;
  lnPochhammer(x: number, n: number): number;
  lnPochhammer(x: number | Measured, n: number | Measured): MeasuredResult;

  call(name: string, args: number[]): Float64Array;
  /**
   * One call across the module boundary for a whole column. A column of length 1 is used for every
   * row. A bad row has NaN in `value` and a status that is not 0 (1 invalid input, 2 no value,
   * 3 no convergence).
   */
  callArray(name: string, ...columns: Float64Array[]): { value: Float64Array; status: Int32Array };
  /**
   * The same call with statistics: an options object as the last argument. The result has the same
   * `value` and `status`, and `stats` with named fields. The numbers are made in the library.
   * `groups.ids` has one group number for each row of the whole file; `firstRow` is the row number
   * of the first row of this chunk.
   */
  callArray(name: string, ...args: [...columns: Float64Array[], options: BulkStatisticsOptions]): {
    value: Float64Array; status: Int32Array; stats: BulkStatistics;
  };
  /** Joins two statistics results made with the same options; equals the statistics of the joined data. */
  mergeStats(a: BulkStatistics, b: BulkStatistics): BulkStatistics;
  beta(a: number, b: number): number;
  beta(a: number | Measured, b: number | Measured): MeasuredResult;
  betaInc(a: number, b: number, x: number): number;
  betaInc(a: number | Measured, b: number | Measured, x: number | Measured): MeasuredResult;
  betaIncInv(a: number, b: number, p: number): number;
  betaIncInv(a: number | Measured, b: number | Measured, p: number | Measured): MeasuredResult;
  dawson(x: number): number;
  dawson(x: number | Measured): MeasuredResult;
  digamma(x: number): number;
  digamma(x: number | Measured): MeasuredResult;
  erf(x: number): number;
  erf(x: number | Measured): MeasuredResult;
  erfInv(p: number): number;
  erfInv(p: number | Measured): MeasuredResult;
  erfc(x: number): number;
  erfc(x: number | Measured): MeasuredResult;
  erfcInv(q: number): number;
  erfcInv(q: number | Measured): MeasuredResult;
  log1pexp(x: number): number;
  log1mexp(x: number): number;
  logaddexp(a: number, b: number): number;
  logsubexp(a: number, b: number): number;
  logsumexp(xs: ArrayLike<number>): number;
  logsumexpWeighted(xs: ArrayLike<number>, weights: ArrayLike<number>): { log: number; sign: number };
  logit(p: number): number;
  expit(x: number): number;
  logExpit(x: number): number;
  xlogy(x: number, y: number): number;
  xlog1py(x: number, y: number): number;
  entr(x: number): number;
  relEntr(x: number, y: number): number;
  sinc(x: number): number;
  sincPi(x: number): number;
  cosm1(x: number): number;
  exprel(x: number): number;
  powm1(x: number, y: number): number;
  sqrt1pm1(x: number): number;
  log1pmx(x: number): number;
  hypot3(x: number, y: number, z: number): number;

  /** Bessel J of real order nu. Large x or nu near a whole number may be refused. */
  besselJNu(nu: number, x: number): number;
  /** Bessel Y of real order nu. */
  besselYNu(nu: number, x: number): number;
  /** Modified Bessel I of real order nu. */
  besselINu(nu: number, x: number): number;
  /** Modified Bessel K of real order nu. */
  besselKNu(nu: number, x: number): number;
  /** exp(-x) I of real order nu. */
  besselINuScaled(nu: number, x: number): number;
  /** exp(x) K of real order nu. */
  besselKNuScaled(nu: number, x: number): number;
  /** The pair [J, Y] of real order nu. */
  besselJyNu(nu: number, x: number): [number, number];
  /** The pair [I, K] of real order nu. */
  besselIkNu(nu: number, x: number): [number, number];
  /** The k-th positive zero of J of whole order n. */
  besselJZero(n: number, k: number): number;
  /** The k-th positive zero of Y of whole order n. */
  besselYZero(n: number, k: number): number;
  /** The k-th positive zero of the derivative of J of whole order n. */
  besselJPrimeZero(n: number, k: number): number;
  /** The first len positive zeros of J of whole order n. */
  besselJZeros(n: number, len: number): Float64Array;

  /** Chi-square P(X <= x), x >= 0, k > 0. Plain numbers. */
  chi2Cdf(x: number, k: number): number;
  /** Chi-square P(X > x). */
  chi2Sf(x: number, k: number): number;
  /** Chi-square quantile for a lower-tail probability p in [0, 1]. */
  chiSquareQuantile(p: number, k: number): number;
  /** Chi-square quantile for an upper-tail probability q in [0, 1]. */
  chiSquareQuantileUpper(q: number, k: number): number;
  /** Gamma distribution P(shape, x / scale); x and scale share one unit. */
  gammaDistCdf(x: number, shape: number, scale: number): number;
  gammaDistSf(x: number, shape: number, scale: number): number;
  /** Gamma quantile, in the unit of scale. */
  gammaDistQuantile(p: number, shape: number, scale: number): number;
  /** Poisson P(X <= k) for a whole k >= 0 and mean >= 0. */
  poissonCdf(k: number, mean: number): number;
  poissonSf(k: number, mean: number): number;
  /** Student t P(T > t). */
  studentTSf(t: number, df: number): number;
  /** Student t quantile; SpecialError (no value) at p = 0 and 1. */
  studentTPpf(p: number, df: number): number;
  studentTTwoSidedQuantile(confidence: number, df: number): number;
  fQuantile(p: number, d1: number, d2: number): number;
  fQuantileUpper(q: number, d1: number, d2: number): number;
  /** Binomial P(X > k) for whole k and n. */
  binomialSf(k: number, n: number, p: number): number;
  /** Negative binomial P(X <= k): k failures before the r-th success. */
  negBinomialCdf(k: number, r: number, p: number): number;

  /** zeta(s) for s = re + i im, as [re, im]. |re| <= 200, |im| <= 10000, not s = 1. */
  zetaComplex(re: number, im: number): [number, number];
  /** The Hurwitz zeta function of s = re + i im and a, as [re, im]. 0 <= re <= 200, 0 < a <= 1000. */
  hurwitzZetaComplex(re: number, im: number, a: number): [number, number];
  /** The Riemann-Siegel theta function in radians, |t| <= 1e6. */
  riemannSiegelTheta(t: number): number;
  /** The Hardy function Z(t), |t| <= 1e6. */
  hardyZ(t: number): number;
  /** The Gram point g_n, -1 <= n <= 10001. */
  gramPoint(n: number): number;
  /** The imaginary part of the n-th zero of zeta, 1 <= n <= 10000. */
  zetaZero(n: number): number;
  /** The Stieltjes constant gamma_k, 0 <= k <= 20. */
  stieltjesGamma(k: number): number;
  /** The value chi(m) of the Dirichlet character q, n (label of Conrey), as [re, im]. */
  dirichletValue(q: number, n: number, m: number): [number, number];
  /** L(s, chi) for s = re + i im, 0 <= re <= 100, |im| <= 1000, as [re, im]. */
  dirichletL(re: number, im: number, q: number, n: number): [number, number];
  /** The order, conductor, parity and principal flag of the Dirichlet character q, n. */
  dirichletCharacter(q: number, n: number): {
    order: number; conductor: number; isEven: boolean; isPrincipal: boolean;
  };
  erfcx(x: number): number;
  erfcx(x: number | Measured): MeasuredResult;
  gamma(x: number): number;
  gamma(x: number | Measured): MeasuredResult;
  gammaP(a: number, x: number): number;
  gammaP(a: number | Measured, x: number | Measured): MeasuredResult;
  gammaPInv(a: number, p: number): number;
  gammaPInv(a: number | Measured, p: number | Measured): MeasuredResult;
  gammaQ(a: number, x: number): number;
  gammaQ(a: number | Measured, x: number | Measured): MeasuredResult;
  gammaQInv(a: number, q: number): number;
  gammaQInv(a: number | Measured, q: number | Measured): MeasuredResult;
  gammaRatio(a: number, b: number): number;
  gammaRatio(a: number | Measured, b: number | Measured): MeasuredResult;
  gammaSign(x: number): number;
  gammaSign(x: number | Measured): MeasuredResult;
  lnBeta(a: number, b: number): number;
  lnBeta(a: number | Measured, b: number | Measured): MeasuredResult;
  lnGamma(x: number): number;
  lnGamma(x: number | Measured): MeasuredResult;
  pochhammer(x: number, n: number): number;
  pochhammer(x: number | Measured, n: number | Measured): MeasuredResult;
  trigamma(x: number): number;
  trigamma(x: number | Measured): MeasuredResult;
}

export interface Special {
  version: string;
  exports: WebAssembly.Exports & {
    memory: WebAssembly.Memory;
    rm_special_wasm_args(count: number): number;
    rm_special_wasm_call(id: number): number;
    rm_special_wasm_call_bulk(id: number, rows: number, lenA: number, lenB: number): number;
    rm_special_wasm_call_f32(id: number): number;
    rm_special_wasm_call_u(id: number): number;
    rm_special_wasm_call_u_f32(id: number): number;
    rm_special_wasm_arg_name(id: number, index: number): number;
    rm_special_wasm_result_ptr(): number;
    rm_special_wasm_result_len(): number;
    rm_special_wasm_detail_ptr(): number;
    rm_special_wasm_function_count(): number;
    rm_special_wasm_function_name(id: number): number;
    rm_special_wasm_kind_name(code: number): number;
    rm_special_wasm_version(): number;
  };
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
