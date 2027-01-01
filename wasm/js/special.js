import { installNumberForms } from './number-forms.js';

/** Error kinds shared with the module, plus wrapper call errors. */
export const KIND = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NO_CONVERGENCE: 3,
  NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100,
});

/** A module failure, including its argument and explanation. */
export class SpecialError extends Error {
  /** @override */
  name = "SpecialError";

  /**
   * @param {number} code Full ABI status code.
   * @param {string} kindName Text returned by the module.
   * @param {string} [field] Core argument name.
   * @param {string} [reason] Explanation of the failure.
   */
  constructor(code, kindName, field = "", reason = "") {
    const detail = [field, reason].filter(Boolean).join(": ");
    super(`${kindName} (code ${code})${detail ? `: ${detail}` : ""}`);
    this.code = code;
    this.kind = code & 255;
    this.kindName = kindName;
    this.position = (code >> 8) - 1;
    this.field = field;
    this.reason = reason;
  }
}

/**
 * @typedef {WebAssembly.Exports & {
 *   memory: WebAssembly.Memory,
 *   rm_special_wasm_args: (count: number) => number,
 *   rm_special_wasm_call: (id: number) => number,
 *   rm_special_wasm_call_f32: (id: number) => number,
 *   rm_special_wasm_call_u: (id: number) => number,
 *   rm_special_wasm_call_bulk: (id: number, rows: number, lenA: number, lenB: number) => number,
 *   rm_special_wasm_call_bulk_stats: (id: number, rows: number, lenA: number, lenB: number, nLimits: number, nBins: number, nGroups: number, nIds: number, low: number, high: number, firstRow: number) => number,
 *   rm_special_wasm_stats_read: (handle: number) => number,
 *   rm_special_wasm_stats_merge: (a: number, b: number) => number,
 *   rm_special_wasm_stats_free: (handle: number) => number,
 *   rm_special_wasm_call_u_f32: (id: number) => number,
 *   rm_special_wasm_arg_name: (id: number, index: number) => number,
 *   rm_special_wasm_result_ptr: () => number,
 *   rm_special_wasm_result_len: () => number,
 *   rm_special_wasm_detail_ptr: () => number,
 *   rm_special_wasm_function_count: () => number,
 *   rm_special_wasm_function_name: (id: number) => number,
 *   rm_special_wasm_kind_name: (code: number) => number,
 *   rm_special_wasm_version: () => number
 * }} Abi
 * @typedef {'beta'|'betaInc'|'betaIncInv'|'dawson'|'digamma'|'erf'|'erfInv'|
 *   'erfc'|'erfcInv'|'erfcx'|'gamma'|'gammaP'|'gammaPInv'|'gammaQ'|'gammaQInv'|
 *   'erfi'|'lnErfc'|'normalCdf'|'lnNormalCdf'|'normalQuantile'|'normalQuantileUpper'|
 *   'lnNormalQuantile'|'binomial'|'lnBinomial'|'lnPochhammer'|'gammaRatio'|'gammaSign'|
 *   'lnBeta'|'lnGamma'|'pochhammer'|'trigamma'|
 *   'betaIncC'|'studentTCdf'|'fCdf'|'fSf'|'binomialCdf'|'expintEn'|'expintE1'|'polygamma'|'hurwitzZeta'|'zeta'|'zetac'|'dilog'|'dirichletEta'|
 *   'struveH0'|'struveH1'|'struveL0'|'struveL1'|
 *   'airyAi'|
 *   'airyAip'|
 *   'airyBi'|
 *   'airyBip'|
 *   'airyAie'|
 *   'airyAipe'|
 *   'airyBie'|
 *   'airyBipe'|
 *   'besselJ0'|
 *   'besselJ1'|
 *   'besselY0'|
 *   'besselY1'|
 *   'besselI0'|
 *   'besselI1'|
 *   'besselI0e'|
 *   'besselI1e'|
 *   'besselK0'|
 *   'besselK1'|
 *   'besselK0e'|
 *   'besselK1e'|
 *   'sphericalBesselJ'|
 *   'sphericalBesselY'|
 *   'besselJn'|'besselYn'|'besselIn'|'besselIne'|'besselKn'|'besselKne'|
 *   'airy'|
 *   'airyScaled'|
 *   'besselJFill'|
 *   'besselYFill'|
 *   'besselIFill'|
 *   'besselIeFill'|
 *   'besselKFill'|
 *   'besselKeFill'|
 *   'airyAiZeros'|
 *   'airyAipZeros'|
 *   'airyBiZeros'|
 *   'airyBipZeros'|
 *   'fresnelC'|'fresnelS'|'fresnelF'|'fresnelG'|'sinIntegral'|'sinIntegralSi'|'cosIntegral'|'cosIntegralCin'|'sinhIntegral'|'coshIntegral'|'trigIntegralF'|'trigIntegralG'|'expintEin'|'expintEi'|'expintEiScaled'|'logIntegral'|'logIntegralOffset'} Member
 * @typedef {Record<Member, (...args: number[]) => number | Float64Array> & {
 *   call: (name: string, args: number[]) => Float64Array,
 *   callArray: (name: string, ...columns: Array<Float64Array | object>) => any,
 *   mergeStats: (a: object, b: object) => object
 * }} Functions
 */

