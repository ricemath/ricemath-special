import { errorCell } from "./engine.ts";
import {
  numeric,
  measured,
  invoke,
  reserve,
  text,
  registryId,
  registryIndex,
  batch,
  check,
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
  check(invoke("function_name", [id, out, 128]));
  return text(out, 128);
}
/**
 * Evaluates a C bulk function on rows of a worksheet range.
 * @customfunction CALL_BATCH
 * @param name Exact function name in the C bulk registry.
 * @param inputs One row per call, one column per input argument.
 * @returns Rows of value and status; failed rows contain an error cell and a nonzero status.
 */
export function call_batch(name: string, inputs: number[][]): Cell[][] {
  return batch(name, inputs);
}

/**
 * Computes hyperu.
 * @customfunction HYPERU
 * @param a Finite argument; the core checks the function domain.
 * @param b Finite argument; the core checks the function domain.
 * @param x Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function hyperu(a: number, b: number, x: number): number {
  return numeric("hyperu", [a, b, x], 1)[0] ?? 0;
}

/**
 * Computes ln hyp1f1.
 * @customfunction LN_HYP1F1
 * @param a Finite argument; the core checks the function domain.
 * @param b Finite argument; the core checks the function domain.
 * @param x Finite argument; the core checks the function domain.
 * @returns One row: logarithm of the absolute value, sign.
 */
export function ln_hyp1f1(a: number, b: number, x: number): number[][] {
  return [numeric("ln_hyp1f1", [a, b, x], 2)];
}

/**
 * Computes polylog.
 * @customfunction POLYLOG
 * @param s Finite argument; the core checks the function domain.
 * @param x Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function polylog(s: number, x: number): number {
  return numeric("polylog", [s, x], 1)[0] ?? 0;
}

/**
 * Computes lambert w0.
 * @customfunction LAMBERT_W0
 * @param x Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function lambert_w0(x: number): number {
  return numeric("lambert_w0", [x], 1)[0] ?? 0;
}

/**
 * Computes lambert wm1.
 * @customfunction LAMBERT_WM1
 * @param x Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function lambert_wm1(x: number): number {
  return numeric("lambert_wm1", [x], 1)[0] ?? 0;
}

/**
 * Computes lambert w0 prime.
 * @customfunction LAMBERT_W0_PRIME
 * @param x Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function lambert_w0_prime(x: number): number {
  return numeric("lambert_w0_prime", [x], 1)[0] ?? 0;
}

/**
 * Computes lambert wm1 prime.
 * @customfunction LAMBERT_WM1_PRIME
 * @param x Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function lambert_wm1_prime(x: number): number {
  return numeric("lambert_wm1_prime", [x], 1)[0] ?? 0;
}

/**
 * Computes lambert w0 branch.
 * @customfunction LAMBERT_W0_BRANCH
 * @param p Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function lambert_w0_branch(p: number): number {
  return numeric("lambert_w0_branch", [p], 1)[0] ?? 0;
}

/**
 * Computes lambert wm1 branch.
 * @customfunction LAMBERT_WM1_BRANCH
 * @param p Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function lambert_wm1_branch(p: number): number {
  return numeric("lambert_wm1_branch", [p], 1)[0] ?? 0;
}

/**
 * Computes lambert w0 prime branch.
 * @customfunction LAMBERT_W0_PRIME_BRANCH
 * @param p Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function lambert_w0_prime_branch(p: number): number {
  return numeric("lambert_w0_prime_branch", [p], 1)[0] ?? 0;
}

/**
 * Computes lambert wm1 prime branch.
 * @customfunction LAMBERT_WM1_PRIME_BRANCH
 * @param p Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function lambert_wm1_prime_branch(p: number): number {
  return numeric("lambert_wm1_prime_branch", [p], 1)[0] ?? 0;
}

/**
 * Computes wright omega.
 * @customfunction WRIGHT_OMEGA
 * @param x Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function wright_omega(x: number): number {
  return numeric("wright_omega", [x], 1)[0] ?? 0;
}

/**
 * Computes wright omega prime.
 * @customfunction WRIGHT_OMEGA_PRIME
 * @param x Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function wright_omega_prime(x: number): number {
  return numeric("wright_omega_prime", [x], 1)[0] ?? 0;
}

/**
 * Computes voigt profile.
 * @customfunction VOIGT_PROFILE
 * @param x Finite argument; the core checks the function domain.
 * @param sigma Finite argument; the core checks the function domain.
 * @param gamma Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function voigt_profile(x: number, sigma: number, gamma: number): number {
  return numeric("voigt_profile", [x, sigma, gamma], 1)[0] ?? 0;
}

/**
 * Computes voigt profile dx.
 * @customfunction VOIGT_PROFILE_DX
 * @param x Finite argument; the core checks the function domain.
 * @param sigma Finite argument; the core checks the function domain.
 * @param gamma Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function voigt_profile_dx(x: number, sigma: number, gamma: number): number {
  return numeric("voigt_profile_dx", [x, sigma, gamma], 1)[0] ?? 0;
}

/**
 * Computes voigt profile dsigma.
 * @customfunction VOIGT_PROFILE_DSIGMA
 * @param x Finite argument; the core checks the function domain.
 * @param sigma Finite argument; the core checks the function domain.
 * @param gamma Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function voigt_profile_dsigma(x: number, sigma: number, gamma: number): number {
  return numeric("voigt_profile_dsigma", [x, sigma, gamma], 1)[0] ?? 0;
}

/**
 * Computes voigt profile dgamma.
 * @customfunction VOIGT_PROFILE_DGAMMA
 * @param x Finite argument; the core checks the function domain.
 * @param sigma Finite argument; the core checks the function domain.
 * @param gamma Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function voigt_profile_dgamma(x: number, sigma: number, gamma: number): number {
  return numeric("voigt_profile_dgamma", [x, sigma, gamma], 1)[0] ?? 0;
}

/**
 * Computes riemann siegel theta.
 * @customfunction RIEMANN_SIEGEL_THETA
 * @param t Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function riemann_siegel_theta(t: number): number {
  return numeric("riemann_siegel_theta", [t], 1)[0] ?? 0;
}

/**
 * Computes stieltjes gamma.
 * @customfunction STIELTJES_GAMMA
 * @param k Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function stieltjes_gamma(k: number): number {
  if (!Number.isInteger(k) || k < 0 || k > 4294967295)
    throw errorCell("#NUM!", "k: expected an unsigned 32-bit integer");
  return numeric("stieltjes_gamma", [k], 1)[0] ?? 0;
}

/**
 * Computes zeta zero.
 * @customfunction ZETA_ZERO
 * @param n Finite argument; the core checks the function domain.
 * @returns Real function value.
 */
