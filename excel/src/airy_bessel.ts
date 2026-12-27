import { call, engine } from "./engine.ts";

/**
 * Computes the Airy function Ai(x).
 * @customfunction AIRY_AI
 * @param x Dimensionless finite real number. Large positive x gives a result that underflows to 0.
 * @returns Dimensionless value.
 */
export function airy_ai(x: number): number {
  return call((): number => engine().f64.airyAi(x));
}
/**
 * Computes the derivative Ai'(x) of the Airy function.
 * @customfunction AIRY_AIP
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function airy_aip(x: number): number {
  return call((): number => engine().f64.airyAip(x));
}
/**
 * Computes the Airy function Bi(x).
 * @customfunction AIRY_BI
 * @param x Dimensionless finite real number. Large positive x can overflow.
 * @returns Dimensionless value.
 */
export function airy_bi(x: number): number {
  return call((): number => engine().f64.airyBi(x));
}
/**
 * Computes the derivative Bi'(x) of the Airy function.
 * @customfunction AIRY_BIP
 * @param x Dimensionless finite real number. Large positive x can overflow.
 * @returns Dimensionless value.
 */
export function airy_bip(x: number): number {
  return call((): number => engine().f64.airyBip(x));
}
/**
 * Computes the scaled Airy function exp(2/3 x^(3/2)) Ai(x).
 * @customfunction AIRY_AIE
 * @param x Dimensionless finite real number >= 0.
 * @returns Dimensionless value.
 */
export function airy_aie(x: number): number {
  return call((): number => engine().f64.airyAie(x));
}
/**
 * Computes the scaled derivative of the Airy function Ai.
 * @customfunction AIRY_AIPE
 * @param x Dimensionless finite real number >= 0.
 * @returns Dimensionless value.
 */
export function airy_aipe(x: number): number {
  return call((): number => engine().f64.airyAipe(x));
}
/**
 * Computes the scaled Airy function exp(-2/3 x^(3/2)) Bi(x).
 * @customfunction AIRY_BIE
 * @param x Dimensionless finite real number >= 0.
 * @returns Dimensionless value.
 */
export function airy_bie(x: number): number {
  return call((): number => engine().f64.airyBie(x));
}
/**
 * Computes the scaled derivative of the Airy function Bi.
 * @customfunction AIRY_BIPE
 * @param x Dimensionless finite real number >= 0.
 * @returns Dimensionless value.
 */
export function airy_bipe(x: number): number {
  return call((): number => engine().f64.airyBipe(x));
}
/**
 * Computes the Bessel function J0 of the first kind.
 * @customfunction BESSEL_J0
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function bessel_j0(x: number): number {
  return call((): number => engine().f64.besselJ0(x));
}
/**
 * Computes the Bessel function J1 of the first kind.
 * @customfunction BESSEL_J1
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function bessel_j1(x: number): number {
  return call((): number => engine().f64.besselJ1(x));
}
/**
 * Computes the Bessel function Y0 of the second kind.
 * @customfunction BESSEL_Y0
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function bessel_y0(x: number): number {
  return call((): number => engine().f64.besselY0(x));
}
/**
 * Computes the Bessel function Y1 of the second kind.
 * @customfunction BESSEL_Y1
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function bessel_y1(x: number): number {
  return call((): number => engine().f64.besselY1(x));
}
/**
 * Computes the modified Bessel function I0.
 * @customfunction BESSEL_I0
 * @param x Dimensionless finite real number. Large |x| can overflow.
 * @returns Dimensionless value.
 */
export function bessel_i0(x: number): number {
  return call((): number => engine().f64.besselI0(x));
}
/**
 * Computes the modified Bessel function I1.
 * @customfunction BESSEL_I1
 * @param x Dimensionless finite real number. Large |x| can overflow.
 * @returns Dimensionless value.
 */
