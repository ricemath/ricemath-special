# WebAssembly module and JavaScript wrapper

The `wasm/` crate exposes all 21 core functions through a numbered C ABI in f64 and f32, without imports or host callbacks.
Each module instance serves one thread, allocates its argument and result lists, and traps on a Rust panic.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for all 21 functions | done |
| 2 | JavaScript wrapper wasm/js/ with types | done |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 4 | Document, Node example, README | done |

## Install from npm

```sh
npm install @ricemath/special
```

If the registry does not have this version, build it from the source:

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/special.
The source repository is https://github.com/ricemath/ricemath-special.

## Build

The owner installs the target once; the gate does not install it:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p ricemath-special-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_special_wasm.wasm`.
The build uses no wasm-bindgen, wasm-pack or npm.

## Module ABI

| Export | Arguments | Return |
|---|---|---|
| `rm_special_wasm_args` | count: u32 | Address of count zeroed f64 arguments |
| `rm_special_wasm_call` | function: u32 | i32 status; f64 calculation |
| `rm_special_wasm_call_f32` | function: u32 | i32 status; arguments rounded to f32, result widened to f64 |
| `rm_special_wasm_result_ptr` | none | Address of f64 results |
| `rm_special_wasm_result_len` | none | u32 count: one on success, zero on error |
| `rm_special_wasm_detail_ptr` | none | Address of the last call's error detail |
| `rm_special_wasm_function_count` | none | 105 |
| `rm_special_wasm_function_name` | function: u32 | Address of name; zero for an unknown number |
| `rm_special_wasm_kind_name` | code: i32 | Address of error kind name |
| `rm_special_wasm_version` | none | Address of core version string |

Addresses are u32 byte offsets in exported linear memory; strings are zero-terminated UTF-8.
Call `args(count)`, write the arguments as f64 at its address, then call `call(function)` or `call_f32(function)`.
On status zero, read `result_len()` f64 values at `result_ptr()`; otherwise read `detail_ptr()`.
Argument storage lasts until the next `args`; refresh host memory views after allocating or calling.

Status is zero on success; core failures use `kind + 256 * (position + 1)`, with zero-based argument positions.
Without a named argument the status is just the kind; other kinds match the [C ABI](c-api.md#codes).
Code 100 (`bad_call`) means an unknown function number or wrong argument count.

The detail is 208 bytes: `code` (i32) at 0, `set` (u32) at 4, `expected`, `found`, `index` (u64) at 8, 16, 24,
`expected_value`, `found_value` (f64) at 32, 40, `field` at 48 (32 bytes), and `reason` at 80 (128 bytes).
Both text fields are zero-terminated; `set` and all numeric fields except `code` are zero. Success zeros the entire detail.
A bad call has an empty field and its explanation in reason; core errors preserve the core field and reason.

| Number | Function | Arguments |
|---|---|---|
| 0 | beta | a, b |
| 1 | beta_inc | a, b, x |
| 2 | beta_inc_inv | a, b, p |
| 3 | dawson | x |
| 4 | digamma | x |
| 5 | erf | x |
| 6 | erf_inv | p |
| 7 | erfc | x |
| 8 | erfc_inv | q |
| 9 | erfcx | x |
| 10 | gamma | x |
| 11 | gamma_p | a, x |
| 12 | gamma_p_inv | a, p |
| 13 | gamma_q | a, x |
| 14 | gamma_q_inv | a, q |
| 15 | gamma_ratio | a, b |
| 16 | gamma_sign | x |
| 17 | ln_beta | a, b |
| 18 | ln_gamma | x |
| 19 | pochhammer | x, n |
| 20 | trigamma | x |


## JavaScript wrapper

`wasm/js/special.js` is an ES module for Node 22 and browsers, with declarations in `special.d.ts`.
Its exports are `KIND` (the frozen error kind constants), `SpecialError`, and `load`.
The package has no dependencies and holds the `.wasm` file next to `special.js`.

`await load(source)` accepts an `ArrayBuffer`, a typed array, or a compiled `WebAssembly.Module`.
It instantiates with no imports and returns exactly `version`, `exports` (the raw module exports),
`functionNames` (the frozen list read from the module), `f64`, and `f32`.
Each instance serves one thread. The wrapper finds function numbers from the module's names.

Both `f64` and `f32` have the following 22 members. Arguments follow the Rust signatures.
Named methods return a JavaScript number; `call` accepts the module's snake_case function name
and an array of numbers, returning a new `Float64Array` copy that survives subsequent calls and memory growth.

| Member | Arguments | Result |
|---|---|---|
| `call` | name, args | Float64Array of results |
| `beta` | a, b | Beta(a, b) |
| `betaInc` | a, b, x | Regularized I_x(a, b) |
| `betaIncInv` | a, b, p | x with I_x(a, b) = p |
| `dawson` | x | Dawson integral |
| `digamma` | x | Digamma(x) |
| `erf` | x | erf(x) |
| `erfInv` | p | x with erf(x) = p |
| `erfc` | x | erfc(x) |
| `erfcInv` | q | x with erfc(x) = q |
| `erfcx` | x | exp(x²) erfc(x) |
| `gamma` | x | Gamma(x) |
| `gammaP` | a, x | Regularized P(a, x) |
| `gammaPInv` | a, p | x with P(a, x) = p |
| `gammaQ` | a, x | Regularized Q(a, x) |
| `gammaQInv` | a, q | x with Q(a, x) = q |
| `gammaRatio` | a, b | Gamma(a) / Gamma(b) |
| `gammaSign` | x | Sign of Gamma(x) |
| `lnBeta` | a, b | ln Beta(a, b) |
| `lnGamma` | x | ln absolute Gamma(x) |
| `pochhammer` | x, n | Rising factorial (x)_n |
| `trigamma` | x | Trigamma(x) |

For `f32`, the module rounds each input to f32 and each result is an f32 value widened to a
JavaScript number. Both interfaces store arguments and copy results through f64 memory views.
The wrapper performs no special-function calculation.

A module error throws `SpecialError`. Its fields are `name` (`"SpecialError"`), `code` (the full status),
`kind` (`code & 255`), `kindName` (the module's kind text), `position` (`(code >> 8) - 1`, zero-based,
or -1 without a named argument), `field` (the core argument name or an empty string), and `reason`
(the explanation). Its message is `kindName (code code)`, followed by `: field: reason` when both texts
exist, or `: ` and the sole text when only one exists. An unknown `call` name or a wrong named-method
argument count throws code `KIND.BAD_CALL` (100) before dispatch. Other codes follow the [C ABI](c-api.md#codes).

## Use from Node

Run from the repository root after building the module:

```js
import { load } from './wasm/js/special.js';
import { readFileSync } from 'node:fs';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_special_wasm.wasm'));
console.log(m.f64.gamma(4.5));
console.log(m.f32.gammaP(2.5, 1.5));
```

## Airy and Bessel functions

The wrapper has 40 members for the Airy and Bessel functions of the C library. Each has an `f64` and an `f32` form.
The module numbers 48 to 87 serve them. The names are the C names without `rm_special_`, in camel case.

| Members | Arguments | Result |
|---|---|---|
| `airyAi`, `airyAip`, `airyBi`, `airyBip` | x | Ai, Ai', Bi or Bi' |
| `airyAie`, `airyAipe`, `airyBie`, `airyBipe` | x | The scaled forms of these four |
| `airy`, `airyScaled` | x | `Float64Array` of four values: Ai, Ai', Bi, Bi' (scaled for `airyScaled`) |
| `airyAiZeros`, `airyAipZeros`, `airyBiZeros`, `airyBipZeros` | len | `Float64Array` of the first `len` zeros |
| `besselJ0`, `besselJ1`, `besselY0`, `besselY1` | x | J or Y of order 0 or 1 |
| `besselI0`, `besselI1`, `besselI0e`, `besselI1e` | x | I of order 0 or 1, and the scaled forms |
| `besselK0`, `besselK1`, `besselK0e`, `besselK1e` | x | K of order 0 or 1, and the scaled forms |
| `besselJn`, `besselYn`, `besselIn`, `besselIne`, `besselKn`, `besselKne` | n, x | The functions of whole order `n` |
| `sphericalBesselJ`, `sphericalBesselY` | n, x | The spherical functions of order `n` |
| `besselJFill`, `besselYFill`, `besselIFill`, `besselIeFill`, `besselKFill`, `besselKeFill` | x, len | `Float64Array` of the orders 0 to `len - 1` |

An invalid input throws `SpecialError` with kind `INVALID_INPUT`: `x` not finite, `n` or `len` not a whole number in range.
A result that does not exist throws kind `NO_VALUE`. These functions have no uncertain form in the C library, so an object argument throws `BAD_CALL`. `wasm/tests/airy-bessel.mjs` replays the files `tests/data/airy/*.tsv` and
`tests/data/bessel/*.tsv` at the tolerance of the Rust tests, checks one invalid input for each kind, and reads the C header:
it fails and names each Airy or Bessel function that the wrapper does not have. The list of exceptions is empty.

## Fresnel, sine, cosine and exponential integrals

The module has 17 functions of the Rust modules `fresnel`, `trig_integrals` and `expint_ei`, with numbers 88 to 104:
`fresnelC`, `fresnelS`, `fresnelF`, `fresnelG`, `sinIntegral`, `sinIntegralSi`, `cosIntegral`, `cosIntegralCin`,
`sinhIntegral`, `coshIntegral`, `trigIntegralF`, `trigIntegralG`, `expintEin`, `expintEi`, `expintEiScaled`,
`logIntegral` and `logIntegralOffset`. The plain call comes first: `m.f64.fresnelC(1)` gives 0.7798934003768228.
The inputs are plain real numbers with no unit; the domains are those of the Rust functions
(see [functions](pages/functions.md)). A bad input throws a `SpecialError` with the field `x`.
The two pairs are two plain calls in the wrapper: `m.f64.fresnel(x)` gives `[S, C]` and `m.f64.sinCosIntegral(x)` gives `[Si, Ci]`.
Measured arguments work for `fresnelC`, `fresnelS`, `sinIntegral`, `cosIntegral`, `sinhIntegral`, `coshIntegral`,
`expintEin`, `expintEi`, `expintEiScaled`, `logIntegral` and `logIntegralOffset`;
the other functions have no measured form (see the Rust page for the reason).
`wasm/tests/fresnel_trig.mjs` replays the common reference files in place and checks the first value above.

## Measured inputs

Every function above also accepts a measured input. A measured input is a record `{ value, stdDev }`, with
`stdDev` in the units of the input. Pass records in the same positions as plain numbers. A call with plain
numbers does not change: it has the same signature, errors, return type and result bits as before.

| Plain call | Measured call |
|---|---|
| `special.f64.erf(0.5)` | `special.f64.erf({ value: 0.5, stdDev: 0.01 })` |
| `special.f64.beta(2, 3)` | `special.f64.beta({ value: 2, stdDev: 0.1 }, 3)` |

A measured call returns `{ value, stdDev, gradient, warnings, unavailable }`. `value` has the bits of the plain
result. `gradient` holds the partial derivative for each argument, in argument order.

```js
const r = special.f64.erf({ value: 0.5, stdDev: 0.01 });
console.log(r.value, r.stdDev); // 0.5204998778130465 0.008787825789354447
```

Notice: the library treats each measured input as independent of the others. A plain input is exact.
For correlated inputs, use the gradient and combine it with your own covariance matrix: the standard
deviation is the square root of `g' C g`, where `g` is `gradient` and `C` is the covariance of the inputs.

```js
const { gradient } = special.f64.beta({ value: 2, stdDev: 1 }, { value: 3, stdDev: 1 });
const c = [[0.01, 0.005], [0.005, 0.04]]; // your covariance matrix
const variance = gradient.reduce((s, gi, i) => s + gi * gradient.reduce((t, gj, j) => t + c[i][j] * gj, 0), 0);
console.log(Math.sqrt(variance));
```

A record with a negative, infinite or NaN `stdDev` throws a `SpecialError` with `field` `std_dev`. An object that
a RiceMath Uncertain value made is rejected, because its correlations would be lost. When the nominal value plus
or minus two standard deviations leaves the range of an input, the result is complete and `warnings` holds
`{ kind: "near_limit", input }`; the wrapper also calls `console.warn`.

## Rules

- Use one module instance per thread. Its argument, result and error detail storage is local to that instance.
- The module has no imports or host callbacks.
- The `f32` object rounds each input to f32 and returns f32 values widened to JavaScript numbers.
- Code zero means success; otherwise the code is `kind + 256 * (position + 1)` for a named argument,
  with zero-based position, or just the kind without a named argument. The wrapper throws `SpecialError`.
- Raw error detail describes the last module call and is cleared on success. Copy it before the next call;
  the wrapper copies the detail into the thrown error.
- All input and output values are dimensionless. Every numeric argument must be finite. The exception is `ln_erfc(+infinity)`: it reports `NoValue` (an infinite logarithmic limit), as specified in `spec/erfi_normal.yaml`.
- A Rust panic traps as a `WebAssembly.RuntimeError`.
- `@ricemath/special` is the public npm package of `wasm/js/package.json`.
- A browser example page is not made yet.

## Tests and proof of equal bits

The gate step `WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)`
builds the release module offline, checks that it needs no imports, and compares every fixture row with native Rust.
It prints a `SKIPPED:` line if Node or the `wasm32-unknown-unknown` target is absent.

- `wasm/examples/fixture_results.rs` reads the named argument columns of the two fixture tables.
  Each native dispatcher call must equal a separate call through the core module path: exact result bits or the same error.
  The oracle columns remain the responsibility of the core tests.
- `wasm/tests/check-types.mjs` compares JavaScript exports and TypeScript value declarations,
  the `Functions` and `Special` members with the loaded wrapper, and the private package metadata.
- `wasm/tests/replay.mjs` writes arguments through the raw module ABI and compares status codes,
  result counts and bits, or the error field. It also checks six named methods in each precision,
  two wrapper errors and the root crate version.

The native stream has eight tab-separated fields: `R`, precision (`f64` or `f32`), function name,
row id (`file:line`), comma-separated argument bits, status code, comma-separated result bits (or `-`),
and error field (`-` for empty or success). Bits are 16 hexadecimal digits of an f64, including widened f32 values.
The final line is `END 7196`; there are 4057 f64 rows and 3139 f32 rows across all 21 functions.
The scripts exit with status 1 on a mismatch; replay reports at most 20 row differences.
A successful step prints:

```text
types check: 3 exports, 5 declarations, 27 members match
wasm replay: 7196 fixture rows with equal bits (f64 4057, f32 3139), 15 wrapper checks
```

## Bulk call

`callArray(name, ...columns)` of `m.f64` takes one `Float64Array` for each input and gives
`{ value: Float64Array, status: Int32Array }`. It makes one call across the wasm boundary
(`rm_special_wasm_call_bulk`) for the whole column; the loop is inside the module. A bad row has NaN and its
code in `status` (0 value, 1 invalid input, 2 no value, 3 no convergence). A column of length 1 is used for
every row. A mistake in the call gives a `SpecialError` with code 100. See [bulk data](guide/bulk-data.md).

```js
const { value, status } = m.f64.callArray("gamma_p", Float64Array.of(2.5), Float64Array.of(0.5, 1, 2, 4));
```

## Example

The program is `wasm/js/example.mjs`. The gate compares its output with the block below,
using the module copied to `target/wasm/` by the preceding WebAssembly step.
After running the gate, run the example from the repository root:

```sh
node wasm/js/example.mjs target/wasm/ricemath_special_wasm.wasm
```

<!-- expected output of wasm/js/example.mjs -->
```text
gamma(4.5) = 11.63172839656745
lnGamma(100) = 359.1342053695754
erf(0.5) = 0.5204998778130465
erfInv(erf(0.5)) = 0.5
gammaP(2.5, 1.5) = 0.30001416412137244
betaInc(2.5, 3.5, 0.4) = 0.48690419152611697
f32.gamma(4.5) = 11.6317282
gamma(-3): code 2, kindName no_value
gammaP(2.5, NaN): code 513, kindName invalid_input, position 1, field x, reason must be finite and at least 0
```

## Stable helper functions

The module has the 20 stable helper functions of the Rust module `stable`, for 64-bit and 32-bit floats: `special.f64.log1pexp(x)` and `special.f32.log1pexp(x)`, and the same for `log1mexp`, `logaddexp`, `logsubexp`, `logsumexp`, `logsumexpWeighted`, `logit`, `expit`, `logExpit`, `xlogy`, `xlog1py`, `entr`, `relEntr`, `sinc`, `sincPi`, `cosm1`, `exprel`, `powm1`, `sqrt1pm1`, `log1pmx` and `hypot3`. Inputs are dimensionless numbers. `logsumexp` takes one array. `logsumexpWeighted` returns `{log, sign}`. A bad input throws an error. The test is `wasm/tests/stable.mjs`. It replays `tests/data/stable.dat` and `stable_f32.dat` in place and tests `logit(2)`.

## Bessel functions of real order and Bessel zeros

The wrapper has 12 functions of the Rust modules `bessel_real` and `bessel_zeros`, on `m.f64` and `m.f32`. Real order `nu` and `x` are plain numbers: `besselJNu`, `besselYNu`, `besselINu`, `besselKNu`, `besselINuScaled` and `besselKNuScaled` give one number; `besselJyNu` and `besselIkNu` give the pair `[J, Y]` and `[I, K]`. The zero functions take a whole order `n`: `besselJZero(n, k)`, `besselYZero(n, k)` and `besselJPrimeZero(n, k)` give the k-th positive zero, and `besselJZeros(n, len)` gives a `Float64Array` of the first `len` zeros of `J`. A call that the core refuses (a region where the series loses digits, or a result that is not finite) throws `SpecialError` of kind `NO_VALUE`. The module numbers these functions from 500. The script `wasm/tests/airy-bessel.mjs` replays `tests/data/bessel_real/jy.tsv`, `tests/data/bessel_real/ik.tsv` and `tests/data/bessel_zeros/zeros.tsv` in place; the gate runs it.

## Distribution functions

The wrapper has the 16 distribution functions of the Rust module `distributions`, on `m.f64` and `m.f32`: `chi2Cdf`, `chi2Sf`, `chiSquareQuantile`, `chiSquareQuantileUpper`, `gammaDistCdf`, `gammaDistSf`, `gammaDistQuantile`, `poissonCdf`, `poissonSf`, `studentTSf`, `studentTPpf`, `studentTTwoSidedQuantile`, `fQuantile`, `fQuantileUpper`, `binomialSf` and `negBinomialCdf`. The argument order is that of the Rust function. Inputs are plain numbers; `x`, `scale` and the gamma quantile share one unit. Each call returns one number. A bad argument throws `SpecialError` with `field` set to the name of the argument (shape arguments are checked first); an infinite quantile (`studentTPpf` at `p = 0` or `1`) or an overflow throws `SpecialError` of kind `NO_VALUE`. The module numbers these functions from 400. No function is left out. The plain call is `m.f64.chi2Cdf(2, 2)`, which gives 0.6321205588285577. The script `wasm/tests/distributions.mjs` replays `tests/data/distributions/distributions.tsv` in place at the tolerance of each row and tests invalid input; the gate runs it.

The measured real-order forms `bessel_j_nu_u`, `bessel_y_nu_u`, `bessel_i_nu_u`, `bessel_k_nu_u`,
`bessel_i_nu_scaled_u` and `bessel_k_nu_scaled_u`
are not offered in JavaScript. Its wrapper accepts plain numeric arguments for this family;
it has no adapter for an exact order and a measured x. Use the Rust or C measured API.
