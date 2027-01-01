import { engine } from "./engine.ts";
import {
  numeric,
  measured,
  invoke,
  reserve,
  text,
  registryId,
  registryIndex,
  batch,
} from "./native.ts";
import type { Cell } from "./measured.ts";

/**
 * Computes bose einstein.
 * @customfunction BOSE_EINSTEIN
 * @param s Finite dimensionless argument; the core checks the function domain.
 * @param x Finite dimensionless argument; the core checks the function domain.
 * @returns Dimensionless function value.
 */
export function bose_einstein(s: number, x: number): number {
  return numeric("bose_einstein", [s, x], 1)[0] ?? 0;
}

/**
 * Computes fermi dirac.
 * @customfunction FERMI_DIRAC
 * @param s Finite dimensionless argument; the core checks the function domain.
 * @param x Finite dimensionless argument; the core checks the function domain.
 * @returns Dimensionless function value.
 */
export function fermi_dirac(s: number, x: number): number {
  return numeric("fermi_dirac", [s, x], 1)[0] ?? 0;
}

/**
 * Computes fermi dirac half.
 * @customfunction FERMI_DIRAC_HALF
 * @param x Finite dimensionless argument; the core checks the function domain.
 * @returns Dimensionless function value.
 */
export function fermi_dirac_half(x: number): number {
  return numeric("fermi_dirac_half", [x], 1)[0] ?? 0;
}

/**
 * Computes fermi dirac minus half.
 * @customfunction FERMI_DIRAC_MINUS_HALF
 * @param x Finite dimensionless argument; the core checks the function domain.
 * @returns Dimensionless function value.
 */
export function fermi_dirac_minus_half(x: number): number {
  return numeric("fermi_dirac_minus_half", [x], 1)[0] ?? 0;
}

/**
 * Computes fermi dirac three halves.
 * @customfunction FERMI_DIRAC_THREE_HALVES
 * @param x Finite dimensionless argument; the core checks the function domain.
 * @returns Dimensionless function value.
 */
export function fermi_dirac_three_halves(x: number): number {
  return numeric("fermi_dirac_three_halves", [x], 1)[0] ?? 0;
}

/**
 * Computes hyp1f1.
 * @customfunction HYP1F1
 * @param a Finite dimensionless argument; the core checks the function domain.
 * @param b Finite dimensionless argument; the core checks the function domain.
 * @param x Finite dimensionless argument; the core checks the function domain.
 * @returns Dimensionless function value.
 */
export function hyp1f1(a: number, b: number, x: number): number {
  return numeric("hyp1f1", [a, b, x], 1)[0] ?? 0;
}

/**
 * Computes hyp1f1 regularized.
 * @customfunction HYP1F1_REGULARIZED
 * @param a Finite dimensionless argument; the core checks the function domain.
 * @param b Finite dimensionless argument; the core checks the function domain.
 * @param x Finite dimensionless argument; the core checks the function domain.
 * @returns Dimensionless function value.
 */
export function hyp1f1_regularized(a: number, b: number, x: number): number {
  return numeric("hyp1f1_regularized", [a, b, x], 1)[0] ?? 0;
}

/**
 * Computes hyp2f1.
 * @customfunction HYP2F1
 * @param a Finite dimensionless argument; the core checks the function domain.
 * @param b Finite dimensionless argument; the core checks the function domain.
 * @param c Finite dimensionless argument; the core checks the function domain.
 * @param x Finite dimensionless argument; the core checks the function domain.
 * @returns Dimensionless function value.
 */
export function hyp2f1(a: number, b: number, c: number, x: number): number {
  return numeric("hyp2f1", [a, b, c, x], 1)[0] ?? 0;
}

/**
 * Computes hyp2f1 regularized.
 * @customfunction HYP2F1_REGULARIZED
 * @param a Finite dimensionless argument; the core checks the function domain.
 * @param b Finite dimensionless argument; the core checks the function domain.
 * @param c Finite dimensionless argument; the core checks the function domain.
 * @param x Finite dimensionless argument; the core checks the function domain.
 * @returns Dimensionless function value.
 */
export function hyp2f1_regularized(a: number, b: number, c: number, x: number): number {
  return numeric("hyp2f1_regularized", [a, b, c, x], 1)[0] ?? 0;
}

/**
 * Computes erf complex.
 * @customfunction ERF_COMPLEX
 * @param re Finite dimensionless argument; the core checks the function domain.
 * @param im Finite dimensionless argument; the core checks the function domain.
 * @returns One row: real part, imaginary part.
 */
export function erf_complex(re: number, im: number): number[][] {
  return [numeric("erf_complex", [re, im], 2)];
}

/**
 * Computes erfc complex.
 * @customfunction ERFC_COMPLEX
 * @param re Finite dimensionless argument; the core checks the function domain.
 * @param im Finite dimensionless argument; the core checks the function domain.
 * @returns One row: real part, imaginary part.
 */
export function erfc_complex(re: number, im: number): number[][] {
  return [numeric("erfc_complex", [re, im], 2)];
}

/**
 * Computes erfi complex.
 * @customfunction ERFI_COMPLEX
 * @param re Finite dimensionless argument; the core checks the function domain.
 * @param im Finite dimensionless argument; the core checks the function domain.
 * @returns One row: real part, imaginary part.
 */
export function erfi_complex(re: number, im: number): number[][] {
  return [numeric("erfi_complex", [re, im], 2)];
}