export function zeta_zero(n: number): number {
  if (!Number.isInteger(n) || n < 0 || n > 4294967295)
    throw errorCell("#NUM!", "n: expected an unsigned 32-bit integer");
  return numeric("zeta_zero", [n], 1)[0] ?? 0;
}

/**
 * Computes zeta complex.
 * @customfunction ZETA_COMPLEX
 * @param re Finite argument; the core checks the function domain.
 * @param im Finite argument; the core checks the function domain.
 * @returns One row: real part, imaginary part.
 */
export function zeta_complex(re: number, im: number): number[][] {
  return [numeric("zeta_complex", [re, im], 2)];
}

/**
 * Computes hyperu with input standard deviations.
 * @customfunction HYPERU_U
 * @param a Input value or its nonnegative standard deviation.
 * @param b Input value or its nonnegative standard deviation.
 * @param x Input value or its nonnegative standard deviation.
 * @param a_sd Input value or its nonnegative standard deviation.
 * @param b_sd Input value or its nonnegative standard deviation.
 * @param x_sd Input value or its nonnegative standard deviation.
 * @returns One row: value, standard deviation, note.
 */
export function hyperu_u(
  a: number,
  b: number,
  x: number,
  a_sd: number,
  b_sd: number,
  x_sd: number,
): Cell[][] {
  return measured("hyperu_u", [a, b, x], [a_sd, b_sd, x_sd]);
}

/**
 * Computes lambert w0 with input standard deviations.
 * @customfunction LAMBERT_W0_U
 * @param x Input value or its nonnegative standard deviation.
 * @param x_sd Input value or its nonnegative standard deviation.
 * @returns One row: value, standard deviation, note.
 */
export function lambert_w0_u(x: number, x_sd: number): Cell[][] {
  return measured("lambert_w0_u", [x], [x_sd]);
}

/**
 * Computes lambert wm1 with input standard deviations.
 * @customfunction LAMBERT_WM1_U
 * @param x Input value or its nonnegative standard deviation.
 * @param x_sd Input value or its nonnegative standard deviation.
 * @returns One row: value, standard deviation, note.
 */
export function lambert_wm1_u(x: number, x_sd: number): Cell[][] {
  return measured("lambert_wm1_u", [x], [x_sd]);
}

/**
 * Computes polylog with input standard deviations.
 * @customfunction POLYLOG_U
 * @param s Input value or its nonnegative standard deviation.
 * @param x Input value or its nonnegative standard deviation.
 * @param s_sd Input value or its nonnegative standard deviation.
 * @param x_sd Input value or its nonnegative standard deviation.
 * @returns One row: value, standard deviation, note.
 */
export function polylog_u(s: number, x: number, s_sd: number, x_sd: number): Cell[][] {
  return measured("polylog_u", [s, x], [s_sd, x_sd]);
}

/**
 * Computes voigt profile with input standard deviations.
 * @customfunction VOIGT_PROFILE_U
 * @param x Input value or its nonnegative standard deviation.
 * @param sigma Input value or its nonnegative standard deviation.
 * @param gamma Input value or its nonnegative standard deviation.
 * @param x_sd Input value or its nonnegative standard deviation.
 * @param sigma_sd Input value or its nonnegative standard deviation.
 * @param gamma_sd Input value or its nonnegative standard deviation.
 * @returns One row: value, standard deviation, note.
 */
export function voigt_profile_u(
  x: number,
  sigma: number,
  gamma: number,
  x_sd: number,
  sigma_sd: number,
  gamma_sd: number,
): Cell[][] {
  return measured("voigt_profile_u", [x, sigma, gamma], [x_sd, sigma_sd, gamma_sd]);
}

/**
 * Computes wright omega with input standard deviations.
 * @customfunction WRIGHT_OMEGA_U
 * @param x Input value or its nonnegative standard deviation.
 * @param x_sd Input value or its nonnegative standard deviation.
 * @returns One row: value, standard deviation, note.
 */
export function wright_omega_u(x: number, x_sd: number): Cell[][] {
  return measured("wright_omega_u", [x], [x_sd]);
}

/**
 * Propagates measured polylogarithm inputs with correlation.
 * @customfunction POLYLOG_PROPAGATE
 * @param s Real order.
 * @param x Real argument.
 * @param s_sd Nonnegative standard deviation of s.
 * @param x_sd Nonnegative standard deviation of x.
 * @param correlation Two by two correlation matrix.
 * @returns One row: value, standard deviation, note, derivative in s, derivative in x.
 */
export function polylog_propagate(
  s: number,
  x: number,
  s_sd: number,
  x_sd: number,
  correlation: number[][],
): Cell[][] {
  return measured("polylog_propagate", [s, x], [s_sd, x_sd], correlation);
}