export function bessel_i1(x: number): number {
  return call((): number => engine().f64.besselI1(x));
}
/**
 * Computes the scaled modified Bessel function exp(-|x|) I0(x).
 * @customfunction BESSEL_I0E
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function bessel_i0e(x: number): number {
  return call((): number => engine().f64.besselI0e(x));
}
/**
 * Computes the scaled modified Bessel function exp(-|x|) I1(x).
 * @customfunction BESSEL_I1E
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function bessel_i1e(x: number): number {
  return call((): number => engine().f64.besselI1e(x));
}
/**
 * Computes the modified Bessel function K0.
 * @customfunction BESSEL_K0
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function bessel_k0(x: number): number {
  return call((): number => engine().f64.besselK0(x));
}
/**
 * Computes the modified Bessel function K1.
 * @customfunction BESSEL_K1
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function bessel_k1(x: number): number {
  return call((): number => engine().f64.besselK1(x));
}
/**
 * Computes the scaled modified Bessel function exp(x) K0(x).
 * @customfunction BESSEL_K0E
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function bessel_k0e(x: number): number {
  return call((): number => engine().f64.besselK0e(x));
}
/**
 * Computes the scaled modified Bessel function exp(x) K1(x).
 * @customfunction BESSEL_K1E
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function bessel_k1e(x: number): number {
  return call((): number => engine().f64.besselK1e(x));
}
/**
 * Computes the Bessel function Jn of the first kind and integer order n.
 * @customfunction BESSEL_JN
 * @param n Dimensionless whole-number order.
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function bessel_jn(n: number, x: number): number {
  return call((): number => engine().f64.besselJn(n, x));
}
/**
 * Computes the Bessel function Yn of the second kind and integer order n.
 * @customfunction BESSEL_YN
 * @param n Dimensionless whole-number order.
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function bessel_yn(n: number, x: number): number {
  return call((): number => engine().f64.besselYn(n, x));
}
/**
 * Computes the modified Bessel function In of integer order n.
 * @customfunction BESSEL_IN
 * @param n Dimensionless whole-number order.
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function bessel_in(n: number, x: number): number {
  return call((): number => engine().f64.besselIn(n, x));
}
/**
 * Computes the scaled modified Bessel function exp(-|x|) In(x).
 * @customfunction BESSEL_INE
 * @param n Dimensionless whole-number order.
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function bessel_ine(n: number, x: number): number {
  return call((): number => engine().f64.besselIne(n, x));
}
/**
 * Computes the modified Bessel function Kn of integer order n.
 * @customfunction BESSEL_KN
 * @param n Dimensionless whole-number order.
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function bessel_kn(n: number, x: number): number {
  return call((): number => engine().f64.besselKn(n, x));
}
/**
 * Computes the scaled modified Bessel function exp(x) Kn(x).
 * @customfunction BESSEL_KNE
 * @param n Dimensionless whole-number order.
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function bessel_kne(n: number, x: number): number {
  return call((): number => engine().f64.besselKne(n, x));
}
/**
 * Computes the spherical Bessel function j_n of the first kind.
 * @customfunction SPHERICAL_BESSEL_J
 * @param n Dimensionless whole-number order, 0 or more.
 * @param x Dimensionless finite real number.
 * @returns Dimensionless value.
 */
export function spherical_bessel_j(n: number, x: number): number {
  return call((): number => engine().f64.sphericalBesselJ(n, x));
}
/**
 * Computes the spherical Bessel function y_n of the second kind.
 * @customfunction SPHERICAL_BESSEL_Y
 * @param n Dimensionless whole-number order, 0 or more.
 * @param x Dimensionless finite real number > 0.
 * @returns Dimensionless value.
 */
export function spherical_bessel_y(n: number, x: number): number {
  return call((): number => engine().f64.sphericalBesselY(n, x));
}
/**
 * Computes the Airy values Ai(x), Ai'(x), Bi(x) and Bi'(x) in one row.
 * @customfunction AIRY
 * @param x Dimensionless finite real number.
 * @returns One row of four dimensionless values: Ai, Ai', Bi, Bi'.
 */
export function airy(x: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.airy(x))]);
}
/**
 * Computes the scaled Airy values of Ai, Ai', Bi and Bi' in one row.
 * @customfunction AIRY_SCALED
 * @param x Dimensionless finite real number >= 0.
 * @returns One row of four dimensionless scaled values.
 */
export function airy_scaled(x: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.airyScaled(x))]);
}
/**
 * Computes the Bessel functions J0 to J(len-1) at one point, in one row.
 * @customfunction BESSEL_J_FILL
 * @param x Dimensionless finite real number.
 * @param len Dimensionless whole number of orders, 0 to 10000000.
 * @returns One row of len dimensionless values, for orders 0 up.
 */
export function bessel_j_fill(x: number, len: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.besselJFill(x, len))]);
}
/**
 * Computes the Bessel functions Y0 to Y(len-1) at one point, in one row.
 * @customfunction BESSEL_Y_FILL
 * @param x Dimensionless finite real number. It must be > 0.
 * @param len Dimensionless whole number of orders, 0 to 10000000.
 * @returns One row of len dimensionless values, for orders 0 up.
 */