/**
 * Computes faddeeva w.
 * @customfunction FADDEEVA_W
 * @param re Finite dimensionless argument; the core checks the function domain.
 * @param im Finite dimensionless argument; the core checks the function domain.
 * @returns One row: real part, imaginary part.
 */
export function faddeeva_w(re: number, im: number): number[][] {
  return [numeric("faddeeva_w", [re, im], 2)];
}

/**
 * Computes bose einstein with input standard deviations.
 * @customfunction BOSE_EINSTEIN_U
 * @param s Dimensionless input or its nonnegative standard deviation.
 * @param x Dimensionless input or its nonnegative standard deviation.
 * @param s_sd Dimensionless input or its nonnegative standard deviation.
 * @param x_sd Dimensionless input or its nonnegative standard deviation.
 * @returns One row: value, standard deviation, note.
 */
export function bose_einstein_u(s: number, x: number, s_sd: number, x_sd: number): Cell[][] {
  return measured("bose_einstein_u", [s, x], [s_sd, x_sd]);
}

/**
 * Computes bose einstein with input standard deviations.
 * @customfunction BOSE_EINSTEIN_PROPAGATE
 * @param s Dimensionless input or its nonnegative standard deviation.
 * @param x Dimensionless input or its nonnegative standard deviation.
 * @param s_sd Dimensionless input or its nonnegative standard deviation.
 * @param x_sd Dimensionless input or its nonnegative standard deviation.
 * @param correlation Row-major input correlation matrix.
 * @returns One row: value, standard deviation, note, then input derivatives.
 */
export function bose_einstein_propagate(
  s: number,
  x: number,
  s_sd: number,
  x_sd: number,
  correlation: number[][],
): Cell[][] {
  return measured("bose_einstein_propagate", [s, x], [s_sd, x_sd], correlation);
}

/**
 * Computes fermi dirac with input standard deviations.
 * @customfunction FERMI_DIRAC_U
 * @param s Dimensionless input or its nonnegative standard deviation.
 * @param x Dimensionless input or its nonnegative standard deviation.
 * @param s_sd Dimensionless input or its nonnegative standard deviation.
 * @param x_sd Dimensionless input or its nonnegative standard deviation.
 * @returns One row: value, standard deviation, note.
 */
export function fermi_dirac_u(s: number, x: number, s_sd: number, x_sd: number): Cell[][] {
  return measured("fermi_dirac_u", [s, x], [s_sd, x_sd]);
}

/**
 * Computes fermi dirac with input standard deviations.
 * @customfunction FERMI_DIRAC_PROPAGATE
 * @param s Dimensionless input or its nonnegative standard deviation.
 * @param x Dimensionless input or its nonnegative standard deviation.
 * @param s_sd Dimensionless input or its nonnegative standard deviation.
 * @param x_sd Dimensionless input or its nonnegative standard deviation.
 * @param correlation Row-major input correlation matrix.
 * @returns One row: value, standard deviation, note, then input derivatives.
 */
export function fermi_dirac_propagate(
  s: number,
  x: number,
  s_sd: number,
  x_sd: number,
  correlation: number[][],
): Cell[][] {
  return measured("fermi_dirac_propagate", [s, x], [s_sd, x_sd], correlation);
}

/**
 * Computes hyp1f1 with input standard deviations.
 * @customfunction HYP1F1_U
 * @param a Dimensionless input or its nonnegative standard deviation.
 * @param b Dimensionless input or its nonnegative standard deviation.
 * @param x Dimensionless input or its nonnegative standard deviation.
 * @param a_sd Dimensionless input or its nonnegative standard deviation.
 * @param b_sd Dimensionless input or its nonnegative standard deviation.
 * @param x_sd Dimensionless input or its nonnegative standard deviation.
 * @returns One row: value, standard deviation, note.
 */
export function hyp1f1_u(
  a: number,
  b: number,
  x: number,
  a_sd: number,
  b_sd: number,
  x_sd: number,
): Cell[][] {
  return measured("hyp1f1_u", [a, b, x], [a_sd, b_sd, x_sd]);
}

/**
 * Gives the number of entries in the C bulk registry.
 * @customfunction FUNCTION_COUNT
 * @returns Number of C bulk functions.
 */
export function function_count(): number {
  return invoke("function_count", []);
}
/**
 * Finds a C bulk registry ID by name.
 * @customfunction FUNCTION_ID
 * @param name Exact C bulk function name without the rm_special prefix.
 * @returns Zero-based C bulk ID.
 */
export function function_id(name: string): number {
  return registryId(name);
}
/**
 * Gives the arity of a C bulk registry entry.
 * @customfunction FUNCTION_ARITY
 * @param id Zero-based C bulk ID.
 * @returns Input argument count.
 */
export function function_arity(id: number): number {
  return invoke("function_arity", [registryIndex(id)]);
}
/**
 * Gives the name of a C bulk registry entry.
 * @customfunction FUNCTION_NAME
 * @param id Zero-based C bulk ID.
 * @returns Exact function name.
 */
export function function_name(id: number): string {
  registryIndex(id);
  const out = reserve(128);
  invoke("function_name", [id, out, 128]);
  return text(out, 128);
}
/**
 * Evaluates a C bulk function on rows of a worksheet range.
 * @customfunction CALL_BATCH
 * @param name Exact function name in the C bulk registry.
 * @param inputs One row per call, one column per input argument.
 * @returns Rows of value and status; failed rows contain NaN and a nonzero status.
 */
export function call_batch(name: string, inputs: number[][]): number[][] {
  return batch(name, inputs);
}