/** @type {ReadonlyArray<readonly [Member, string, number]>} */
const methods = [
  ["betaIncC", "beta_inc_c", 3],
  ["studentTCdf", "student_t_cdf", 2],
  ["fCdf", "f_cdf", 3],
  ["fSf", "f_sf", 3],
  ["binomialCdf", "binomial_cdf", 3],
  ["expintEn", "expint_en", 2],
  ["expintE1", "expint_e1", 1],
  ["polygamma", "polygamma", 2],
  ["hurwitzZeta", "hurwitz_zeta", 2],
  ["zeta", "zeta", 1],
  ["zetac", "zetac", 1],
  ["dilog", "dilog", 1],
  ["dirichletEta", "dirichlet_eta", 1],
  ["struveH0", "struve_h0", 1],
  ["struveH1", "struve_h1", 1],
  ["struveL0", "struve_l0", 1],
  ["struveL1", "struve_l1", 1],
  ["airyAi", "airy_ai", 1],
  ["airyAip", "airy_aip", 1],
  ["airyBi", "airy_bi", 1],
  ["airyBip", "airy_bip", 1],
  ["airyAie", "airy_aie", 1],
  ["airyAipe", "airy_aipe", 1],
  ["airyBie", "airy_bie", 1],
  ["airyBipe", "airy_bipe", 1],
  ["besselJ0", "bessel_j0", 1],
  ["besselJ1", "bessel_j1", 1],
  ["besselY0", "bessel_y0", 1],
  ["besselY1", "bessel_y1", 1],
  ["besselI0", "bessel_i0", 1],
  ["besselI1", "bessel_i1", 1],
  ["besselI0e", "bessel_i0e", 1],
  ["besselI1e", "bessel_i1e", 1],
  ["besselK0", "bessel_k0", 1],
  ["besselK1", "bessel_k1", 1],
  ["besselK0e", "bessel_k0e", 1],
  ["besselK1e", "bessel_k1e", 1],
  ["sphericalBesselJ", "spherical_bessel_j", 2],
  ["sphericalBesselY", "spherical_bessel_y", 2],
  ["besselJn", "bessel_jn", 2],
  ["besselYn", "bessel_yn", 2],
  ["besselIn", "bessel_in", 2],
  ["besselIne", "bessel_ine", 2],
  ["besselKn", "bessel_kn", 2],
  ["besselKne", "bessel_kne", 2],
  ["airy", "airy", 1],
  ["airyScaled", "airy_scaled", 1],
  ["besselJFill", "bessel_j_fill", 2],
  ["besselYFill", "bessel_y_fill", 2],
  ["besselIFill", "bessel_i_fill", 2],
  ["besselIeFill", "bessel_ie_fill", 2],
  ["besselKFill", "bessel_k_fill", 2],
  ["besselKeFill", "bessel_ke_fill", 2],
  ["airyAiZeros", "airy_ai_zeros", 1],
  ["airyAipZeros", "airy_aip_zeros", 1],
  ["airyBiZeros", "airy_bi_zeros", 1],
  ["airyBipZeros", "airy_bip_zeros", 1],
  ["fresnelC", "fresnel_c", 1],
  ["fresnelS", "fresnel_s", 1],
  ["fresnelF", "fresnel_f", 1],
  ["fresnelG", "fresnel_g", 1],
  ["sinIntegral", "sin_integral", 1],
  ["sinIntegralSi", "sin_integral_si", 1],
  ["cosIntegral", "cos_integral", 1],
  ["cosIntegralCin", "cos_integral_cin", 1],
  ["sinhIntegral", "sinh_integral", 1],
  ["coshIntegral", "cosh_integral", 1],
  ["trigIntegralF", "trig_integral_f", 1],
  ["trigIntegralG", "trig_integral_g", 1],
  ["expintEin", "expint_ein", 1],
  ["expintEi", "expint_ei", 1],
  ["expintEiScaled", "expint_ei_scaled", 1],
  ["logIntegral", "log_integral", 1],
  ["logIntegralOffset", "log_integral_offset", 1],

  ["erfi", "erfi", 1],
  ["lnErfc", "ln_erfc", 1],
  ["normalCdf", "normal_cdf", 1],
  ["lnNormalCdf", "ln_normal_cdf", 1],
  ["normalQuantile", "normal_quantile", 1],
  ["normalQuantileUpper", "normal_quantile_upper", 1],
  ["lnNormalQuantile", "ln_normal_quantile", 1],
  ["binomial", "binomial", 2],
  ["lnBinomial", "ln_binomial", 2],
  ["lnPochhammer", "ln_pochhammer", 2],
  ["beta", "beta", 2],
  ["betaInc", "beta_inc", 3],
  ["betaIncInv", "beta_inc_inv", 3],
  ["dawson", "dawson", 1],
  ["digamma", "digamma", 1],
  ["erf", "erf", 1],
  ["erfInv", "erf_inv", 1],
  ["erfc", "erfc", 1],
  ["erfcInv", "erfc_inv", 1],
  ["erfcx", "erfcx", 1],
  ["gamma", "gamma", 1],
  ["gammaP", "gamma_p", 2],
  ["gammaPInv", "gamma_p_inv", 2],
  ["gammaQ", "gamma_q", 2],
  ["gammaQInv", "gamma_q_inv", 2],
  ["gammaRatio", "gamma_ratio", 2],
  ["gammaSign", "gamma_sign", 1],
  ["lnBeta", "ln_beta", 2],
  ["lnGamma", "ln_gamma", 1],
  ["pochhammer", "pochhammer", 2],
  ["trigamma", "trigamma", 1],
];

