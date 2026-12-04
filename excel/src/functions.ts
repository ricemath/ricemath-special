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