export function bessel_y_fill(x: number, len: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.besselYFill(x, len))]);
}
/**
 * Computes the modified Bessel functions I0 to I(len-1) at one point, in one row.
 * @customfunction BESSEL_I_FILL
 * @param x Dimensionless finite real number.
 * @param len Dimensionless whole number of orders, 0 to 10000000.
 * @returns One row of len dimensionless values, for orders 0 up.
 */
export function bessel_i_fill(x: number, len: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.besselIFill(x, len))]);
}
/**
 * Computes the scaled modified Bessel functions exp(-|x|) I0 to I(len-1) at one point, in one row.
 * @customfunction BESSEL_IE_FILL
 * @param x Dimensionless finite real number.
 * @param len Dimensionless whole number of orders, 0 to 10000000.
 * @returns One row of len dimensionless values, for orders 0 up.
 */
export function bessel_ie_fill(x: number, len: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.besselIeFill(x, len))]);
}
/**
 * Computes the modified Bessel functions K0 to K(len-1) at one point, in one row.
 * @customfunction BESSEL_K_FILL
 * @param x Dimensionless finite real number. It must be > 0.
 * @param len Dimensionless whole number of orders, 0 to 10000000.
 * @returns One row of len dimensionless values, for orders 0 up.
 */
export function bessel_k_fill(x: number, len: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.besselKFill(x, len))]);
}
/**
 * Computes the scaled modified Bessel functions exp(x) K0 to K(len-1) at one point, in one row.
 * @customfunction BESSEL_KE_FILL
 * @param x Dimensionless finite real number. It must be > 0.
 * @param len Dimensionless whole number of orders, 0 to 10000000.
 * @returns One row of len dimensionless values, for orders 0 up.
 */
export function bessel_ke_fill(x: number, len: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.besselKeFill(x, len))]);
}
/**
 * Computes the first zeros of the Airy function Ai, nearest to 0 first, in one row.
 * @customfunction AIRY_AI_ZEROS
 * @param len Dimensionless whole number of zeros, 1 or more.
 * @returns One row of len negative dimensionless zeros.
 */
export function airy_ai_zeros(len: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.airyAiZeros(len))]);
}
/**
 * Computes the first zeros of the Airy function Ai', nearest to 0 first, in one row.
 * @customfunction AIRY_AIP_ZEROS
 * @param len Dimensionless whole number of zeros, 1 or more.
 * @returns One row of len negative dimensionless zeros.
 */
export function airy_aip_zeros(len: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.airyAipZeros(len))]);
}
/**
 * Computes the first zeros of the Airy function Bi, nearest to 0 first, in one row.
 * @customfunction AIRY_BI_ZEROS
 * @param len Dimensionless whole number of zeros, 1 or more.
 * @returns One row of len negative dimensionless zeros.
 */
export function airy_bi_zeros(len: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.airyBiZeros(len))]);
}
/**
 * Computes the first zeros of the Airy function Bi', nearest to 0 first, in one row.
 * @customfunction AIRY_BIP_ZEROS
 * @param len Dimensionless whole number of zeros, 1 or more.
 * @returns One row of len negative dimensionless zeros.
 */
export function airy_bip_zeros(len: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.airyBipZeros(len))]);
}
/**
 * Computes the Bessel function J of real order nu.
 * @customfunction BESSEL_J_NU
 * @param nu Dimensionless finite real order, -200 to 200.
 * @param x Dimensionless finite real number, 0 to 100000. A region where the series loses digits gives an error.
 * @returns Dimensionless value.
 */
export function bessel_j_nu(nu: number, x: number): number {
  return call((): number => engine().f64.besselJNu(nu, x));
}
/**
 * Computes the Bessel function Y of real order nu.
 * @customfunction BESSEL_Y_NU
 * @param nu Dimensionless finite real order, -200 to 200.
 * @param x Dimensionless finite real number, 0 to 100000. A region where the series loses digits gives an error.
 * @returns Dimensionless value.
 */
export function bessel_y_nu(nu: number, x: number): number {
  return call((): number => engine().f64.besselYNu(nu, x));
}
/**
 * Computes the modified Bessel function I of real order nu.
 * @customfunction BESSEL_I_NU
 * @param nu Dimensionless finite real order, -200 to 200.
 * @param x Dimensionless finite real number, 0 to 100000. A region where the series loses digits gives an error.
 * @returns Dimensionless value.
 */
