import { call, engine } from "./engine.ts";

/**
 * Computes the complex Hurwitz zeta function, spilling real and imaginary parts.
 * @customfunction HURWITZ_ZETA_COMPLEX
 * @param re Real part of s, from 0 to 200.
 * @param im Imaginary part of s, with absolute value at most 10000.
 * @param a Real shift, greater than 0 and at most 1000.
 * @returns One row: real part, imaginary part.
 */
export function hurwitz_zeta_complex(re: number, im: number, a: number): number[][] {
  return call((): number[][] => [engine().f64.hurwitzZetaComplex(re, im, a)]);
}

/**
 * Computes the Hardy function Z(t).
 * @customfunction HARDY_Z
 * @param t Finite real coordinate with absolute value at most 1000000.
 * @returns Real Hardy function value.
 */
export function hardy_z(t: number): number {
  return call((): number => engine().f64.hardyZ(t));
}

/**
 * Computes the Gram point with the given index.
 * @customfunction GRAM_POINT
 * @param n Whole index from -1 to 10001.
 * @returns Real Gram point.
 */
export function gram_point(n: number): number {
  return call((): number => engine().f64.gramPoint(n));
}

/**
 * Computes a Dirichlet character value, spilling real and imaginary parts.
 * @customfunction DIRICHLET_CHARACTER_VALUE
 * @param q Whole modulus from 1 to 1000.
 * @param n Positive whole Conrey label coprime to q, reduced modulo q.
 * @param m Whole nonnegative argument of the character, at most 4294967295.
 * @returns One row: real part, imaginary part.
 */
export function dirichlet_character_value(q: number, n: number, m: number): number[][] {
  return call((): number[][] => [engine().f64.dirichletValue(q, n, m)]);
}

/**
 * Computes a Dirichlet L-function, spilling real and imaginary parts.
 * @customfunction DIRICHLET_L
 * @param re Real part of s, from 0 to 100.
 * @param im Imaginary part of s, with absolute value at most 1000.
 * @param q Whole modulus from 1 to 1000.
 * @param n Positive whole Conrey label coprime to q, reduced modulo q.
 * @returns One row: real part, imaginary part.
 */
export function dirichlet_l(re: number, im: number, q: number, n: number): number[][] {
  return call((): number[][] => [engine().f64.dirichletL(re, im, q, n)]);
}

/**
 * Gives the properties of a Dirichlet character.
 * @customfunction DIRICHLET_CHARACTER_INFO
 * @param q Whole modulus from 1 to 1000.
 * @param n Positive whole Conrey label coprime to q, reduced modulo q.
 * @returns One row: order, conductor, even flag (0 or 1), principal flag (0 or 1).
 */
export function dirichlet_character_info(q: number, n: number): number[][] {
  return call((): number[][] => {
    const p = engine().f64.dirichletCharacter(q, n);
    return [[p.order, p.conductor, Number(p.isEven), Number(p.isPrincipal)]];
  });
}