/** Members that return the whole result list: four values, a filled list or a list of zeros. */
const listMembers = new Set([
  "airy",
  "airyScaled",
  "besselJFill",
  "besselYFill",
  "besselIFill",
  "besselIeFill",
  "besselKFill",
  "besselKeFill",
  "airyAiZeros",
  "airyAipZeros",
  "airyBiZeros",
  "airyBipZeros",
]);

/**
 * The stable helper functions: member, name, argument count (-1: the values of one array) and number.
 * Their numbers start at 200, after the numbers of the fixture plan.
 * @type {ReadonlyArray<readonly [string, string, number]>}
 */
const stable = [
  ["log1pexp", "log1pexp", 1], ["log1mexp", "log1mexp", 1], ["logaddexp", "logaddexp", 2],
  ["logsubexp", "logsubexp", 2], ["logsumexp", "logsumexp", -1],
  ["logsumexpWeighted", "logsumexp_weighted", -2], ["logit", "logit", 1], ["expit", "expit", 1],
  ["logExpit", "log_expit", 1], ["xlogy", "xlogy", 2], ["xlog1py", "xlog1py", 2],
  ["entr", "entr", 1], ["relEntr", "rel_entr", 2], ["sinc", "sinc", 1], ["sincPi", "sinc_pi", 1],
  ["cosm1", "cosm1", 1], ["exprel", "exprel", 1], ["powm1", "powm1", 2],
  ["sqrt1pm1", "sqrt1pm1", 1], ["log1pmx", "log1pmx", 1], ["hypot3", "hypot3", 3],
];

