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

export interface Functions {
  betaIncC(a: number, b: number, x: number): number;
  studentTCdf(df: number, t: number): number;
  fCdf(d1: number, d2: number, x: number): number;
  fSf(d1: number, d2: number, x: number): number;
  binomialCdf(k: number, n: number, p: number): number;
  expintEn(n: number, x: number): number;
  expintE1(x: number): number;
  polygamma(n: number, x: number): number;
  hurwitzZeta(s: number, q: number): number;
  zeta(s: number): number;
  zetac(s: number): number;
  dilog(x: number): number;
  dirichletEta(s: number): number;
  struveH0(x: number): number;
  struveH1(x: number): number;
  struveL0(x: number): number;
  struveL1(x: number): number;

  erfi(x: number): number;
  lnErfc(x: number): number;
  normalCdf(x: number): number;
  lnNormalCdf(x: number): number;
  normalQuantile(p: number): number;
  normalQuantileUpper(q: number): number;
  lnNormalQuantile(ln_p: number): number;
  binomial(n: number, k: number): number;
  lnBinomial(n: number, k: number): number;
  lnPochhammer(x: number, n: number): number;

  call(name: string, args: number[]): Float64Array;
  beta(a: number, b: number): number;
  betaInc(a: number, b: number, x: number): number;
  betaIncInv(a: number, b: number, p: number): number;
  dawson(x: number): number;
  digamma(x: number): number;
  erf(x: number): number;
  erfInv(p: number): number;
  erfc(x: number): number;
  erfcInv(q: number): number;
  erfcx(x: number): number;
  gamma(x: number): number;
  gammaP(a: number, x: number): number;
  gammaPInv(a: number, p: number): number;
  gammaQ(a: number, x: number): number;
  gammaQInv(a: number, q: number): number;
  gammaRatio(a: number, b: number): number;
  gammaSign(x: number): number;
  lnBeta(a: number, b: number): number;
  lnGamma(x: number): number;
  pochhammer(x: number, n: number): number;
  trigamma(x: number): number;
}

export interface Special {
  version: string;
  exports: WebAssembly.Exports & {
    memory: WebAssembly.Memory;
    rm_special_wasm_args(count: number): number;
    rm_special_wasm_call(id: number): number;
    rm_special_wasm_call_f32(id: number): number;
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