export function bessel_i_nu(nu: number, x: number): number {
  return call((): number => engine().f64.besselINu(nu, x));
}
/**
 * Computes the modified Bessel function K of real order nu.
 * @customfunction BESSEL_K_NU
 * @param nu Dimensionless finite real order, -200 to 200.
 * @param x Dimensionless finite real number, 0 to 100000. A region where the series loses digits gives an error.
 * @returns Dimensionless value.
 */
export function bessel_k_nu(nu: number, x: number): number {
  return call((): number => engine().f64.besselKNu(nu, x));
}
/**
 * Computes the scaled modified Bessel function exp(-x) I of real order nu.
 * @customfunction BESSEL_I_NU_SCALED
 * @param nu Dimensionless finite real order, -200 to 200.
 * @param x Dimensionless finite real number, 0 to 100000. A region where the series loses digits gives an error.
 * @returns Dimensionless value.
 */
export function bessel_i_nu_scaled(nu: number, x: number): number {
  return call((): number => engine().f64.besselINuScaled(nu, x));
}
/**
 * Computes the scaled modified Bessel function exp(x) K of real order nu.
 * @customfunction BESSEL_K_NU_SCALED
 * @param nu Dimensionless finite real order, -200 to 200.
 * @param x Dimensionless finite real number, 0 to 100000. A region where the series loses digits gives an error.
 * @returns Dimensionless value.
 */
export function bessel_k_nu_scaled(nu: number, x: number): number {
  return call((): number => engine().f64.besselKNuScaled(nu, x));
}
/**
 * Computes the Bessel functions J and Y of real order nu in one row.
 * @customfunction BESSEL_JY_NU
 * @param nu Dimensionless finite real order, -200 to 200.
 * @param x Dimensionless finite real number, 0 to 100000. A region where the series loses digits gives an error.
 * @returns One row of two dimensionless values: J and Y.
 */
export function bessel_jy_nu(nu: number, x: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.besselJyNu(nu, x))]);
}
/**
 * Computes the modified Bessel functions I and K of real order nu in one row.
 * @customfunction BESSEL_IK_NU
 * @param nu Dimensionless finite real order, -200 to 200.
 * @param x Dimensionless finite real number, 0 to 100000. A region where the series loses digits gives an error.
 * @returns One row of two dimensionless values: I and K.
 */
export function bessel_ik_nu(nu: number, x: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.besselIkNu(nu, x))]);
}
/**
 * Computes the k-th positive zero of the Bessel function J of whole order n.
 * @customfunction BESSEL_J_ZERO
 * @param n Dimensionless whole order, 0 to 100.
 * @param k Dimensionless whole index of the zero, 1 to 1000.
 * @returns Dimensionless value.
 */
export function bessel_j_zero(n: number, k: number): number {
  return call((): number => engine().f64.besselJZero(n, k));
}
/**
 * Computes the k-th positive zero of the Bessel function Y of whole order n.
 * @customfunction BESSEL_Y_ZERO
 * @param n Dimensionless whole order, 0 to 100.
 * @param k Dimensionless whole index of the zero, 1 to 1000.
 * @returns Dimensionless value.
 */
export function bessel_y_zero(n: number, k: number): number {
  return call((): number => engine().f64.besselYZero(n, k));
}
/**
 * Computes the k-th positive zero of the derivative of the Bessel function J of whole order n.
 * @customfunction BESSEL_J_PRIME_ZERO
 * @param n Dimensionless whole order, 0 to 100.
 * @param k Dimensionless whole index of the zero, 1 to 1000.
 * @returns Dimensionless value.
 */
export function bessel_j_prime_zero(n: number, k: number): number {
  return call((): number => engine().f64.besselJPrimeZero(n, k));
}
/**
 * Computes the first positive zeros of the Bessel function J of whole order n, in one row.
 * @customfunction BESSEL_J_ZEROS
 * @param n Dimensionless whole order, 0 to 100.
 * @param len Dimensionless whole number of zeros, 0 to 1000.
 * @returns One row of len positive dimensionless zeros.
 */
export function bessel_j_zeros(n: number, len: number): number[][] {
  return call((): number[][] => [Array.from(engine().f64.besselJZeros(n, len))]);
}