/**
 * The Bessel functions of real order and the Bessel zero functions: member, name, argument count and
 * result shape (number, pair [a, b] or list). Their numbers start at 500, in the order of src/real_order.rs.
 * @type {ReadonlyArray<readonly [string, string, number, "number" | "pair" | "list"]>}
 */
const real = [
  ["besselJNu", "bessel_j_nu", 2, "number"], ["besselYNu", "bessel_y_nu", 2, "number"],
  ["besselINu", "bessel_i_nu", 2, "number"], ["besselKNu", "bessel_k_nu", 2, "number"],
  ["besselINuScaled", "bessel_i_nu_scaled", 2, "number"], ["besselKNuScaled", "bessel_k_nu_scaled", 2, "number"],
  ["besselJyNu", "bessel_jy_nu", 2, "pair"], ["besselIkNu", "bessel_ik_nu", 2, "pair"],
  ["besselJZero", "bessel_j_zero", 2, "number"], ["besselYZero", "bessel_y_zero", 2, "number"],
  ["besselJPrimeZero", "bessel_j_prime_zero", 2, "number"], ["besselJZeros", "bessel_j_zeros", 2, "list"],
];

/**
 * The distribution functions: member, name and argument count, in the order of src/distributions.rs of the module.
 * Their numbers start at 400.
 * @type {ReadonlyArray<readonly [string, string, number]>}
 */
const dist = [
  ["chi2Cdf", "chi2_cdf", 2], ["chi2Sf", "chi2_sf", 2],
  ["chiSquareQuantile", "chi_square_quantile", 2], ["chiSquareQuantileUpper", "chi_square_quantile_upper", 2],
  ["gammaDistCdf", "gamma_dist_cdf", 3], ["gammaDistSf", "gamma_dist_sf", 3],
  ["gammaDistQuantile", "gamma_dist_quantile", 3], ["poissonCdf", "poisson_cdf", 2],
  ["poissonSf", "poisson_sf", 2], ["studentTSf", "student_t_sf", 2], ["studentTPpf", "student_t_ppf", 2],
  ["studentTTwoSidedQuantile", "student_t_two_sided_quantile", 2], ["fQuantile", "f_quantile", 3],
  ["fQuantileUpper", "f_quantile_upper", 3], ["binomialSf", "binomial_sf", 3],
  ["negBinomialCdf", "neg_binomial_cdf", 3],
];

/**
 * The complex zeta, Hardy Z, zero and Dirichlet functions: member, name, argument count and result shape
 * (number, pair [re, im] or the properties of a character). Their numbers start at 300.
 * @type {ReadonlyArray<readonly [string, string, number, "number" | "pair" | "properties"]>}
 */
const zeta = [
  ["zetaComplex", "zeta_complex", 2, "pair"], ["hurwitzZetaComplex", "hurwitz_zeta_complex", 3, "pair"],
  ["riemannSiegelTheta", "riemann_siegel_theta", 1, "number"], ["hardyZ", "hardy_z", 1, "number"],
  ["gramPoint", "gram_point", 1, "number"], ["zetaZero", "zeta_zero", 1, "number"],
  ["stieltjesGamma", "stieltjes_gamma", 1, "number"], ["dirichletValue", "dirichlet_value", 3, "pair"],
  ["dirichletL", "dirichlet_l", 4, "pair"], ["dirichletCharacter", "dirichlet_character", 2, "properties"],
];

/** File name of the module that the npm package holds next to this file. */
export const WASM_FILE = "ricemath_special_wasm.wasm";

/**
 * Read the packaged module: node:fs in Node, fetch in a browser.
 * @returns {Promise<BufferSource>} The module bytes.
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  const runtime = /** @type {{process?: {versions?: {node?: string}}}} */ (
    /** @type {unknown} */ (globalThis));
  if (url.protocol === "file:" && runtime.process?.versions?.node !== undefined) {
    // Specifiers in variables: the browser build and the type check do not resolve node: modules.
    const fsModule = "node:fs/promises";
    const urlModule = "node:url";
    const [{ readFile }, { fileURLToPath }] = await Promise.all([import(fsModule), import(urlModule)]);
    return /** @type {BufferSource} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate the packaged module, caller-supplied bytes or a compiled module without imports.
 * @param {BufferSource | WebAssembly.Module} [source] Module bytes or compiled module; when
 *   absent, the .wasm file next to this file is loaded.
 * @returns {Promise<{version: string, exports: Abi, functionNames: readonly string[],
 *   f64: Functions, f32: Functions}>} A separate module instance and its functions.
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const instance = source instanceof WebAssembly.Module
    ? await WebAssembly.instantiate(source, {})
    : (await WebAssembly.instantiate(source, {})).instance;
  const exports = /** @type {Abi} */ (instance.exports);
  const decoder = new TextDecoder();

  /** @param {number} address @param {number} [length] @returns {string} */
  function text(address, length) {
    const bytes = length === undefined
      ? new Uint8Array(exports.memory.buffer, address >>> 0)
      : new Uint8Array(exports.memory.buffer, address >>> 0, length);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  }

  const count = exports.rm_special_wasm_function_count();
  const functionNames = Object.freeze(Array.from({ length: count },
    (_, id) => text(exports.rm_special_wasm_function_name(id))));

  /** @param {number} code @param {string} field @param {string} reason */
  function failure(code, field, reason) {
    return new SpecialError(code, text(exports.rm_special_wasm_kind_name(code)), field, reason);
  }

  /** @param {number} id @param {number} index @returns {string} */
  function argName(id, index) {
    return text(exports.rm_special_wasm_arg_name(id, index));
  }

  /**
   * A record is an object with a numeric `value` and `stdDev`. An object that carries a gradient or
   * is named Uncertain is a RiceMath result: its correlations would be lost, so it is rejected.
   * @param {unknown} a @returns {{value: number, stdDev: number}}
   */
  function asRecord(a) {
    if (typeof a === "object" && a !== null) {
      const o = /** @type {Record<string, unknown>} */ (a);
      if ("gradient" in o || "correlation" in o || a.constructor?.name === "Uncertain") {
        throw failure(KIND.INVALID_INPUT, "value",
          "a RiceMath Uncertain object would lose its correlations; pass { value, stdDev }");
      }
      if (typeof o.value === "number" && typeof o.stdDev === "number") {
        return { value: o.value, stdDev: o.stdDev };
      }
    }
    throw failure(KIND.INVALID_INPUT, "value", "expected a number or a { value, stdDev } record");
  }

  /**
   * Measured call, reached only after the plain path found a nonnumeric argument.
   * @param {(id: number) => number} runU @param {string} member @param {string} name
   * @param {unknown[]} args @param {number} arity
   */
  function measured(runU, member, name, arity, args) {
    if (args.length !== arity) throw failure(KIND.BAD_CALL, "", "wrong argument count");
    const id = functionNames.indexOf(name);
    const records = args.map((a) => (typeof a === "number" ? { value: a, stdDev: 0 } : asRecord(a)));
    const address = exports.rm_special_wasm_args(2 * arity);
    new Float64Array(exports.memory.buffer, address >>> 0, 2 * arity)
      .set([...records.map((r) => r.value), ...records.map((r) => r.stdDev)]);
    const code = runU(id);
    if (code !== KIND.OK) {
      const detail = exports.rm_special_wasm_detail_ptr() >>> 0;
      throw failure(code, text(detail + 48, 32), text(detail + 80, 128));
    }
    const length = exports.rm_special_wasm_result_len();
    const r = new Float64Array(new Float64Array(exports.memory.buffer,
      exports.rm_special_wasm_result_ptr() >>> 0, length));
    const note = r[length - 1];
    /** @type {{kind: string, input: string}[]} */
    const warnings = [];
    if ((note & 255) === 1) {
      const input = argName(id, (note >> 8) - 1);
      warnings.push({ kind: "near_limit", input });
      console.warn(`near_limit: ${input} (${member})`);
    }
    return {
      value: r[0], stdDev: r[1], gradient: Array.from(r.subarray(2, length - 1)),
      warnings, unavailable: [],
    };
  }

  /** @param {(id: number) => number} run @param {(id: number) => number} runU @returns {Functions} */
  function functions(run, runU) {
    /** @param {string} name @param {number[]} args @returns {Float64Array} */
    function call(name, args) {
      const stableAt = stable.findIndex((entry) => entry[1] === name);
      const zetaAt = zeta.findIndex((entry) => entry[1] === name);
      const distAt = dist.findIndex((entry) => entry[1] === name);
      const realAt = real.findIndex((entry) => entry[1] === name);
      const id = realAt >= 0 ? 500 + realAt : distAt >= 0 ? 400 + distAt : zetaAt >= 0 ? 300 + zetaAt
        : stableAt >= 0 ? 200 + stableAt : functionNames.indexOf(name);
      if (id < 0) throw failure(KIND.BAD_CALL, "", "unknown function name");
      const address = exports.rm_special_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address >>> 0, args.length).set(args);
      const code = run(id);
      if (code !== KIND.OK) {
        const detail = exports.rm_special_wasm_detail_ptr() >>> 0;
        const field = text(detail + 48, 32);
        const reason = text(detail + 80, 128);
        throw failure(code, field, reason);
      }
      const length = exports.rm_special_wasm_result_len();
      const result = exports.rm_special_wasm_result_ptr();
      return new Float64Array(new Float64Array(exports.memory.buffer, result >>> 0, length));
    }
    /**
     * One bulk call for a whole column: one call across the module boundary, the loop is inside the module.
     * A column of length 1 is used for every row. A bad row has NaN and a status that is not 0.
     * @param {string} name @param {...Float64Array} columns @returns {{value: Float64Array, status: Int32Array}}
     */
    function callArray(name, ...columns) {
      const last = columns[columns.length - 1];
      // An options object as last argument asks for statistics; a call without it is the plain call.
      if (last !== undefined && !(last instanceof Float64Array)) return callArrayStats(name, columns.slice(0, -1), last);
      const id = functionNames.indexOf(name);
      if (id < 0) throw failure(KIND.BAD_CALL, "", "unknown function name");
      if (columns.length < 1 || columns.length > 2) throw failure(KIND.BAD_CALL, "", "wrong argument count");
      const rows = Math.max(...columns.map((c) => c.length));
      const total = columns.reduce((sum, c) => sum + c.length, 0);
      const address = exports.rm_special_wasm_args(total);
      const view = new Float64Array(exports.memory.buffer, address >>> 0, total);
      view.set(columns[0], 0);
      if (columns.length > 1) view.set(columns[1], columns[0].length);
      const code = exports.rm_special_wasm_call_bulk(id, rows, columns[0].length, columns.length > 1 ? columns[1].length : 0);
      if (code !== KIND.OK) {
        const detail = exports.rm_special_wasm_detail_ptr() >>> 0;
        throw failure(code, text(detail + 48, 32), text(detail + 80, 128));
      }
      const all = new Float64Array(exports.memory.buffer, exports.rm_special_wasm_result_ptr() >>> 0, 2 * rows);
      return {
        value: new Float64Array(all.subarray(0, rows)),
        status: Int32Array.from(all.subarray(rows)),
      };
    }
    // Statistics of a bulk call. The numbers are made in the Rust core; the module keeps the state of
    // each result, JavaScript holds a handle (freed when the result object is collected).
    const statsState = new WeakMap();
    const statsRelease = new FinalizationRegistry((handle) => exports.rm_special_wasm_stats_free(handle));
    /** @param {Float64Array} r @param {number} at */
    function summaryFields(r, at) {
      return {
        count: r[at], failed: r[at + 1], mean: r[at + 2], stdDev: r[at + 3],
        minRow: r[at + 4], min: r[at + 5], maxRow: r[at + 6], max: r[at + 7],
      };
    }
    /** @param {number} handle @param {{limits: number[], bins: number, low: number, high: number, groups: number}} shape */
    function wrapStats(handle, shape) {
      const code = exports.rm_special_wasm_stats_read(handle);
      if (code !== KIND.OK) {
        const detail = exports.rm_special_wasm_detail_ptr() >>> 0;
        throw failure(code, text(detail + 48, 32), text(detail + 80, 128));
      }
      const r = new Float64Array(new Float64Array(exports.memory.buffer, exports.rm_special_wasm_result_ptr() >>> 0, exports.rm_special_wasm_result_len()));
      let at = 8;
      /** @type {any} */
      const stats = { summary: summaryFields(r, 0) };
      stats.limits = shape.limits.map((/** @type {number} */ limit, /** @type {number} */ i) => ({ limit, below: r[at + 2 * i], atOrAbove: r[at + 2 * i + 1] }));
      at += 2 * shape.limits.length;
      if (shape.bins > 0) {
        stats.histogram = {
          low: shape.low, high: shape.high, below: r[at], above: r[at + 1],
          counts: Array.from(r.subarray(at + 2, at + 2 + shape.bins)),
        };
      }
      at += 2 + shape.bins;
      stats.groups = Array.from({ length: shape.groups }, (_, g) => summaryFields(r, at + 8 * g));
      statsState.set(stats, { handle, shape });
      statsRelease.register(stats, handle);
      return stats;
    }
    /**
     * Bulk call with statistics: the options object is the last argument.
     * @param {string} name @param {Float64Array[]} columns
     * @param {{limits?: number[], histogram?: {low: number, high: number, bins: number}, groups?: {ids: ArrayLike<number>, count: number}, firstRow?: number}} options
     */
    function callArrayStats(name, columns, options) {
      const id = functionNames.indexOf(name);
      if (id < 0) throw failure(KIND.BAD_CALL, "", "unknown function name");
      if (columns.length < 1 || columns.length > 2) throw failure(KIND.BAD_CALL, "", "wrong argument count");
      const limits = options.limits ?? [];
      const hist = options.histogram ?? { low: 0, high: 1, bins: 0 };
      const ids = options.groups?.ids ?? [];
      const groups = options.groups?.count ?? 0;
      const rows = Math.max(...columns.map((c) => c.length));
      const lenA = columns[0].length;
      const lenB = columns.length > 1 ? columns[1].length : 0;
      const total = lenA + lenB + limits.length + ids.length;
      const address = exports.rm_special_wasm_args(total) >>> 0;
      const view = new Float64Array(exports.memory.buffer, address, total);
      view.set(columns[0], 0);
      if (columns.length > 1) view.set(columns[1], lenA);
      view.set(limits, lenA + lenB);
      // A group number is written as a u32 into the low half of its slot.
      const idView = new Uint32Array(exports.memory.buffer, address + 8 * (lenA + lenB + limits.length), 2 * ids.length);
      idView.set(Array.from(ids).flatMap((g) => [g, 0]));
      const code = exports.rm_special_wasm_call_bulk_stats(id, rows, lenA, lenB, limits.length, hist.bins, groups, ids.length, hist.low, hist.high, options.firstRow ?? 0);
      if (code !== KIND.OK) {
        const detail = exports.rm_special_wasm_detail_ptr() >>> 0;
        throw failure(code, text(detail + 48, 32), text(detail + 80, 128));
      }
      const all = new Float64Array(exports.memory.buffer, exports.rm_special_wasm_result_ptr() >>> 0, 2 * rows + 1);
      const handle = all[2 * rows];
      return {
        value: new Float64Array(all.subarray(0, rows)),
        status: Int32Array.from(all.subarray(rows, 2 * rows)),
        stats: wrapStats(handle, { limits: Array.from(limits), bins: hist.bins, low: hist.low, high: hist.high, groups }),
      };
    }
    /**
     * Joins two statistics results (made with the same options) into one; the library does the merge.
     * @param {object} a @param {object} b
     */
    function mergeStats(a, b) {
      const x = statsState.get(a);
      const y = statsState.get(b);
      if (!x || !y) throw failure(KIND.BAD_CALL, "", "not a statistics result");
      const code = exports.rm_special_wasm_stats_merge(x.handle, y.handle);
      if (code !== KIND.OK) {
        const detail = exports.rm_special_wasm_detail_ptr() >>> 0;
        throw failure(code, text(detail + 48, 32), text(detail + 80, 128));
      }
      const joined = new Float64Array(exports.memory.buffer, exports.rm_special_wasm_result_ptr() >>> 0, 1)[0];
      return wrapStats(joined, x.shape);
    }
    const result = /** @type {Functions} */ ({ call, callArray, mergeStats });
    for (const [member, name, arity] of methods) {
      /** @type {any} */ (result)[member] = (/** @type {any[]} */ ...args) => {
        if (args.length !== arity) throw failure(KIND.BAD_CALL, "", "wrong argument count");
        // Plain path first: a record is looked for only after a nonnumeric argument.
        for (let i = 0; i < args.length; i++) {
          if (typeof args[i] !== "number") {
            if (typeof args[i] === "object" && args[i] !== null) {
              return measured(runU, member, name, arity, args);
            }
            break;
          }
        }
        if (member === "expintEn" || member === "polygamma") {
          const n = args[0];
          const limit = member === "expintEn" ? 1000 : 64;
          if (!Number.isInteger(n) || n < 0 || n > limit) {
            throw failure(257, "n", "must be a whole order in range");
          }
        }
        const values = call(name, args);
        return listMembers.has(member) ? values : values[0];
      };
    }
    // The two pairs are two plain calls: Fresnel gives [S, C], sinCosIntegral gives [Si, Ci].
    /** @type {any} */ (result).fresnel = (/** @type {number} */ x) => [result.fresnelS(x), result.fresnelC(x)];
    /** @type {any} */ (result).sinCosIntegral = (/** @type {number} */ x) => [result.sinIntegral(x), result.cosIntegral(x)];
    const table = /** @type {Record<string, unknown>} */ (/** @type {unknown} */ (result));
    for (const [member, name, arity] of stable) {
      table[member] = (/** @type {unknown[]} */ ...args) => {
        if (arity < 0) {
          // One array of values; the weighted form takes the values and the weights.
          const lists = /** @type {ArrayLike<number>[]} */ (args);
          if (args.length !== -arity) throw failure(KIND.BAD_CALL, "", "wrong argument count");
          if (arity === -2 && lists[0].length !== lists[1].length) {
            throw failure(KIND.INVALID_INPUT, "weights", "must have the length of xs");
          }
          const r = call(name, lists.flatMap((list) => Array.from(list)));
          return arity === -1 ? r[0] : { log: r[0], sign: r[1] };
        }
        if (args.length !== arity) throw failure(KIND.BAD_CALL, "", "wrong argument count");
        return call(name, /** @type {number[]} */ (args))[0];
      };
    }
    for (const [member, name, arity] of dist) {
      table[member] = (/** @type {number[]} */ ...args) => {
        if (args.length !== arity) throw failure(KIND.BAD_CALL, "", "wrong argument count");
        return call(name, args)[0];
      };
    }
    for (const [member, name, arity, shape] of real) {
      table[member] = (/** @type {number[]} */ ...args) => {
        if (args.length !== arity) throw failure(KIND.BAD_CALL, "", "wrong argument count");
        const r = call(name, args);
        return shape === "number" ? r[0] : shape === "pair" ? [r[0], r[1]] : r;
      };
    }
    for (const [member, name, arity, shape] of zeta) {
      table[member] = (/** @type {number[]} */ ...args) => {
        if (args.length !== arity) throw failure(KIND.BAD_CALL, "", "wrong argument count");
        const r = call(name, args);
        if (shape === "number") return r[0];
        if (shape === "pair") return [r[0], r[1]];
        return { order: r[0], conductor: r[1], isEven: r[2] === 1, isPrincipal: r[3] === 1 };
      };
    }
    return result;
  }

  const f64 = functions(exports.rm_special_wasm_call, exports.rm_special_wasm_call_u);
  const f32 = functions(exports.rm_special_wasm_call_f32, exports.rm_special_wasm_call_u_f32);
  installNumberForms(f64, f32, exports, failure);
  installNumberForms(f32, f32, exports, failure);
  return {
    version: text(exports.rm_special_wasm_version()),
    exports,
    functionNames,
    f64,
    f32,
  };
}
