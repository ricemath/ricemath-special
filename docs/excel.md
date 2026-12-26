# Excel Office.js add-in (`SPECIAL`)

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

## In plain words

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.
The library needs no other package. It allocates no memory and it works without the standard library.

In Excel you call each function in a cell, for example `=SPECIAL.GAMMA(4.5)`.

## Install

Two add-ins give the same `SPECIAL.<NAME>` functions. Choose one and load only one.

- **Office add-in (this page):** a web add-in that runs the library as WebAssembly. Use it for Excel on the web, Mac and Windows. It needs a small local web server for sideloading.
- **XLL add-in:** a native file for 64-bit Excel on Windows only. It needs no web server. Read [the XLL page](https://github.com/ricemath/ricemath-special/blob/main/docs/excel-xll.md) for its install steps.

Neither add-in is in a store or a registry. Build from a checkout of the repository.

Nothing is published: no AppSource listing and no npm release. The package is private.
The Office.js function, metadata, manifest, runtime and build rows are present; this document completes
the Office.js chain. The native Excel XLL chain follows as a separate binding.

### Build and sideload

Owner steps below are not run by the gate as a sideload workflow. The gate runs the offline build and
local checks only. Use an Excel host that supports custom functions and the shared runtime.

1. Install the `wasm32-unknown-unknown` Rust target and host JavaScript tools once. From the repository
   root, build the module and add-in:

   ```sh
   cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-special-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_special_wasm.wasm target/wasm/
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The add-in build copies the module from `target/wasm/`. The gate prepares that copy automatically;
   the commands above prepare it when building without the gate. Without it the build reports a
   skipped module copy, and the resulting directory cannot load the functions in Excel.
   The output includes `manifest.xml`, `excel/src/functions.html`, generated metadata and JavaScript,
   `excel/src/ricemath_special_wasm.wasm`, and the wrapper under `wasm/js/`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a locally trusted certificate.
   The manifest's `https://localhost:3000/...` URLs are sideload placeholders, not a hosted service.
   Preserve the output directory layout so the module and wrapper imports resolve.
3. In Excel, use **Insert > Add-ins > Upload My Add-in** and select the built `manifest.xml`.
   Wait for the runtime to load, then enter a formula such as `=SPECIAL.ERF(0.5)`.
4. As a separate online owner check, run
   `office-addin-manifest validate target/excel/dist/manifest.xml` with an owner-installed validator.
   The gate's local manifest check does not replace this online check or a real Excel sideload test.

The gate does not install packages, start an HTTPS server, upload a manifest or validate it online.

## Quick start

Type the formulas in cells. The program below calls the same functions with Node, and prints the cell values, one error cell and one deliberate engine error.

From the repository root, run:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_special_wasm.wasm
```

The first argument names the built module. Numeric cell values use 12 significant digits; Excel's
display format can show fewer digits. The first five formulas use different core modules.
The `#NUM!` row is a worksheet formula. The final diagnostic deliberately makes a malformed engine
call through the same error adapter to demonstrate `#VALUE!`; it is not a worksheet formula.
Text after each error cell is the message available for hover display.

<!-- expected output of excel/examples/example.ts -->

```text
Formula / diagnostic | Cell value (12 significant digits)
=SPECIAL.GAMMA(4.5) | 11.6317283966
=SPECIAL.ERF(0.5) | 0.520499877813
=SPECIAL.GAMMA_P(2.5,1.5) | 0.300014164121
=SPECIAL.BETA_INC(2.5,3.5,0.4) | 0.486904191526
=SPECIAL.ZETA(2) | 1.64493406685
=SPECIAL.GAMMA(-3) | #NUM!: no_value (code 2): the argument is a pole of the function
Engine bad call (diagnostic) | #VALUE!: bad_call (code 100): wrong argument count
```

The complete example source is:

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/special.js";
import { call, setEngine } from "../src/engine.ts";
import { beta_inc, erf, gamma, gamma_p, zeta } from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts module.wasm");
const special = await load(readFileSync(path));
setEngine(special);

const rows: [string, () => unknown][] = [
  ["=SPECIAL.GAMMA(4.5)", (): number => gamma(4.5)],
  ["=SPECIAL.ERF(0.5)", (): number => erf(0.5)],
  ["=SPECIAL.GAMMA_P(2.5,1.5)", (): number => gamma_p(2.5, 1.5)],
  ["=SPECIAL.BETA_INC(2.5,3.5,0.4)", (): number => beta_inc(2.5, 3.5, 0.4)],
  ["=SPECIAL.ZETA(2)", (): number => zeta(2)],
  ["=SPECIAL.GAMMA(-3)", (): number => gamma(-3)],
  // Exercise the same Excel error adapter with a deliberately malformed engine call.
  [
    "Engine bad call (diagnostic)",
    (): unknown => call((): Float64Array => special.f64.call("gamma", [])),
  ],
];

console.log("Formula / diagnostic | Cell value (12 significant digits)");
for (const [formula, evaluate] of rows) {
  try {
    const value = evaluate();
    if (typeof value !== "number") throw new Error("Expected a scalar result");
    console.log(`${formula} | ${value.toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !["#NUM!", "#VALUE!"].includes(error.name)) throw error;
    console.log(`${formula} | ${error.name}: ${error.message}`);
  }
}
```

## Functions

Use `=SPECIAL.<NAME>(arguments)` in a cell. All inputs and results are dimensionless numbers. Every argument must be finite. The functions use `double` precision only; there is no single-precision worksheet function. The table uses comma separators; use the separator of your Excel locale.

| Excel name | Arguments (dimensionless, finite) | Section |
|---|---|---|
| `SPECIAL.ERF` | `x`: finite real number. | [`ERF`](#erf) |
| `SPECIAL.ERFC` | `x`: finite real number. | [`ERFC`](#erfc) |
| `SPECIAL.ERFCX` | `x`: finite real number; negative inputs can overflow. | [`ERFCX`](#erfcx) |
| `SPECIAL.DAWSON` | `x`: finite real number. | [`DAWSON`](#dawson) |
| `SPECIAL.ERFI` | `x`: finite real number. | [`ERFI`](#erfi) |
| `SPECIAL.LN_ERFC` | `x`: finite real number; positive infinity gives no value. | [`LN_ERFC`](#ln_erfc) |
| `SPECIAL.NORMAL_CDF` | `x`: finite real number. | [`NORMAL_CDF`](#normal_cdf) |
| `SPECIAL.LN_NORMAL_CDF` | `x`: finite real number. | [`LN_NORMAL_CDF`](#ln_normal_cdf) |
| `SPECIAL.ERF_INV` | `p`: finite probability in [-1, 1]; endpoints give no value. | [`ERF_INV`](#erf_inv) |
| `SPECIAL.ERFC_INV` | `q`: finite probability in [0, 2]; endpoints give no value. | [`ERFC_INV`](#erfc_inv) |
| `SPECIAL.NORMAL_QUANTILE` | `p`: finite probability in [0, 1]; endpoints give no value. | [`NORMAL_QUANTILE`](#normal_quantile) |
| `SPECIAL.NORMAL_QUANTILE_UPPER` | `q`: finite probability in [0, 1]; endpoints give no value. | [`NORMAL_QUANTILE_UPPER`](#normal_quantile_upper) |
| `SPECIAL.LN_NORMAL_QUANTILE` | `ln_p`: finite natural log probability <= 0; zero gives no value. | [`LN_NORMAL_QUANTILE`](#ln_normal_quantile) |
| `SPECIAL.GAMMA` | `x`: finite real number excluding zero and negative integers. | [`GAMMA`](#gamma) |
| `SPECIAL.LN_GAMMA` | `x`: finite real number excluding zero and negative integers. | [`LN_GAMMA`](#ln_gamma) |
| `SPECIAL.GAMMA_SIGN` | `x`: finite real number excluding zero and negative integers. | [`GAMMA_SIGN`](#gamma_sign) |
| `SPECIAL.BETA` | `a`: finite shape > 0; `b`: finite shape > 0. | [`BETA`](#beta) |
| `SPECIAL.LN_BETA` | `a`: finite shape > 0; `b`: finite shape > 0. | [`LN_BETA`](#ln_beta) |
| `SPECIAL.GAMMA_RATIO` | `a`: finite real number > 0; `b`: finite real number > 0. | [`GAMMA_RATIO`](#gamma_ratio) |
| `SPECIAL.POCHHAMMER` | `x`: finite real number > 0; `n`: finite real increment >= 0. | [`POCHHAMMER`](#pochhammer) |
| `SPECIAL.BINOMIAL` | `n`: finite real number > -1; n - k > -1; `k`: finite real number > -1; n - k > -1. | [`BINOMIAL`](#binomial) |
| `SPECIAL.LN_BINOMIAL` | `n`: finite real number > -1; n - k > -1; `k`: finite real number > -1; n - k > -1. | [`LN_BINOMIAL`](#ln_binomial) |
| `SPECIAL.LN_POCHHAMMER` | `x`: finite real number > 0; `n`: finite real increment >= 0. | [`LN_POCHHAMMER`](#ln_pochhammer) |
| `SPECIAL.BETA_INC` | `a`: finite shape > 0; `b`: finite shape > 0; `x`: finite coordinate in [0, 1]. | [`BETA_INC`](#beta_inc) |
| `SPECIAL.BETA_INC_C` | `a`: finite shape > 0; `b`: finite shape > 0; `x`: finite coordinate in [0, 1]. | [`BETA_INC_C`](#beta_inc_c) |
| `SPECIAL.STUDENT_T_CDF` | `df`: finite degrees of freedom > 0; `t`: finite real coordinate. | [`STUDENT_T_CDF`](#student_t_cdf) |
| `SPECIAL.F_CDF` | `d1`: finite numerator degrees > 0; `d2`: finite denominator degrees > 0; `x`: finite coordinate >= 0. | [`F_CDF`](#f_cdf) |
| `SPECIAL.F_SF` | `d1`: finite numerator degrees > 0; `d2`: finite denominator degrees > 0; `x`: finite coordinate >= 0. | [`F_SF`](#f_sf) |
| `SPECIAL.BINOMIAL_CDF` | `k`: finite whole threshold; `n`: finite whole trial count >= 0; `p`: finite probability in [0, 1]. | [`BINOMIAL_CDF`](#binomial_cdf) |
| `SPECIAL.BETA_INC_INV` | `a`: finite shape > 0; `b`: finite shape > 0; `p`: finite probability in [0, 1]. | [`BETA_INC_INV`](#beta_inc_inv) |
| `SPECIAL.EXPINT_EN` | `n`: whole order in [0, 1000]; `x`: finite coordinate >= 0; zero is a pole for n <= 1. | [`EXPINT_EN`](#expint_en) |
| `SPECIAL.EXPINT_E1` | `x`: finite coordinate >= 0; zero is a pole. | [`EXPINT_E1`](#expint_e1) |
| `SPECIAL.GAMMA_P` | `a`: finite shape > 0; `x`: finite coordinate >= 0; negative zero is invalid. | [`GAMMA_P`](#gamma_p) |
| `SPECIAL.GAMMA_Q` | `a`: finite shape > 0; `x`: finite coordinate >= 0; negative zero is invalid. | [`GAMMA_Q`](#gamma_q) |
| `SPECIAL.GAMMA_P_INV` | `a`: finite shape > 0; `p`: finite probability in [0, 1]; one gives no value. | [`GAMMA_P_INV`](#gamma_p_inv) |
| `SPECIAL.GAMMA_Q_INV` | `a`: finite shape > 0; `q`: finite probability in [0, 1]; zero gives no value. | [`GAMMA_Q_INV`](#gamma_q_inv) |
| `SPECIAL.DIGAMMA` | `x`: finite real coordinate excluding zero and negative integers. | [`DIGAMMA`](#digamma) |
| `SPECIAL.TRIGAMMA` | `x`: finite real coordinate excluding zero and negative integers. | [`TRIGAMMA`](#trigamma) |
| `SPECIAL.POLYGAMMA` | `n`: whole order in [0, 64]; `x`: finite coordinate; x > 0 for n >= 2; no poles. | [`POLYGAMMA`](#polygamma) |
| `SPECIAL.HURWITZ_ZETA` | `s`: finite exponent > 1; `q`: finite shift > 0. | [`HURWITZ_ZETA`](#hurwitz_zeta) |
| `SPECIAL.ZETA` | `s`: finite real exponent; one is a pole. | [`ZETA`](#zeta) |
| `SPECIAL.ZETAC` | `s`: finite real exponent; one is a pole. | [`ZETAC`](#zetac) |
| `SPECIAL.DILOG` | `x`: finite coordinate <= 1. | [`DILOG`](#dilog) |
| `SPECIAL.DIRICHLET_ETA` | `s`: finite real exponent. | [`DIRICHLET_ETA`](#dirichlet_eta) |
| `SPECIAL.STRUVE_H0` | `x`: finite coordinate. | [`STRUVE_H0`](#struve_h0) |
| `SPECIAL.STRUVE_H1` | `x`: finite coordinate. | [`STRUVE_H1`](#struve_h1) |
| `SPECIAL.STRUVE_L0` | `x`: finite coordinate. | [`STRUVE_L0`](#struve_l0) |
| `SPECIAL.STRUVE_L1` | `x`: finite coordinate. | [`STRUVE_L1`](#struve_l1) |
<<<<<<< HEAD
| `SPECIAL.BESSEL_J_NU` | `nu`: real number with |nu| <= 200. `x`: real number from 0 to 100000. | [`BESSEL_J_NU`](#bessel_j_nu) |
| `SPECIAL.BESSEL_Y_NU` | `nu`: real number with |nu| <= 200. `x`: real number from 0 to 100000. | [`BESSEL_Y_NU`](#bessel_y_nu) |
| `SPECIAL.BESSEL_I_NU` | `nu`: real number with |nu| <= 200. `x`: real number from 0 to 100000. | [`BESSEL_I_NU`](#bessel_i_nu) |
| `SPECIAL.BESSEL_K_NU` | `nu`: real number with |nu| <= 200. `x`: real number from 0 to 100000. | [`BESSEL_K_NU`](#bessel_k_nu) |
| `SPECIAL.BESSEL_I_NU_SCALED` | `nu`: real number with |nu| <= 200. `x`: real number from 0 to 100000. | [`BESSEL_I_NU_SCALED`](#bessel_i_nu_scaled) |
| `SPECIAL.BESSEL_K_NU_SCALED` | `nu`: real number with |nu| <= 200. `x`: real number from 0 to 100000. | [`BESSEL_K_NU_SCALED`](#bessel_k_nu_scaled) |
| `SPECIAL.BESSEL_J_ZERO` | `n`: whole number from 0 to 100. `k`: whole number from 1 to 1000. | [`BESSEL_J_ZERO`](#bessel_j_zero) |
| `SPECIAL.BESSEL_Y_ZERO` | `n`: whole number from 0 to 100. `k`: whole number from 1 to 1000. | [`BESSEL_Y_ZERO`](#bessel_y_zero) |
| `SPECIAL.BESSEL_J_PRIME_ZERO` | `n`: whole number from 0 to 100. `k`: whole number from 1 to 1000. | [`BESSEL_J_PRIME_ZERO`](#bessel_j_prime_zero) |
=======
| `SPECIAL.AIRY_AI` | `x`: finite real number. Large positive x gives a result that underflows to 0. | [`AIRY_AI`](#airy_ai) |
| `SPECIAL.AIRY_AIP` | `x`: finite real number. | [`AIRY_AIP`](#airy_aip) |
| `SPECIAL.AIRY_BI` | `x`: finite real number. Large positive x can overflow. | [`AIRY_BI`](#airy_bi) |
| `SPECIAL.AIRY_BIP` | `x`: finite real number. Large positive x can overflow. | [`AIRY_BIP`](#airy_bip) |
| `SPECIAL.AIRY_AIE` | `x`: finite real number >= 0. | [`AIRY_AIE`](#airy_aie) |
| `SPECIAL.AIRY_AIPE` | `x`: finite real number >= 0. | [`AIRY_AIPE`](#airy_aipe) |
| `SPECIAL.AIRY_BIE` | `x`: finite real number >= 0. | [`AIRY_BIE`](#airy_bie) |
| `SPECIAL.AIRY_BIPE` | `x`: finite real number >= 0. | [`AIRY_BIPE`](#airy_bipe) |
| `SPECIAL.BESSEL_J0` | `x`: finite real number. | [`BESSEL_J0`](#bessel_j0) |
| `SPECIAL.BESSEL_J1` | `x`: finite real number. | [`BESSEL_J1`](#bessel_j1) |
| `SPECIAL.BESSEL_Y0` | `x`: finite real number > 0. | [`BESSEL_Y0`](#bessel_y0) |
| `SPECIAL.BESSEL_Y1` | `x`: finite real number > 0. | [`BESSEL_Y1`](#bessel_y1) |
| `SPECIAL.BESSEL_I0` | `x`: finite real number. Large |x| can overflow. | [`BESSEL_I0`](#bessel_i0) |
| `SPECIAL.BESSEL_I1` | `x`: finite real number. Large |x| can overflow. | [`BESSEL_I1`](#bessel_i1) |
| `SPECIAL.BESSEL_I0E` | `x`: finite real number. | [`BESSEL_I0E`](#bessel_i0e) |
| `SPECIAL.BESSEL_I1E` | `x`: finite real number. | [`BESSEL_I1E`](#bessel_i1e) |
| `SPECIAL.BESSEL_K0` | `x`: finite real number > 0. | [`BESSEL_K0`](#bessel_k0) |
| `SPECIAL.BESSEL_K1` | `x`: finite real number > 0. | [`BESSEL_K1`](#bessel_k1) |
| `SPECIAL.BESSEL_K0E` | `x`: finite real number > 0. | [`BESSEL_K0E`](#bessel_k0e) |
| `SPECIAL.BESSEL_K1E` | `x`: finite real number > 0. | [`BESSEL_K1E`](#bessel_k1e) |
| `SPECIAL.BESSEL_JN` | `n`: whole-number order; `x`: finite real number. | [`BESSEL_JN`](#bessel_jn) |
| `SPECIAL.BESSEL_YN` | `n`: whole-number order; `x`: finite real number > 0. | [`BESSEL_YN`](#bessel_yn) |
| `SPECIAL.BESSEL_IN` | `n`: whole-number order; `x`: finite real number. | [`BESSEL_IN`](#bessel_in) |
| `SPECIAL.BESSEL_INE` | `n`: whole-number order; `x`: finite real number. | [`BESSEL_INE`](#bessel_ine) |
| `SPECIAL.BESSEL_KN` | `n`: whole-number order; `x`: finite real number > 0. | [`BESSEL_KN`](#bessel_kn) |
| `SPECIAL.BESSEL_KNE` | `n`: whole-number order; `x`: finite real number > 0. | [`BESSEL_KNE`](#bessel_kne) |
| `SPECIAL.SPHERICAL_BESSEL_J` | `n`: whole-number order, 0 or more; `x`: finite real number. | [`SPHERICAL_BESSEL_J`](#spherical_bessel_j) |
| `SPECIAL.SPHERICAL_BESSEL_Y` | `n`: whole-number order, 0 or more; `x`: finite real number > 0. | [`SPHERICAL_BESSEL_Y`](#spherical_bessel_y) |
| `SPECIAL.AIRY` | `x`: finite real number. | [`AIRY`](#airy) |
| `SPECIAL.AIRY_SCALED` | `x`: finite real number >= 0. | [`AIRY_SCALED`](#airy_scaled) |
| `SPECIAL.BESSEL_J_FILL` | `x`: finite real number; `len`: whole number of orders, 0 to 10000000. | [`BESSEL_J_FILL`](#bessel_j_fill) |
| `SPECIAL.BESSEL_Y_FILL` | `x`: finite real number. It must be > 0; `len`: whole number of orders, 0 to 10000000. | [`BESSEL_Y_FILL`](#bessel_y_fill) |
| `SPECIAL.BESSEL_I_FILL` | `x`: finite real number; `len`: whole number of orders, 0 to 10000000. | [`BESSEL_I_FILL`](#bessel_i_fill) |
| `SPECIAL.BESSEL_IE_FILL` | `x`: finite real number; `len`: whole number of orders, 0 to 10000000. | [`BESSEL_IE_FILL`](#bessel_ie_fill) |
| `SPECIAL.BESSEL_K_FILL` | `x`: finite real number. It must be > 0; `len`: whole number of orders, 0 to 10000000. | [`BESSEL_K_FILL`](#bessel_k_fill) |
| `SPECIAL.BESSEL_KE_FILL` | `x`: finite real number. It must be > 0; `len`: whole number of orders, 0 to 10000000. | [`BESSEL_KE_FILL`](#bessel_ke_fill) |
| `SPECIAL.AIRY_AI_ZEROS` | `len`: whole number of zeros, 1 or more. | [`AIRY_AI_ZEROS`](#airy_ai_zeros) |
| `SPECIAL.AIRY_AIP_ZEROS` | `len`: whole number of zeros, 1 or more. | [`AIRY_AIP_ZEROS`](#airy_aip_zeros) |
| `SPECIAL.AIRY_BI_ZEROS` | `len`: whole number of zeros, 1 or more. | [`AIRY_BI_ZEROS`](#airy_bi_zeros) |
| `SPECIAL.AIRY_BIP_ZEROS` | `len`: whole number of zeros, 1 or more. | [`AIRY_BIP_ZEROS`](#airy_bip_zeros) |
| `SPECIAL.BESSEL_J_NU` | `nu`: finite real order, -200 to 200; `x`: finite real number, 0 to 100000. A region where the series loses digits gives an error. | [`BESSEL_J_NU`](#bessel_j_nu) |
| `SPECIAL.BESSEL_Y_NU` | `nu`: finite real order, -200 to 200; `x`: finite real number, 0 to 100000. A region where the series loses digits gives an error. | [`BESSEL_Y_NU`](#bessel_y_nu) |
| `SPECIAL.BESSEL_I_NU` | `nu`: finite real order, -200 to 200; `x`: finite real number, 0 to 100000. A region where the series loses digits gives an error. | [`BESSEL_I_NU`](#bessel_i_nu) |
| `SPECIAL.BESSEL_K_NU` | `nu`: finite real order, -200 to 200; `x`: finite real number, 0 to 100000. A region where the series loses digits gives an error. | [`BESSEL_K_NU`](#bessel_k_nu) |
| `SPECIAL.BESSEL_I_NU_SCALED` | `nu`: finite real order, -200 to 200; `x`: finite real number, 0 to 100000. A region where the series loses digits gives an error. | [`BESSEL_I_NU_SCALED`](#bessel_i_nu_scaled) |
| `SPECIAL.BESSEL_K_NU_SCALED` | `nu`: finite real order, -200 to 200; `x`: finite real number, 0 to 100000. A region where the series loses digits gives an error. | [`BESSEL_K_NU_SCALED`](#bessel_k_nu_scaled) |
| `SPECIAL.BESSEL_JY_NU` | `nu`: finite real order, -200 to 200; `x`: finite real number, 0 to 100000. A region where the series loses digits gives an error. | [`BESSEL_JY_NU`](#bessel_jy_nu) |
| `SPECIAL.BESSEL_IK_NU` | `nu`: finite real order, -200 to 200; `x`: finite real number, 0 to 100000. A region where the series loses digits gives an error. | [`BESSEL_IK_NU`](#bessel_ik_nu) |
| `SPECIAL.BESSEL_J_ZERO` | `n`: whole order, 0 to 100; `k`: whole index of the zero, 1 to 1000. | [`BESSEL_J_ZERO`](#bessel_j_zero) |
| `SPECIAL.BESSEL_Y_ZERO` | `n`: whole order, 0 to 100; `k`: whole index of the zero, 1 to 1000. | [`BESSEL_Y_ZERO`](#bessel_y_zero) |
| `SPECIAL.BESSEL_J_PRIME_ZERO` | `n`: whole order, 0 to 100; `k`: whole index of the zero, 1 to 1000. | [`BESSEL_J_PRIME_ZERO`](#bessel_j_prime_zero) |
| `SPECIAL.BESSEL_J_ZEROS` | `n`: whole order, 0 to 100; `len`: whole number of zeros, 0 to 1000. | [`BESSEL_J_ZEROS`](#bessel_j_zeros) |
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
| `SPECIAL.LOG1PEXP` | `x`: dimensionless real number. | [`LOG1PEXP`](#log1pexp) |
| `SPECIAL.LOG1MEXP` | `x`: dimensionless real number at most 0; 0 gives minus infinity. | [`LOG1MEXP`](#log1mexp) |
| `SPECIAL.LOGADDEXP` | `a`: dimensionless real number. `b`: dimensionless real number. | [`LOGADDEXP`](#logaddexp) |
| `SPECIAL.LOGSUBEXP` | `a`: dimensionless real number, at least b. `b`: dimensionless real number, at most a. | [`LOGSUBEXP`](#logsubexp) |
| `SPECIAL.LOGSUMEXP` | `xs`: one range of real numbers. | [`LOGSUMEXP`](#logsumexp) |
| `SPECIAL.LOGSUMEXP_WEIGHTED` | `xs`, `weights`: two ranges of the same size. | [`LOGSUMEXP_WEIGHTED`](#logsumexp_weighted) |
| `SPECIAL.LOGIT` | `p`: dimensionless probability from 0 to 1. | [`LOGIT`](#logit) |
| `SPECIAL.EXPIT` | `x`: dimensionless real number. | [`EXPIT`](#expit) |
| `SPECIAL.LOG_EXPIT` | `x`: dimensionless real number. | [`LOG_EXPIT`](#log_expit) |
| `SPECIAL.XLOGY` | `x`: dimensionless real number. `y`: dimensionless real number. | [`XLOGY`](#xlogy) |
| `SPECIAL.XLOG1PY` | `x`: dimensionless real number. `y`: dimensionless real number. | [`XLOG1PY`](#xlog1py) |
| `SPECIAL.ENTR` | `x`: dimensionless real number. | [`ENTR`](#entr) |
| `SPECIAL.REL_ENTR` | `x`: dimensionless real number. `y`: dimensionless real number. | [`REL_ENTR`](#rel_entr) |
| `SPECIAL.SINC` | `x`: angle in radian. | [`SINC`](#sinc) |
| `SPECIAL.SINC_PI` | `x`: angle in half turns. | [`SINC_PI`](#sinc_pi) |
| `SPECIAL.COSM1` | `x`: angle in radian. | [`COSM1`](#cosm1) |
| `SPECIAL.EXPREL` | `x`: dimensionless real number. | [`EXPREL`](#exprel) |
| `SPECIAL.POWM1` | `x`: dimensionless base; below 0 needs a whole y. `y`: dimensionless exponent. | [`POWM1`](#powm1) |
| `SPECIAL.SQRT1PM1` | `x`: dimensionless real number, at least -1. | [`SQRT1PM1`](#sqrt1pm1) |
| `SPECIAL.LOG1PMX` | `x`: dimensionless real number above -1. | [`LOG1PMX`](#log1pmx) |
| `SPECIAL.HYPOT3` | `x`: dimensionless real number. `y`: dimensionless real number. `z`: dimensionless real number. | [`HYPOT3`](#hypot3) |
| `SPECIAL.CHI2_CDF` | `x`: dimensionless chi-square value, at least 0. `k`: dimensionless degrees of freedom above 0. | [`CHI2_CDF`](#chi2_cdf) |
| `SPECIAL.CHI2_SF` | `x`: dimensionless chi-square value, at least 0. `k`: dimensionless degrees of freedom above 0. | [`CHI2_SF`](#chi2_sf) |
| `SPECIAL.CHI_SQUARE_QUANTILE` | `p`: dimensionless probability in [0, 1]. `k`: dimensionless degrees of freedom above 0. | [`CHI_SQUARE_QUANTILE`](#chi_square_quantile) |
| `SPECIAL.CHI_SQUARE_QUANTILE_UPPER` | `q`: dimensionless upper-tail probability in [0, 1]. `k`: dimensionless degrees of freedom above 0. | [`CHI_SQUARE_QUANTILE_UPPER`](#chi_square_quantile_upper) |
| `SPECIAL.GAMMA_DIST_CDF` | `x`: value of the gamma variable, in the unit of scale. `shape`: dimensionless shape above 0. `scale`: scale above 0, in the unit of x. | [`GAMMA_DIST_CDF`](#gamma_dist_cdf) |
| `SPECIAL.GAMMA_DIST_SF` | `x`: value of the gamma variable, in the unit of scale. `shape`: dimensionless shape above 0. `scale`: scale above 0, in the unit of x. | [`GAMMA_DIST_SF`](#gamma_dist_sf) |
| `SPECIAL.GAMMA_DIST_QUANTILE` | `p`: dimensionless probability in [0, 1]. `shape`: dimensionless shape above 0. `scale`: scale above 0, in the unit of x. | [`GAMMA_DIST_QUANTILE`](#gamma_dist_quantile) |
| `SPECIAL.POISSON_CDF` | `k`: dimensionless count, a whole number at least 0. `mean`: dimensionless mean count at least 0. | [`POISSON_CDF`](#poisson_cdf) |
| `SPECIAL.POISSON_SF` | `k`: dimensionless count, a whole number at least 0. `mean`: dimensionless mean count at least 0. | [`POISSON_SF`](#poisson_sf) |
| `SPECIAL.STUDENT_T_SF` | `t`: dimensionless student t value. `df`: dimensionless degrees of freedom above 0. | [`STUDENT_T_SF`](#student_t_sf) |
| `SPECIAL.STUDENT_T_PPF` | `p`: dimensionless probability in [0, 1]. `df`: dimensionless degrees of freedom above 0. | [`STUDENT_T_PPF`](#student_t_ppf) |
| `SPECIAL.STUDENT_T_TWO_SIDED_QUANTILE` | `confidence`: dimensionless confidence level in [0, 1]. `df`: dimensionless degrees of freedom above 0. | [`STUDENT_T_TWO_SIDED_QUANTILE`](#student_t_two_sided_quantile) |
| `SPECIAL.F_QUANTILE` | `p`: dimensionless probability in [0, 1]. `d1`: dimensionless numerator degrees of freedom above 0. `d2`: dimensionless denominator degrees of freedom above 0. | [`F_QUANTILE`](#f_quantile) |
| `SPECIAL.F_QUANTILE_UPPER` | `q`: dimensionless upper-tail probability in [0, 1]. `d1`: dimensionless numerator degrees of freedom above 0. `d2`: dimensionless denominator degrees of freedom above 0. | [`F_QUANTILE_UPPER`](#f_quantile_upper) |
| `SPECIAL.BINOMIAL_SF` | `k`: dimensionless count, a whole number at least 0. `n`: dimensionless number of trials, a whole number at least 0. `p`: dimensionless success probability in [0, 1]. | [`BINOMIAL_SF`](#binomial_sf) |
| `SPECIAL.NEG_BINOMIAL_CDF` | `k`: dimensionless count, a whole number at least 0. `r`: dimensionless number of successes above 0. `p`: dimensionless success probability in [0, 1]. | [`NEG_BINOMIAL_CDF`](#neg_binomial_cdf) |
| `SPECIAL.FRESNEL_C` | `x`: finite real number | [`FRESNEL_C`](#fresnel_c) |
| `SPECIAL.FRESNEL_S` | `x`: finite real number | [`FRESNEL_S`](#fresnel_s) |
| `SPECIAL.FRESNEL_F` | `x`: finite real number >= 0. | [`FRESNEL_F`](#fresnel_f) |
| `SPECIAL.FRESNEL_G` | `x`: finite real number >= 0. | [`FRESNEL_G`](#fresnel_g) |
| `SPECIAL.SIN_INTEGRAL` | `x`: finite real number | [`SIN_INTEGRAL`](#sin_integral) |
| `SPECIAL.SIN_INTEGRAL_SI` | `x`: finite real number | [`SIN_INTEGRAL_SI`](#sin_integral_si) |
| `SPECIAL.COS_INTEGRAL` | `x`: finite real number > 0. | [`COS_INTEGRAL`](#cos_integral) |
| `SPECIAL.COS_INTEGRAL_CIN` | `x`: finite real number | [`COS_INTEGRAL_CIN`](#cos_integral_cin) |
| `SPECIAL.SINH_INTEGRAL` | `x`: finite real number | [`SINH_INTEGRAL`](#sinh_integral) |
| `SPECIAL.COSH_INTEGRAL` | `x`: finite real number > 0. | [`COSH_INTEGRAL`](#cosh_integral) |
| `SPECIAL.TRIG_INTEGRAL_F` | `x`: finite real number > 0. | [`TRIG_INTEGRAL_F`](#trig_integral_f) |
| `SPECIAL.TRIG_INTEGRAL_G` | `x`: finite real number > 0. | [`TRIG_INTEGRAL_G`](#trig_integral_g) |
| `SPECIAL.EXPINT_EIN` | `x`: finite real number | [`EXPINT_EIN`](#expint_ein) |
| `SPECIAL.EXPINT_EI` | `x`: finite real number | [`EXPINT_EI`](#expint_ei) |
| `SPECIAL.EXPINT_EI_SCALED` | `x`: finite real number | [`EXPINT_EI_SCALED`](#expint_ei_scaled) |
| `SPECIAL.LOG_INTEGRAL` | `x`: finite real number >= 0. | [`LOG_INTEGRAL`](#log_integral) |
| `SPECIAL.LOG_INTEGRAL_OFFSET` | `x`: finite real number >= 2. | [`LOG_INTEGRAL_OFFSET`](#log_integral_offset) |
| `SPECIAL.FRESNEL` | `x`: finite real number | [`FRESNEL`](#fresnel) |
| `SPECIAL.SIN_COS_INTEGRAL` | `x`: finite real number > 0. | [`SIN_COS_INTEGRAL`](#sin_cos_integral) |

### `ERF`

- **In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

- **Call:** `=SPECIAL.ERF(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number. |

- **Result:** one number in the cell, no unit. A value from -1 to 1. It is 0 at `x = 0`.
- **Errors:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.ERF(0.5) | 0.520499877813
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `ERFC`

- **In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

- **Call:** `=SPECIAL.ERFC(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number. |

- **Result:** one number in the cell, no unit. A value from 0 to 2.
- **Errors:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.ERFC(0.5) | 0.479500122187
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `ERFCX`

- **In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

- **Call:** `=SPECIAL.ERFCX(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number; negative inputs can overflow. |

- **Result:** one number in the cell, no unit. A positive value. It is 1 at `x = 0`.
- **Errors:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.ERFCX(2) | 0.255395676311
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `DAWSON`

- **In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

- **Call:** `=SPECIAL.DAWSON(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number. |

- **Result:** one number in the cell, no unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.
- **Errors:** `x` is not finite (invalid input). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.DAWSON(1.5) | 0.428249071085
```

- **Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### `ERFI`

- **In plain words:** Gives the imaginary error function. It is the error function for an imaginary input, divided by the imaginary unit. Use it in some diffusion and plasma formulas.

- **Call:** `=SPECIAL.ERFI(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.ERFI(0.5) | 0.614952094697
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `LN_ERFC`

- **In plain words:** Gives the natural logarithm of the complementary error function. Use it when erfc is too small to store.

- **Call:** `=SPECIAL.LN_ERFC(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number; positive infinity gives no value. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LN_ERFC(2) | -5.36494126462
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `NORMAL_CDF`

- **In plain words:** Gives the chance that a standard normal variable is below `x`. Use it to turn a z-score into a chance.

- **Call:** `=SPECIAL.NORMAL_CDF(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.NORMAL_CDF(1.5) | 0.933192798731
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `LN_NORMAL_CDF`

- **In plain words:** Gives the natural logarithm of the normal chance below `x`. Use it for very small chances.

- **Call:** `=SPECIAL.LN_NORMAL_CDF(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LN_NORMAL_CDF(-2) | -3.78318433368
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `ERF_INV`

- **In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

- **Call:** `=SPECIAL.ERF_INV(p)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number (cell or typed value) | none | finite probability | finite probability in [-1, 1]; endpoints give no value. |

- **Result:** one number in the cell, no unit. The `x` with `erf(x) = p`.
- **Errors:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.ERF_INV(0.5) | 0.476936276204
```

- **Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### `ERFC_INV`

- **In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

- **Call:** `=SPECIAL.ERFC_INV(q)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number (cell or typed value) | none | finite probability | finite probability in [0, 2]; endpoints give no value. |

- **Result:** one number in the cell, no unit. The `x` with `erfc(x) = q`.
- **Errors:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.ERFC_INV(0.5) | 0.476936276204
```

- **Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### `NORMAL_QUANTILE`

- **In plain words:** Gives the z-score for a lower-tail chance `p`. It is the inverse of the normal chance.

- **Call:** `=SPECIAL.NORMAL_QUANTILE(p)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number (cell or typed value) | none | finite probability | finite probability in [0, 1]; endpoints give no value. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.NORMAL_QUANTILE(0.975) | 1.95996398454
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `NORMAL_QUANTILE_UPPER`

- **In plain words:** Gives the z-score for an upper-tail chance `q`. Use it for small upper tails.

- **Call:** `=SPECIAL.NORMAL_QUANTILE_UPPER(q)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number (cell or typed value) | none | finite probability | finite probability in [0, 1]; endpoints give no value. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.NORMAL_QUANTILE_UPPER(0.025) | 1.95996398454
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `LN_NORMAL_QUANTILE`

- **In plain words:** Gives the z-score for a chance that you give as a natural logarithm `ln_p`.

- **Call:** `=SPECIAL.LN_NORMAL_QUANTILE(ln_p)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ln_p` | number (cell or typed value) | none | finite natural log probability | finite natural log probability <= 0; zero gives no value. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LN_NORMAL_QUANTILE(-1.5) | -0.761664412639
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `GAMMA`

- **In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

- **Call:** `=SPECIAL.GAMMA(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number excluding zero and negative integers. |

- **Result:** one number in the cell, no unit. The value of gamma at `x`. It is negative for some negative `x`.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`. Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.GAMMA(4.5) | 11.6317283966
```

- **Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### `LN_GAMMA`

- **In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

- **Call:** `=SPECIAL.LN_GAMMA(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number excluding zero and negative integers. |

- **Result:** one number in the cell, no unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LN_GAMMA(10.5) | 13.9406252194
```

- **Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### `GAMMA_SIGN`

- **In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

- **Call:** `=SPECIAL.GAMMA_SIGN(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number excluding zero and negative integers. |

- **Result:** one number in the cell, no unit. `1` if gamma(x) is positive, `-1` if it is negative.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.GAMMA_SIGN(-1.5) | 1
```

- **Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### `BETA`

- **In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

- **Call:** `=SPECIAL.BETA(a, b)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or typed value) | none | finite shape | finite shape > 0. |
| `b` | number (cell or typed value) | none | finite shape | finite shape > 0. |

- **Result:** one number in the cell, no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).
- **Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BETA(2.5,3.5) | 0.0368155389093
```

- **Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### `LN_BETA`

- **In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

- **Call:** `=SPECIAL.LN_BETA(a, b)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or typed value) | none | finite shape | finite shape > 0. |
| `b` | number (cell or typed value) | none | finite shape | finite shape > 0. |

- **Result:** one number in the cell, no unit. The value of ln(beta(a, b)).
- **Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LN_BETA(2.5,3.5) | -3.30183526996
```

- **Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### `GAMMA_RATIO`

- **In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

- **Call:** `=SPECIAL.GAMMA_RATIO(a, b)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or typed value) | none | finite real number | finite real number > 0. |
| `b` | number (cell or typed value) | none | finite real number | finite real number > 0. |

- **Result:** one number in the cell, no unit. The value of gamma(a) / gamma(b).
- **Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.GAMMA_RATIO(4.5,3.5) | 3.5
```

- **Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### `POCHHAMMER`

- **In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

- **Call:** `=SPECIAL.POCHHAMMER(x, n)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number > 0. |
| `n` | number (cell or typed value) | none | finite real increment | finite real increment >= 0. |

- **Result:** one number in the cell, no unit. The value of gamma(x + n) / gamma(x).
- **Errors:** `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.POCHHAMMER(2.5,3) | 39.375
```

- **Method:** It uses the gamma ratio method.

### `BINOMIAL`

- **In plain words:** Gives the binomial coefficient: the number of ways to choose `k` items from `n`.

- **Call:** `=SPECIAL.BINOMIAL(n, k)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | finite real number | finite real number > -1; n - k > -1. |
| `k` | number (cell or typed value) | none | finite real number | finite real number > -1; n - k > -1. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BINOMIAL(10,3) | 120
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `LN_BINOMIAL`

- **In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store.

- **Call:** `=SPECIAL.LN_BINOMIAL(n, k)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | finite real number | finite real number > -1; n - k > -1. |
| `k` | number (cell or typed value) | none | finite real number | finite real number > -1; n - k > -1. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LN_BINOMIAL(10,3) | 4.78749174278
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `LN_POCHHAMMER`

- **In plain words:** Gives the natural logarithm of the Pochhammer symbol. Use it when the symbol is too big to store.

- **Call:** `=SPECIAL.LN_POCHHAMMER(x, n)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | finite real number > 0. |
| `n` | number (cell or typed value) | none | finite real increment | finite real increment >= 0. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LN_POCHHAMMER(2.5,3) | 3.67313109715
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `BETA_INC`

- **In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

- **Call:** `=SPECIAL.BETA_INC(a, b, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or typed value) | none | finite shape | finite shape > 0. |
| `b` | number (cell or typed value) | none | finite shape | finite shape > 0. |
| `x` | number (cell or typed value) | none | finite coordinate | finite coordinate in [0, 1]. |

- **Result:** one number in the cell, no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.
- **Errors:** `a`, `b` or `x` is not valid (invalid input). The continued fraction does not converge (no convergence). The result is not finite (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BETA_INC(2.5,3.5,0.4) | 0.486904191526
```

- **Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### `BETA_INC_C`

- **In plain words:** Gives the upper tail of the regularized incomplete beta function: 1 minus `beta_inc`, without loss of accuracy.

- **Call:** `=SPECIAL.BETA_INC_C(a, b, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or typed value) | none | finite shape | finite shape > 0. |
| `b` | number (cell or typed value) | none | finite shape | finite shape > 0. |
| `x` | number (cell or typed value) | none | finite coordinate | finite coordinate in [0, 1]. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BETA_INC_C(2.5,3.5,0.4) | 0.513095808474
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `STUDENT_T_CDF`

- **In plain words:** Gives the chance that a Student t variable with `df` degrees of freedom is below `t`.

- **Call:** `=SPECIAL.STUDENT_T_CDF(df, t)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `df` | number (cell or typed value) | none | finite degrees of freedom | finite degrees of freedom > 0. |
| `t` | number (cell or typed value) | none | finite real coordinate | finite real coordinate. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.STUDENT_T_CDF(5,2) | 0.949030260585
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `F_CDF`

- **In plain words:** Gives the chance that an F variable with `d1` and `d2` degrees of freedom is below `x`.

- **Call:** `=SPECIAL.F_CDF(d1, d2, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | number (cell or typed value) | none | finite numerator degrees | finite numerator degrees > 0. |
| `d2` | number (cell or typed value) | none | finite denominator degrees | finite denominator degrees > 0. |
| `x` | number (cell or typed value) | none | finite coordinate | finite coordinate >= 0. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.F_CDF(5,10,2) | 0.8358050491
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `F_SF`

- **In plain words:** Gives the chance that an F variable with `d1` and `d2` degrees of freedom is above `x`. This is the p-value of an F test.

- **Call:** `=SPECIAL.F_SF(d1, d2, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | number (cell or typed value) | none | finite numerator degrees | finite numerator degrees > 0. |
| `d2` | number (cell or typed value) | none | finite denominator degrees | finite denominator degrees > 0. |
| `x` | number (cell or typed value) | none | finite coordinate | finite coordinate >= 0. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.F_SF(5,10,2) | 0.1641949509
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `BINOMIAL_CDF`

- **In plain words:** Gives the chance of `k` successes or fewer in `n` trials, when each trial succeeds with chance `p`.

- **Call:** `=SPECIAL.BINOMIAL_CDF(k, n, p)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number (cell or typed value) | none | finite whole threshold | finite whole threshold. |
| `n` | number (cell or typed value) | none | finite whole trial count | finite whole trial count >= 0. |
| `p` | number (cell or typed value) | none | finite probability | finite probability in [0, 1]. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BINOMIAL_CDF(3,10,0.5) | 0.171875
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `BETA_INC_INV`

- **In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

- **Call:** `=SPECIAL.BETA_INC_INV(a, b, p)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or typed value) | none | finite shape | finite shape > 0. |
| `b` | number (cell or typed value) | none | finite shape | finite shape > 0. |
| `p` | number (cell or typed value) | none | finite probability | finite probability in [0, 1]. |

- **Result:** one number in the cell, no unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.
- **Errors:** `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BETA_INC_INV(2.5,3.5,0.5) | 0.406844940893
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `EXPINT_EN`

- **In plain words:** Gives the generalized exponential integral of order `n` at `x`.

- **Call:** `=SPECIAL.EXPINT_EN(n, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | whole order | whole order in [0, 1000]. |
| `x` | number (cell or typed value) | none | finite coordinate | finite coordinate >= 0; zero is a pole for n <= 1. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.EXPINT_EN(2,1.5) | 0.0731007865385
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `EXPINT_E1`

- **In plain words:** Gives the exponential integral E1 at `x`.

- **Call:** `=SPECIAL.EXPINT_E1(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite coordinate | finite coordinate >= 0; zero is a pole. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.EXPINT_E1(1.5) | 0.100019582407
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `GAMMA_P`

- **In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

- **Call:** `=SPECIAL.GAMMA_P(a, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or typed value) | none | finite shape | finite shape > 0. |
| `x` | number (cell or typed value) | none | finite coordinate | finite coordinate >= 0; negative zero is invalid. |

- **Result:** one number in the cell, no unit. A value from 0 to 1 (the regularized lower incomplete gamma function).
- **Errors:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.GAMMA_P(2.5,1.5) | 0.300014164121
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `GAMMA_Q`

- **In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

- **Call:** `=SPECIAL.GAMMA_Q(a, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or typed value) | none | finite shape | finite shape > 0. |
| `x` | number (cell or typed value) | none | finite coordinate | finite coordinate >= 0; negative zero is invalid. |

- **Result:** one number in the cell, no unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`.
- **Errors:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.GAMMA_Q(2.5,1.5) | 0.699985835879
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `GAMMA_P_INV`

- **In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

- **Call:** `=SPECIAL.GAMMA_P_INV(a, p)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or typed value) | none | finite shape | finite shape > 0. |
| `p` | number (cell or typed value) | none | finite probability | finite probability in [0, 1]; one gives no value. |

- **Result:** one number in the cell, no unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.
- **Errors:** `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.GAMMA_P_INV(2.5,0.5) | 2.17573009555
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `GAMMA_Q_INV`

- **In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

- **Call:** `=SPECIAL.GAMMA_Q_INV(a, q)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or typed value) | none | finite shape | finite shape > 0. |
| `q` | number (cell or typed value) | none | finite probability | finite probability in [0, 1]; zero gives no value. |

- **Result:** one number in the cell, no unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.
- **Errors:** `a` or `q` is not valid (invalid input). `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge (no convergence). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.GAMMA_Q_INV(2.5,0.5) | 2.17573009555
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `DIGAMMA`

- **In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

- **Call:** `=SPECIAL.DIGAMMA(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real coordinate | finite real coordinate excluding zero and negative integers. |

- **Result:** one number in the cell, no unit. The value of digamma at `x`.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.DIGAMMA(2.5) | 0.703156640645
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `TRIGAMMA`

- **In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

- **Call:** `=SPECIAL.TRIGAMMA(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real coordinate | finite real coordinate excluding zero and negative integers. |

- **Result:** one number in the cell, no unit. The value of trigamma at `x`. It is positive for `x > 0`.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.TRIGAMMA(2.5) | 0.4903577561
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `POLYGAMMA`

- **In plain words:** Gives the `n`-th derivative of digamma at `x`. Order 0 is digamma and order 1 is trigamma.

- **Call:** `=SPECIAL.POLYGAMMA(n, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | whole order | whole order in [0, 64]. |
| `x` | number (cell or typed value) | none | finite coordinate; x | finite coordinate; x > 0 for n >= 2; no poles. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.POLYGAMMA(2,3.5) | -0.108204051642
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `HURWITZ_ZETA`

- **In plain words:** Gives the Hurwitz zeta function: the sum of 1 / (k + q) to the power `s`, for k from 0 up.

- **Call:** `=SPECIAL.HURWITZ_ZETA(s, q)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number (cell or typed value) | none | finite exponent | finite exponent > 1. |
| `q` | number (cell or typed value) | none | finite shift | finite shift > 0. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.HURWITZ_ZETA(2,1.5) | 0.934802200545
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `ZETA`

- **In plain words:** Gives the Riemann zeta function at `s`.

- **Call:** `=SPECIAL.ZETA(s)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number (cell or typed value) | none | finite real exponent | finite real exponent; one is a pole. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.ZETA(3) | 1.20205690316
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `ZETAC`

- **In plain words:** Gives zeta(s) minus 1. Use it for large `s`, where zeta is close to 1.

- **Call:** `=SPECIAL.ZETAC(s)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number (cell or typed value) | none | finite real exponent | finite real exponent; one is a pole. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.ZETAC(3) | 0.20205690316
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `DILOG`

- **In plain words:** Gives the dilogarithm (Spence function) at `x`.

- **Call:** `=SPECIAL.DILOG(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite coordinate | finite coordinate <= 1. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.DILOG(0.5) | 0.582240526465
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `DIRICHLET_ETA`

- **In plain words:** Gives the Dirichlet eta function at `s`, the alternating form of zeta.

- **Call:** `=SPECIAL.DIRICHLET_ETA(s)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number (cell or typed value) | none | finite real exponent | finite real exponent. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). Excel shows `#NUM!` for an invalid input, a pole or a result that is too large, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.DIRICHLET_ETA(2) | 0.822467033424
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `STRUVE_H0`

- **In plain words:** Gives the Struve function H0 at `x`, an odd function that appears with Bessel functions.

- **Call:** `=SPECIAL.STRUVE_H0(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite coordinate | finite real number. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN or infinite (invalid input). Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.STRUVE_H0(1.5) | 0.736723465604
```

- **Method:** It uses power series and, for large `x` in H, asymptotic expansions, calculated by the same Rust core for every language.

### `STRUVE_H1`

- **In plain words:** Gives the Struve function H1 at `x`, an even function.

- **Call:** `=SPECIAL.STRUVE_H1(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite coordinate | finite real number. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN or infinite (invalid input). Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.STRUVE_H1(1.5) | 0.410288475969
```

- **Method:** It uses power series and, for large `x` in H, asymptotic expansions, calculated by the same Rust core for every language.

### `STRUVE_L0`

- **In plain words:** Gives the modified Struve function L0 at `x`, an odd function.

- **Call:** `=SPECIAL.STRUVE_L0(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite coordinate | finite real number. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN or infinite (invalid input). The result of L grows fast: it is too large to store for `|x|` above about 713 (no value). Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.STRUVE_L0(1.5) | 1.21616251072
```

- **Method:** It uses power series and, for large `x` in H, asymptotic expansions, calculated by the same Rust core for every language.

### `STRUVE_L1`

- **In plain words:** Gives the modified Struve function L1 at `x`, an even function.

- **Call:** `=SPECIAL.STRUVE_L1(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite coordinate | finite real number. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is NaN or infinite (invalid input). The result of L grows fast: it is too large to store for `|x|` above about 713 (no value). Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.STRUVE_L1(1.5) | 0.553856908447
```

- **Method:** It uses power series and, for large `x` in H, asymptotic expansions, calculated by the same Rust core for every language.

<<<<<<< HEAD
### `BESSEL_J_NU`

- **In plain words:** Gives the Bessel function J of the first kind at real order `nu` and `x`.
=======
### `AIRY_AI`

- **In plain words:** Gives the Airy function Ai(x).

- **Call:** `=SPECIAL.AIRY_AI(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number. Large positive x gives a result that underflows to 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_AI(1.5) | 0.0717494970081
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY_AIP`

- **In plain words:** Gives the derivative Ai'(x) of the Airy function.

- **Call:** `=SPECIAL.AIRY_AIP(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_AIP(1.5) | -0.0973820128423
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY_BI`

- **In plain words:** Gives the Airy function Bi(x).

- **Call:** `=SPECIAL.AIRY_BI(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number. Large positive x can overflow | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_BI(1.5) | 1.87894150375
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY_BIP`

- **In plain words:** Gives the derivative Bi'(x) of the Airy function.

- **Call:** `=SPECIAL.AIRY_BIP(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number. Large positive x can overflow | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_BIP(1.5) | 1.88621225485
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY_AIE`

- **In plain words:** Gives the scaled Airy function exp(2/3 x^(3/2)) Ai(x).

- **Call:** `=SPECIAL.AIRY_AIE(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number >= 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_AIE(1.5) | 0.244184897671
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY_AIPE`

- **In plain words:** Gives the scaled derivative of the Airy function Ai.

- **Call:** `=SPECIAL.AIRY_AIPE(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number >= 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_AIPE(1.5) | -0.331419979686
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY_BIE`

- **In plain words:** Gives the scaled Airy function exp(-2/3 x^(3/2)) Bi(x).

- **Call:** `=SPECIAL.AIRY_BIE(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number >= 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_BIE(1.5) | 0.552094372286
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY_BIPE`

- **In plain words:** Gives the scaled derivative of the Airy function Bi.

- **Call:** `=SPECIAL.AIRY_BIPE(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number >= 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_BIPE(1.5) | 0.554230756392
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_J0`

- **In plain words:** Gives the Bessel function J0 of the first kind.

- **Call:** `=SPECIAL.BESSEL_J0(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_J0(1.5) | 0.511827671736
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_J1`

- **In plain words:** Gives the Bessel function J1 of the first kind.

- **Call:** `=SPECIAL.BESSEL_J1(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_J1(1.5) | 0.55793650791
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_Y0`

- **In plain words:** Gives the Bessel function Y0 of the second kind.

- **Call:** `=SPECIAL.BESSEL_Y0(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number > 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_Y0(1.5) | 0.382448923798
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_Y1`

- **In plain words:** Gives the Bessel function Y1 of the second kind.

- **Call:** `=SPECIAL.BESSEL_Y1(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number > 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_Y1(1.5) | -0.412308626974
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_I0`

- **In plain words:** Gives the modified Bessel function I0.

- **Call:** `=SPECIAL.BESSEL_I0(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number. Large |x| can overflow | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_I0(1.5) | 1.64672318977
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_I1`

- **In plain words:** Gives the modified Bessel function I1.

- **Call:** `=SPECIAL.BESSEL_I1(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number. Large |x| can overflow | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_I1(1.5) | 0.981666428578
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_I0E`

- **In plain words:** Gives the scaled modified Bessel function exp(-|x|) I0(x).

- **Call:** `=SPECIAL.BESSEL_I0E(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_I0E(1.5) | 0.367433609054
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_I1E`

- **In plain words:** Gives the scaled modified Bessel function exp(-|x|) I1(x).

- **Call:** `=SPECIAL.BESSEL_I1E(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_I1E(1.5) | 0.219039387421
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_K0`

- **In plain words:** Gives the modified Bessel function K0.

- **Call:** `=SPECIAL.BESSEL_K0(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number > 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_K0(1.5) | 0.213805562648
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_K1`

- **In plain words:** Gives the modified Bessel function K1.

- **Call:** `=SPECIAL.BESSEL_K1(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number > 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_K1(1.5) | 0.277387800457
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_K0E`

- **In plain words:** Gives the scaled modified Bessel function exp(x) K0(x).

- **Call:** `=SPECIAL.BESSEL_K0E(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number > 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_K0E(1.5) | 0.958210053295
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_K1E`

- **In plain words:** Gives the scaled modified Bessel function exp(x) K1(x).

- **Call:** `=SPECIAL.BESSEL_K1E(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number > 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_K1E(1.5) | 1.24316587355
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_JN`

- **In plain words:** Gives the Bessel function Jn of the first kind and integer order n.

- **Call:** `=SPECIAL.BESSEL_JN(n, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | whole-number order | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_JN(2, 1.5) | 0.232087672144
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_YN`

- **In plain words:** Gives the Bessel function Yn of the second kind and integer order n.

- **Call:** `=SPECIAL.BESSEL_YN(n, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | whole-number order | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number > 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_YN(2, 1.5) | -0.932193759763
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_IN`

- **In plain words:** Gives the modified Bessel function In of integer order n.

- **Call:** `=SPECIAL.BESSEL_IN(n, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | whole-number order | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_IN(2, 1.5) | 0.337834618336
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_INE`

- **In plain words:** Gives the scaled modified Bessel function exp(-|x|) In(x).

- **Call:** `=SPECIAL.BESSEL_INE(n, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | whole-number order | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_INE(2, 1.5) | 0.0753810924929
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_KN`

- **In plain words:** Gives the modified Bessel function Kn of integer order n.

- **Call:** `=SPECIAL.BESSEL_KN(n, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | whole-number order | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number > 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_KN(2, 1.5) | 0.583655963257
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_KNE`

- **In plain words:** Gives the scaled modified Bessel function exp(x) Kn(x).

- **Call:** `=SPECIAL.BESSEL_KNE(n, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | whole-number order | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number > 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_KNE(2, 1.5) | 2.61576455136
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `SPHERICAL_BESSEL_J`

- **In plain words:** Gives the spherical Bessel function j_n of the first kind.

- **Call:** `=SPECIAL.SPHERICAL_BESSEL_J(n, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | whole-number order, 0 or more | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.SPHERICAL_BESSEL_J(2, 1.5) | 0.127349283688
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `SPHERICAL_BESSEL_Y`

- **In plain words:** Gives the spherical Bessel function y_n of the second kind.

- **Call:** `=SPECIAL.SPHERICAL_BESSEL_Y(n, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | whole-number order, 0 or more | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number > 0 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.SPHERICAL_BESSEL_Y(2, 1.5) | -1.34571269362
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY`

- **In plain words:** Gives the Airy values Ai(x), Ai'(x), Bi(x) and Bi'(x) in one row.

- **Call:** `=SPECIAL.AIRY(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY(1) | 0.135292416313 | -0.159147441297 | 1.20742359495 | 0.932435933393
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY_SCALED`

- **In plain words:** Gives the scaled Airy values of Ai, Ai', Bi and Bi' in one row.

- **Call:** `=SPECIAL.AIRY_SCALED(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number >= 0 | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_SCALED(1.5) | 0.244184897671 | -0.331419979686 | 0.552094372286 | 0.554230756392
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_J_FILL`

- **In plain words:** Gives the Bessel functions J0 to J(len-1) at one point, in one row.

- **Call:** `=SPECIAL.BESSEL_J_FILL(x, len)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |
| `len` | number (cell or typed value) | none | whole number of orders, 0 to 10000000 | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_J_FILL(1.5, 3) | 0.511827671736 | 0.55793650791 | 0.232087672144
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_Y_FILL`

- **In plain words:** Gives the Bessel functions Y0 to Y(len-1) at one point, in one row.

- **Call:** `=SPECIAL.BESSEL_Y_FILL(x, len)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number. It must be > 0 | see the meaning. |
| `len` | number (cell or typed value) | none | whole number of orders, 0 to 10000000 | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_Y_FILL(1.5, 3) | 0.382448923798 | -0.412308626974 | -0.932193759763
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_I_FILL`

- **In plain words:** Gives the modified Bessel functions I0 to I(len-1) at one point, in one row.

- **Call:** `=SPECIAL.BESSEL_I_FILL(x, len)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |
| `len` | number (cell or typed value) | none | whole number of orders, 0 to 10000000 | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_I_FILL(1.5, 3) | 1.64672318977 | 0.981666428578 | 0.337834618336
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_IE_FILL`

- **In plain words:** Gives the scaled modified Bessel functions exp(-|x|) I0 to I(len-1) at one point, in one row.

- **Call:** `=SPECIAL.BESSEL_IE_FILL(x, len)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number | see the meaning. |
| `len` | number (cell or typed value) | none | whole number of orders, 0 to 10000000 | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_IE_FILL(1.5, 3) | 0.367433609054 | 0.219039387421 | 0.0753810924929
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_K_FILL`

- **In plain words:** Gives the modified Bessel functions K0 to K(len-1) at one point, in one row.

- **Call:** `=SPECIAL.BESSEL_K_FILL(x, len)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number. It must be > 0 | see the meaning. |
| `len` | number (cell or typed value) | none | whole number of orders, 0 to 10000000 | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_K_FILL(1.5, 3) | 0.213805562648 | 0.277387800457 | 0.583655963257
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_KE_FILL`

- **In plain words:** Gives the scaled modified Bessel functions exp(x) K0 to K(len-1) at one point, in one row.

- **Call:** `=SPECIAL.BESSEL_KE_FILL(x, len)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | finite real number. It must be > 0 | see the meaning. |
| `len` | number (cell or typed value) | none | whole number of orders, 0 to 10000000 | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_KE_FILL(1.5, 3) | 0.958210053295 | 1.24316587355 | 2.61576455136
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY_AI_ZEROS`

- **In plain words:** Gives the first zeros of the Airy function Ai, nearest to 0 first, in one row.

- **Call:** `=SPECIAL.AIRY_AI_ZEROS(len)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `len` | number (cell or typed value) | none | whole number of zeros, 1 or more | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_AI_ZEROS(3) | -2.33810741046 | -4.08794944413 | -5.5205598281
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY_AIP_ZEROS`

- **In plain words:** Gives the first zeros of the Airy function Ai', nearest to 0 first, in one row.

- **Call:** `=SPECIAL.AIRY_AIP_ZEROS(len)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `len` | number (cell or typed value) | none | whole number of zeros, 1 or more | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_AIP_ZEROS(3) | -1.01879297165 | -3.24819758218 | -4.82009921118
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY_BI_ZEROS`

- **In plain words:** Gives the first zeros of the Airy function Bi, nearest to 0 first, in one row.

- **Call:** `=SPECIAL.AIRY_BI_ZEROS(len)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `len` | number (cell or typed value) | none | whole number of zeros, 1 or more | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_BI_ZEROS(3) | -1.17371322271 | -3.27109330284 | -4.83073784166
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `AIRY_BIP_ZEROS`

- **In plain words:** Gives the first zeros of the Airy function Bi', nearest to 0 first, in one row.

- **Call:** `=SPECIAL.AIRY_BIP_ZEROS(len)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `len` | number (cell or typed value) | none | whole number of zeros, 1 or more | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.AIRY_BIP_ZEROS(3) | -2.29443968261 | -4.07315508907 | -5.51239572966
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_J_NU`

- **In plain words:** Gives the Bessel function J of real order nu.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563

- **Call:** `=SPECIAL.BESSEL_J_NU(nu, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
<<<<<<< HEAD
| `nu` | number (cell or typed value) | none | real order, |nu| at most 200 | real number with |nu| <= 200. |
| `x` | number (cell or typed value) | none | dimensionless coordinate from 0 to 100000 | real number from 0 to 100000. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is outside its limits (invalid input), or the case is not supported (no value). Excel shows `#NUM!`. Hover over the cell to read the cause.
=======
| `nu` | number (cell or typed value) | none | finite real order, -200 to 200 | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number, 0 to 100000. A region where the series loses digits gives an error | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
- **Example:**

<!-- function example -->
```text
<<<<<<< HEAD
=SPECIAL.BESSEL_J_NU(0.5,2) | 0.513016136562
```

- **Method:** It is the same Rust core as every other language, through the WebAssembly module.

### `BESSEL_Y_NU`

- **In plain words:** Gives the Bessel function Y of the second kind at real order `nu` and `x`.
=======
=SPECIAL.BESSEL_J_NU(0.5, 1.5) | 0.649838074754
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_Y_NU`

- **In plain words:** Gives the Bessel function Y of real order nu.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563

- **Call:** `=SPECIAL.BESSEL_Y_NU(nu, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
<<<<<<< HEAD
| `nu` | number (cell or typed value) | none | real order, |nu| at most 200 | real number with |nu| <= 200. |
| `x` | number (cell or typed value) | none | dimensionless coordinate from 0 to 100000 | real number from 0 to 100000. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is outside its limits (invalid input), or the case is not supported (no value). Excel shows `#NUM!`. Hover over the cell to read the cause.
=======
| `nu` | number (cell or typed value) | none | finite real order, -200 to 200 | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number, 0 to 100000. A region where the series loses digits gives an error | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
- **Example:**

<!-- function example -->
```text
<<<<<<< HEAD
=SPECIAL.BESSEL_Y_NU(0.5,2) | 0.234785710406
```

- **Method:** It is the same Rust core as every other language, through the WebAssembly module.

### `BESSEL_I_NU`

- **In plain words:** Gives the modified Bessel function I at real order `nu` and `x`.
=======
=SPECIAL.BESSEL_Y_NU(0.5, 1.5) | -0.0460831658931
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_I_NU`

- **In plain words:** Gives the modified Bessel function I of real order nu.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563

- **Call:** `=SPECIAL.BESSEL_I_NU(nu, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
<<<<<<< HEAD
| `nu` | number (cell or typed value) | none | real order, |nu| at most 200 | real number with |nu| <= 200. |
| `x` | number (cell or typed value) | none | dimensionless coordinate from 0 to 100000 | real number from 0 to 100000. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is outside its limits (invalid input), or the case is not supported (no value). Excel shows `#NUM!`. Hover over the cell to read the cause.
=======
| `nu` | number (cell or typed value) | none | finite real order, -200 to 200 | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number, 0 to 100000. A region where the series loses digits gives an error | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
- **Example:**

<!-- function example -->
```text
<<<<<<< HEAD
=SPECIAL.BESSEL_I_NU(0.5,2) | 2.04623686309
```

- **Method:** It is the same Rust core as every other language, through the WebAssembly module.

### `BESSEL_K_NU`

- **In plain words:** Gives the modified Bessel function K at real order `nu` and `x`.
=======
=SPECIAL.BESSEL_I_NU(0.5, 1.5) | 1.3871617204
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_K_NU`

- **In plain words:** Gives the modified Bessel function K of real order nu.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563

- **Call:** `=SPECIAL.BESSEL_K_NU(nu, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
<<<<<<< HEAD
| `nu` | number (cell or typed value) | none | real order, |nu| at most 200 | real number with |nu| <= 200. |
| `x` | number (cell or typed value) | none | dimensionless coordinate from 0 to 100000 | real number from 0 to 100000. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is outside its limits (invalid input), or the case is not supported (no value). Excel shows `#NUM!`. Hover over the cell to read the cause.
=======
| `nu` | number (cell or typed value) | none | finite real order, -200 to 200 | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number, 0 to 100000. A region where the series loses digits gives an error | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
- **Example:**

<!-- function example -->
```text
<<<<<<< HEAD
=SPECIAL.BESSEL_K_NU(0.5,2) | 0.119937771968
```

- **Method:** It is the same Rust core as every other language, through the WebAssembly module.

### `BESSEL_I_NU_SCALED`

- **In plain words:** Gives `exp(-x)` times I at real order `nu` and `x`. It stays finite where I is too large.
=======
=SPECIAL.BESSEL_K_NU(0.5, 1.5) | 0.228335052228
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_I_NU_SCALED`

- **In plain words:** Gives the scaled modified Bessel function exp(-x) I of real order nu.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563

- **Call:** `=SPECIAL.BESSEL_I_NU_SCALED(nu, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
<<<<<<< HEAD
| `nu` | number (cell or typed value) | none | real order, |nu| at most 200 | real number with |nu| <= 200. |
| `x` | number (cell or typed value) | none | dimensionless coordinate from 0 to 100000 | real number from 0 to 100000. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is outside its limits (invalid input), or the case is not supported (no value). Excel shows `#NUM!`. Hover over the cell to read the cause.
=======
| `nu` | number (cell or typed value) | none | finite real order, -200 to 200 | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number, 0 to 100000. A region where the series loses digits gives an error | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
- **Example:**

<!-- function example -->
```text
<<<<<<< HEAD
=SPECIAL.BESSEL_I_NU_SCALED(0.5,2) | 0.276928045435
```

- **Method:** It is the same Rust core as every other language, through the WebAssembly module.

### `BESSEL_K_NU_SCALED`

- **In plain words:** Gives `exp(x)` times K at real order `nu` and `x`. It stays finite where K is too small.
=======
=SPECIAL.BESSEL_I_NU_SCALED(0.5, 1.5) | 0.309517616825
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_K_NU_SCALED`

- **In plain words:** Gives the scaled modified Bessel function exp(x) K of real order nu.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563

- **Call:** `=SPECIAL.BESSEL_K_NU_SCALED(nu, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
<<<<<<< HEAD
| `nu` | number (cell or typed value) | none | real order, |nu| at most 200 | real number with |nu| <= 200. |
| `x` | number (cell or typed value) | none | dimensionless coordinate from 0 to 100000 | real number from 0 to 100000. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is outside its limits (invalid input), or the case is not supported (no value). Excel shows `#NUM!`. Hover over the cell to read the cause.
=======
| `nu` | number (cell or typed value) | none | finite real order, -200 to 200 | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number, 0 to 100000. A region where the series loses digits gives an error | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
- **Example:**

<!-- function example -->
```text
<<<<<<< HEAD
=SPECIAL.BESSEL_K_NU_SCALED(0.5,2) | 0.886226925453
```

- **Method:** It is the same Rust core as every other language, through the WebAssembly module.

### `BESSEL_J_ZERO`

- **In plain words:** Gives the k-th positive zero of J of whole order `n`.
=======
=SPECIAL.BESSEL_K_NU_SCALED(0.5, 1.5) | 1.02332670795
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_JY_NU`

- **In plain words:** Gives the Bessel functions J and Y of real order nu in one row.

- **Call:** `=SPECIAL.BESSEL_JY_NU(nu, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | number (cell or typed value) | none | finite real order, -200 to 200 | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number, 0 to 100000. A region where the series loses digits gives an error | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_JY_NU(0.5, 1.5) | 0.649838074754 | -0.0460831658931
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_IK_NU`

- **In plain words:** Gives the modified Bessel functions I and K of real order nu in one row.

- **Call:** `=SPECIAL.BESSEL_IK_NU(nu, x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | number (cell or typed value) | none | finite real order, -200 to 200 | see the meaning. |
| `x` | number (cell or typed value) | none | finite real number, 0 to 100000. A region where the series loses digits gives an error | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_IK_NU(0.5, 1.5) | 1.3871617204 | 0.228335052228
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_J_ZERO`

- **In plain words:** Gives the k-th positive zero of the Bessel function J of whole order n.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563

- **Call:** `=SPECIAL.BESSEL_J_ZERO(n, k)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
<<<<<<< HEAD
| `n` | number (cell or typed value) | none | whole order from 0 to 100 | whole number from 0 to 100. |
| `k` | number (cell or typed value) | none | zero index from 1 to 1000 | whole number from 1 to 1000. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is outside its limits (invalid input), or the case is not supported (no value). Excel shows `#NUM!`. Hover over the cell to read the cause.
=======
| `n` | number (cell or typed value) | none | whole order, 0 to 100 | see the meaning. |
| `k` | number (cell or typed value) | none | whole index of the zero, 1 to 1000 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
- **Example:**

<!-- function example -->
```text
<<<<<<< HEAD
=SPECIAL.BESSEL_J_ZERO(0,1) | 2.4048255577
```

- **Method:** It is the same Rust core as every other language, through the WebAssembly module.

### `BESSEL_Y_ZERO`

- **In plain words:** Gives the k-th positive zero of Y of whole order `n`.
=======
=SPECIAL.BESSEL_J_ZERO(0, 1) | 2.4048255577
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_Y_ZERO`

- **In plain words:** Gives the k-th positive zero of the Bessel function Y of whole order n.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563

- **Call:** `=SPECIAL.BESSEL_Y_ZERO(n, k)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
<<<<<<< HEAD
| `n` | number (cell or typed value) | none | whole order from 0 to 100 | whole number from 0 to 100. |
| `k` | number (cell or typed value) | none | zero index from 1 to 1000 | whole number from 1 to 1000. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is outside its limits (invalid input), or the case is not supported (no value). Excel shows `#NUM!`. Hover over the cell to read the cause.
=======
| `n` | number (cell or typed value) | none | whole order, 0 to 100 | see the meaning. |
| `k` | number (cell or typed value) | none | whole index of the zero, 1 to 1000 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
- **Example:**

<!-- function example -->
```text
<<<<<<< HEAD
=SPECIAL.BESSEL_Y_ZERO(0,1) | 0.893576966279
```

- **Method:** It is the same Rust core as every other language, through the WebAssembly module.

### `BESSEL_J_PRIME_ZERO`

- **In plain words:** Gives the k-th positive zero of the derivative of J of whole order `n`.
=======
=SPECIAL.BESSEL_Y_ZERO(1, 2) | 5.42968104079
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_J_PRIME_ZERO`

- **In plain words:** Gives the k-th positive zero of the derivative of the Bessel function J of whole order n.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563

- **Call:** `=SPECIAL.BESSEL_J_PRIME_ZERO(n, k)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
<<<<<<< HEAD
| `n` | number (cell or typed value) | none | whole order from 0 to 100 | whole number from 0 to 100. |
| `k` | number (cell or typed value) | none | zero index from 1 to 1000 | whole number from 1 to 1000. |

- **Result:** one number in the cell, no unit. The value of the function, no unit.
- **Errors:** An input is outside its limits (invalid input), or the case is not supported (no value). Excel shows `#NUM!`. Hover over the cell to read the cause.
=======
| `n` | number (cell or typed value) | none | whole order, 0 to 100 | see the meaning. |
| `k` | number (cell or typed value) | none | whole index of the zero, 1 to 1000 | see the meaning. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
- **Example:**

<!-- function example -->
```text
<<<<<<< HEAD
=SPECIAL.BESSEL_J_PRIME_ZERO(1,1) | 1.84118378134
```

- **Method:** It is the same Rust core as every other language, through the WebAssembly module.
=======
=SPECIAL.BESSEL_J_PRIME_ZERO(1, 1) | 1.84118378134
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.

### `BESSEL_J_ZEROS`

- **In plain words:** Gives the first positive zeros of the Bessel function J of whole order n, in one row.

- **Call:** `=SPECIAL.BESSEL_J_ZEROS(n, len)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number (cell or typed value) | none | whole order, 0 to 100 | see the meaning. |
| `len` | number (cell or typed value) | none | whole number of zeros, 0 to 1000 | see the meaning. |

- **Result:** one row of numbers that spills into the cells to the right, no unit.
- **Errors:** An input is NaN, infinite or outside the limits of the table (invalid input), or the function has no value there (no value). Excel shows `#NUM!` for an invalid input or no value, and `#VALUE!` if the iteration limit is reached. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BESSEL_J_ZEROS(0, 3) | 2.4048255577 | 5.52007811029 | 8.65372791291
```

- **Method:** The same Rust core as for every language, called through the WebAssembly module.
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563

### `LOG1PEXP`

- **In plain words:** Computes ln(1 + e^x) without overflow.

- **Call:** `=SPECIAL.LOG1PEXP(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless real number | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LOG1PEXP(1) | 1.31326168752
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `LOG1MEXP`

- **In plain words:** Computes ln(1 - e^x) for x at most 0.

- **Call:** `=SPECIAL.LOG1MEXP(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless real number at most 0; 0 gives minus infinity | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** x is NaN or above 0 (invalid input). Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LOG1MEXP(-1) | -0.458675145387
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `LOGADDEXP`

- **In plain words:** Computes ln(e^a + e^b) without overflow.

- **Call:** `=SPECIAL.LOGADDEXP(a, b)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or typed value) | none | Dimensionless real number | real number. |
| `b` | number (cell or typed value) | none | Dimensionless real number | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LOGADDEXP(1000,1000) | 1000.69314718
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `LOGSUBEXP`

- **In plain words:** Computes ln(e^a - e^b) for a at least b.

- **Call:** `=SPECIAL.LOGSUBEXP(a, b)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number (cell or typed value) | none | Dimensionless real number, at least b | real number. |
| `b` | number (cell or typed value) | none | Dimensionless real number, at most a | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** a or b is NaN, a is below b, or both are plus infinity (invalid input). Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LOGSUBEXP(2,1) | 1.54132485461
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `LOGSUMEXP`

- **In plain words:** Computes ln of the sum of e^x over one range, without overflow.

- **Call:** `=SPECIAL.LOGSUMEXP(xs)`
- **Inputs:** a range for each argument. The cells must hold numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | one range of numbers | none | the values x | each cell a real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** A cell is not a number (`#VALUE!`). Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- range example -->
```text
=SPECIAL.LOGSUMEXP(A1:A3) with A1:A3 = 1000, 1000, 1000 | 1001.09861229
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `LOGSUMEXP_WEIGHTED`

- **In plain words:** Computes ln|s| and the sign of s for s = sum of w e^x, over two ranges of the same size; the result is one row with ln|s| and the sign.

- **Call:** `=SPECIAL.LOGSUMEXP_WEIGHTED(xs, weights)`
- **Inputs:** a range for each argument. The cells must hold numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | one range of numbers | none | the values x | each cell a real number. |
| `weights` | one range of numbers | none | the weights w, the same size as `xs` | each cell a real number. |

- **Result:** one row of two cells: ln|s| and the sign of s (1, -1, or 0 when s is 0). Excel fills two cells next to each other.
- **Errors:** The ranges differ in size, or a value is NaN (invalid input), or a cell is not a number (`#VALUE!`). Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- range example -->
```text
=SPECIAL.LOGSUMEXP_WEIGHTED(A1:A2, B1:B2) with A1:A2 = 0, 0 and B1:B2 = 1, -3 | 0.69314718056, -1
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `LOGIT`

- **In plain words:** Computes the log-odds ln(p / (1 - p)).

- **Call:** `=SPECIAL.LOGIT(p)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number (cell or typed value) | none | Dimensionless probability from 0 to 1 | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** p is NaN or outside 0 to 1 (invalid input). p = 0 gives minus infinity and p = 1 gives plus infinity. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LOGIT(0.25) | -1.09861228867
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `EXPIT`

- **In plain words:** Computes the logistic function 1 / (1 + e^-x).

- **Call:** `=SPECIAL.EXPIT(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless real number | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.EXPIT(1) | 0.73105857863
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `LOG_EXPIT`

- **In plain words:** Computes ln of the logistic function without overflow.

- **Call:** `=SPECIAL.LOG_EXPIT(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless real number | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LOG_EXPIT(-1000) | -1000
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `XLOGY`

- **In plain words:** Computes x ln y, and 0 when x is 0.

- **Call:** `=SPECIAL.XLOGY(x, y)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless real number | real number. |
| `y` | number (cell or typed value) | none | Dimensionless real number | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.XLOGY(2,3) | 2.19722457734
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `XLOG1PY`

- **In plain words:** Computes x ln(1 + y), and 0 when x is 0.

- **Call:** `=SPECIAL.XLOG1PY(x, y)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless real number | real number. |
| `y` | number (cell or typed value) | none | Dimensionless real number | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.XLOG1PY(2,0.5) | 0.810930216216
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `ENTR`

- **In plain words:** Computes the entropy term -x ln x; 0 at 0 and minus infinity below 0.

- **Call:** `=SPECIAL.ENTR(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless real number | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.ENTR(0.5) | 0.34657359028
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `REL_ENTR`

- **In plain words:** Computes the relative entropy term x ln(x / y).

- **Call:** `=SPECIAL.REL_ENTR(x, y)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless real number | real number. |
| `y` | number (cell or typed value) | none | Dimensionless real number | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.REL_ENTR(1,2) | -0.69314718056
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `SINC`

- **In plain words:** Computes sin(x) / x, with 1 at 0.

- **Call:** `=SPECIAL.SINC(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | radian | Angle in radian | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.SINC(1) | 0.841470984808
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `SINC_PI`

- **In plain words:** Computes sin(pi x) / (pi x), with 1 at 0.

- **Call:** `=SPECIAL.SINC_PI(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | half turn | Angle in half turns | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.SINC_PI(0.5) | 0.636619772368
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `COSM1`

- **In plain words:** Computes cos(x) - 1 without cancellation.

- **Call:** `=SPECIAL.COSM1(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | radian | Angle in radian | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.COSM1(0.001) | -4.99999958333e-7
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `EXPREL`

- **In plain words:** Computes (e^x - 1) / x, with 1 at 0.

- **Call:** `=SPECIAL.EXPREL(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless real number | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.EXPREL(0.001) | 1.00050016671
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `POWM1`

- **In plain words:** Computes x^y - 1 without cancellation.

- **Call:** `=SPECIAL.POWM1(x, y)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless base; below 0 needs a whole y | real number. |
| `y` | number (cell or typed value) | none | Dimensionless exponent | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** An input is NaN, or x is below 0 and y is not a whole number (invalid input). Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.POWM1(2,0.5) | 0.414213562373
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `SQRT1PM1`

- **In plain words:** Computes sqrt(1 + x) - 1 without cancellation.

- **Call:** `=SPECIAL.SQRT1PM1(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless real number, at least -1 | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** x is NaN or below -1 (invalid input). Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.SQRT1PM1(0.001) | 0.000499875062461
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `LOG1PMX`

- **In plain words:** Computes ln(1 + x) - x without cancellation.

- **Call:** `=SPECIAL.LOG1PMX(x)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless real number above -1 | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** x is NaN or at most -1 (invalid input). Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LOG1PMX(0.001) | -4.99666916467e-7
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `HYPOT3`

- **In plain words:** Computes sqrt(x² + y² + z²) without overflow or underflow.

- **Call:** `=SPECIAL.HYPOT3(x, y, z)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless real number | real number. |
| `y` | number (cell or typed value) | none | Dimensionless real number | real number. |
| `z` | number (cell or typed value) | none | Dimensionless real number | real number. |

- **Result:** one number in the cell, no unit.
- **Errors:** No input gives an error; NaN in gives NaN out. Excel shows `#NUM!` for an invalid input. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.HYPOT3(2,3,6) | 7
```

- **Method:** It uses a form without the loss of digits that the plain formula has, calculated by the same Rust core for every language.

### `CHI2_CDF`

- **In plain words:** Computes the chi-square probability P(X <= x).

- **Call:** `=SPECIAL.CHI2_CDF(x, k)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless chi-square value, at least 0 | finite number at least 0. |
| `k` | number (cell or typed value) | none | Dimensionless degrees of freedom above 0 | finite number above 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.CHI2_CDF(2,2) | 0.632120558829
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `CHI2_SF`

- **In plain words:** Computes the chi-square upper-tail probability P(X > x); a tiny tail keeps its digits.

- **Call:** `=SPECIAL.CHI2_SF(x, k)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | Dimensionless chi-square value, at least 0 | finite number at least 0. |
| `k` | number (cell or typed value) | none | Dimensionless degrees of freedom above 0 | finite number above 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.CHI2_SF(100,3) | 1.55415943139e-21
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `CHI_SQUARE_QUANTILE`

- **In plain words:** Computes the chi-square value x with P(X <= x) = p.

- **Call:** `=SPECIAL.CHI_SQUARE_QUANTILE(p, k)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number (cell or typed value) | none | Dimensionless probability in [0, 1] | finite number from 0 to 1. |
| `k` | number (cell or typed value) | none | Dimensionless degrees of freedom above 0 | finite number above 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.CHI_SQUARE_QUANTILE(0.95,9) | 16.9189776046
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `CHI_SQUARE_QUANTILE_UPPER`

- **In plain words:** Computes the chi-square value x with P(X > x) = q.

- **Call:** `=SPECIAL.CHI_SQUARE_QUANTILE_UPPER(q, k)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number (cell or typed value) | none | Dimensionless upper-tail probability in [0, 1] | finite number from 0 to 1. |
| `k` | number (cell or typed value) | none | Dimensionless degrees of freedom above 0 | finite number above 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.CHI_SQUARE_QUANTILE_UPPER(0.05,9) | 16.9189776046
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `GAMMA_DIST_CDF`

- **In plain words:** Computes the gamma distribution probability P(X <= x).

- **Call:** `=SPECIAL.GAMMA_DIST_CDF(x, shape, scale)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | unit of the variable | Value of the gamma variable, in the unit of scale | finite number at least 0. |
| `shape` | number (cell or typed value) | none | Dimensionless shape above 0 | finite number above 0. |
| `scale` | number (cell or typed value) | unit of the variable | Scale above 0, in the unit of x | finite number above 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.GAMMA_DIST_CDF(4,2,3) | 0.384940011063
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `GAMMA_DIST_SF`

- **In plain words:** Computes the gamma distribution upper-tail probability P(X > x).

- **Call:** `=SPECIAL.GAMMA_DIST_SF(x, shape, scale)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | unit of the variable | Value of the gamma variable, in the unit of scale | finite number at least 0. |
| `shape` | number (cell or typed value) | none | Dimensionless shape above 0 | finite number above 0. |
| `scale` | number (cell or typed value) | unit of the variable | Scale above 0, in the unit of x | finite number above 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.GAMMA_DIST_SF(4,2,3) | 0.615059988937
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `GAMMA_DIST_QUANTILE`

- **In plain words:** Computes the gamma distribution value x with P(X <= x) = p, in the unit of scale.

- **Call:** `=SPECIAL.GAMMA_DIST_QUANTILE(p, shape, scale)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number (cell or typed value) | none | Dimensionless probability in [0, 1] | finite number from 0 to 1. |
| `shape` | number (cell or typed value) | none | Dimensionless shape above 0 | finite number above 0. |
| `scale` | number (cell or typed value) | unit of the variable | Scale above 0, in the unit of x | finite number above 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.GAMMA_DIST_QUANTILE(0.3849400110633042,2,3) | 4
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `POISSON_CDF`

- **In plain words:** Computes the Poisson probability P(X <= k).

- **Call:** `=SPECIAL.POISSON_CDF(k, mean)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number (cell or typed value) | none | Dimensionless count, a whole number at least 0 | whole number at least 0. |
| `mean` | number (cell or typed value) | none | Dimensionless mean count at least 0 | finite number at least 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.POISSON_CDF(3,2.5) | 0.757576133133
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `POISSON_SF`

- **In plain words:** Computes the Poisson upper-tail probability P(X > k).

- **Call:** `=SPECIAL.POISSON_SF(k, mean)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number (cell or typed value) | none | Dimensionless count, a whole number at least 0 | whole number at least 0. |
| `mean` | number (cell or typed value) | none | Dimensionless mean count at least 0 | finite number at least 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.POISSON_SF(3,2.5) | 0.242423866867
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `STUDENT_T_SF`

- **In plain words:** Computes the Student t upper-tail probability P(T > t).

- **Call:** `=SPECIAL.STUDENT_T_SF(t, df)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number (cell or typed value) | none | Dimensionless Student t value | finite number. |
| `df` | number (cell or typed value) | none | Dimensionless degrees of freedom above 0 | finite number above 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.STUDENT_T_SF(1,5) | 0.181608733825
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `STUDENT_T_PPF`

- **In plain words:** Computes the Student t value t with P(T <= t) = p; p = 0 or 1 gives no value.

- **Call:** `=SPECIAL.STUDENT_T_PPF(p, df)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number (cell or typed value) | none | Dimensionless probability in [0, 1] | finite number from 0 to 1. |
| `df` | number (cell or typed value) | none | Dimensionless degrees of freedom above 0 | finite number above 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.STUDENT_T_PPF(0.975,326) | 1.96726752226
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `STUDENT_T_TWO_SIDED_QUANTILE`

- **In plain words:** Computes the two-sided Student t critical value for a confidence level.

- **Call:** `=SPECIAL.STUDENT_T_TWO_SIDED_QUANTILE(confidence, df)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `confidence` | number (cell or typed value) | none | Dimensionless confidence level in [0, 1] | finite number from 0 to 1; one gives no value. |
| `df` | number (cell or typed value) | none | Dimensionless degrees of freedom above 0 | finite number above 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.STUDENT_T_TWO_SIDED_QUANTILE(0.95,326) | 1.96726752226
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `F_QUANTILE`

- **In plain words:** Computes the F value x with P(F <= x) = p.

- **Call:** `=SPECIAL.F_QUANTILE(p, d1, d2)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number (cell or typed value) | none | Dimensionless probability in [0, 1] | finite number from 0 to 1. |
| `d1` | number (cell or typed value) | none | Dimensionless numerator degrees of freedom above 0 | finite number above 0. |
| `d2` | number (cell or typed value) | none | Dimensionless denominator degrees of freedom above 0 | finite number above 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.F_QUANTILE(0.95,2,12) | 3.88529383465
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `F_QUANTILE_UPPER`

- **In plain words:** Computes the F value x with P(F > x) = q.

- **Call:** `=SPECIAL.F_QUANTILE_UPPER(q, d1, d2)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number (cell or typed value) | none | Dimensionless upper-tail probability in [0, 1] | finite number from 0 to 1. |
| `d1` | number (cell or typed value) | none | Dimensionless numerator degrees of freedom above 0 | finite number above 0. |
| `d2` | number (cell or typed value) | none | Dimensionless denominator degrees of freedom above 0 | finite number above 0. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.F_QUANTILE_UPPER(0.05,2,12) | 3.88529383465
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `BINOMIAL_SF`

- **In plain words:** Computes the binomial upper-tail probability P(X > k) for n trials.

- **Call:** `=SPECIAL.BINOMIAL_SF(k, n, p)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number (cell or typed value) | none | Dimensionless count, a whole number at least 0 | whole number at least 0. |
| `n` | number (cell or typed value) | none | Dimensionless number of trials, a whole number at least 0 | whole number at least 0. |
| `p` | number (cell or typed value) | none | Dimensionless success probability in [0, 1] | finite number from 0 to 1. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.BINOMIAL_SF(7,10,0.5) | 0.0546875
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

### `NEG_BINOMIAL_CDF`

- **In plain words:** Computes the negative binomial probability P(X <= k): k failures before the r-th success.

- **Call:** `=SPECIAL.NEG_BINOMIAL_CDF(k, r, p)`
- **Inputs:** one number or one cell that holds a number for each argument. No range argument is accepted.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number (cell or typed value) | none | Dimensionless count, a whole number at least 0 | whole number at least 0. |
| `r` | number (cell or typed value) | none | Dimensionless number of successes above 0 | finite number above 0. |
| `p` | number (cell or typed value) | none | Dimensionless success probability in [0, 1] | finite number from 0 to 1. |

- **Result:** one number in the cell, no unit (the gamma quantile has the unit of `scale`).
- **Errors:** Excel shows `#NUM!` for an invalid input or when the result has no value. Hover over the cell to read the cause.
- **Example:**

<!-- function example -->
```text
=SPECIAL.NEG_BINOMIAL_CDF(2,3,0.5) | 0.5
```

- **Method:** It calls the same Rust core as every language, with the incomplete gamma or beta function.

## Fresnel, sine, cosine and exponential integrals

These functions use the same Rust core as the other languages, through the WebAssembly module. The plain call comes first: `=SPECIAL.FRESNEL_C(1)` gives 0.779893400377. All inputs are plain real numbers with no unit. The two pairs, `SPECIAL.FRESNEL` and `SPECIAL.SIN_COS_INTEGRAL`, return two cells in one row (S and C, or Si and Ci); select two cells and enter the formula, or let the sheet spill. The forms for measured arguments (`_U`) are not in the add-in for these functions yet.

### `FRESNEL_C`

- **In plain words:** Gives the cosine Fresnel integral, which describes the diffraction of light at an edge and the shape of a clothoid road curve.

- **Call:** `=SPECIAL.FRESNEL_C(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number |

- **Result:** one number in the cell, no unit. The value is C(x), the integral of cos(pi t^2/2) from 0 to x.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: odd; goes to 1/2. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.FRESNEL_C(1) | 0.779893400377
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `FRESNEL_S`

- **In plain words:** Gives the sine Fresnel integral, which describes the diffraction of light at an edge and the shape of a clothoid road curve.

- **Call:** `=SPECIAL.FRESNEL_S(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number |

- **Result:** one number in the cell, no unit. The value is S(x), the integral of sin(pi t^2/2) from 0 to x.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: odd; goes to 1/2. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.FRESNEL_S(1) | 0.43825914739
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `FRESNEL_F`

- **In plain words:** Gives the auxiliary function f of the Fresnel integrals. It is smooth for large x, where C and S lose digits.

- **Call:** `=SPECIAL.FRESNEL_F(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number >= 0. |

- **Result:** one number in the cell, no unit. The value is f(x) of DLMF 7.2.10.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: x >= 0. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.FRESNEL_F(1.5) | 0.203418431226
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `FRESNEL_G`

- **In plain words:** Gives the auxiliary function g of the Fresnel integrals. It is smooth for large x, where C and S lose digits.

- **Call:** `=SPECIAL.FRESNEL_G(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number >= 0. |

- **Result:** one number in the cell, no unit. The value is g(x) of DLMF 7.2.11.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: x >= 0. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.FRESNEL_G(1.5) | 0.0250097969428
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `SIN_INTEGRAL`

- **In plain words:** Gives the sine integral. It appears in signal processing (the Gibbs overshoot) and in antenna theory.

- **Call:** `=SPECIAL.SIN_INTEGRAL(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number |

- **Result:** one number in the cell, no unit. The value is Si(x), the integral of sin t / t from 0 to x.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: odd; goes to pi/2. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.SIN_INTEGRAL(1) | 0.946083070367
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `SIN_INTEGRAL_SI`

- **In plain words:** Gives Si(x) minus pi/2 without the loss of digits for large x.

- **Call:** `=SPECIAL.SIN_INTEGRAL_SI(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number |

- **Result:** one number in the cell, no unit. The value is si(x) = Si(x) - pi/2.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: none. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.SIN_INTEGRAL_SI(10) | 0.087551267424
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `COS_INTEGRAL`

- **In plain words:** Gives the cosine integral. It appears in signal processing and in antenna theory.

- **Call:** `=SPECIAL.COS_INTEGRAL(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number > 0. |

- **Result:** one number in the cell, no unit. The value is Ci(x).
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: x > 0. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.COS_INTEGRAL(1) | 0.337403922901
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `COS_INTEGRAL_CIN`

- **In plain words:** Gives the entire form of the cosine integral. It is defined at 0 and is even.

- **Call:** `=SPECIAL.COS_INTEGRAL_CIN(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number |

- **Result:** one number in the cell, no unit. The value is Cin(x).
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: even; Cin(0) = 0. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.COS_INTEGRAL_CIN(1) | 0.239811742001
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `SINH_INTEGRAL`

- **In plain words:** Gives the hyperbolic sine integral.

- **Call:** `=SPECIAL.SINH_INTEGRAL(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number |

- **Result:** one number in the cell, no unit. The value is Shi(x), the integral of sinh t / t from 0 to x.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: odd; no value past about 713. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.SINH_INTEGRAL(1) | 1.05725087538
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `COSH_INTEGRAL`

- **In plain words:** Gives the hyperbolic cosine integral.

- **Call:** `=SPECIAL.COSH_INTEGRAL(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number > 0. |

- **Result:** one number in the cell, no unit. The value is Chi(x).
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: x > 0; no value past about 713. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.COSH_INTEGRAL(1) | 0.83786694098
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `TRIG_INTEGRAL_F`

- **In plain words:** Gives the auxiliary function f. It is smooth for large x, where Si and Ci lose digits.

- **Call:** `=SPECIAL.TRIG_INTEGRAL_F(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number > 0. |

- **Result:** one number in the cell, no unit. The value is f(x) of DLMF 6.2.17.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: x > 0. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.TRIG_INTEGRAL_F(2) | 0.399020988594
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `TRIG_INTEGRAL_G`

- **In plain words:** Gives the auxiliary function g. It is smooth for large x, where Si and Ci lose digits.

- **Call:** `=SPECIAL.TRIG_INTEGRAL_G(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number > 0. |

- **Result:** one number in the cell, no unit. The value is g(x) of DLMF 6.2.18.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: x > 0. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.TRIG_INTEGRAL_G(2) | 0.144545303037
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `EXPINT_EIN`

- **In plain words:** Gives the entire exponential integral. It is defined at 0, where E1 has a pole.

- **Call:** `=SPECIAL.EXPINT_EIN(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number |

- **Result:** one number in the cell, no unit. The value is Ein(x), the integral of (1 - exp(-t))/t from 0 to x.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: no value below about -710. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.EXPINT_EIN(1) | 0.796599599297
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `EXPINT_EI`

- **In plain words:** Gives the exponential integral Ei. For negative x it equals minus E1 of -x.

- **Call:** `=SPECIAL.EXPINT_EI(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number |

- **Result:** one number in the cell, no unit. The value is Ei(x).
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: Ei(0) is minus infinity; no value above about 709.7. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.EXPINT_EI(1) | 1.89511781636
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `EXPINT_EI_SCALED`

- **In plain words:** Gives Ei scaled by exp(-x), which stays finite for large x.

- **Call:** `=SPECIAL.EXPINT_EI_SCALED(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number |

- **Result:** one number in the cell, no unit. The value is exp(-x) Ei(x).
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: the value at 0 is minus infinity. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.EXPINT_EI_SCALED(10) | 0.113147020473
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `LOG_INTEGRAL`

- **In plain words:** Gives the logarithmic integral. It approximates the number of primes below x.

- **Call:** `=SPECIAL.LOG_INTEGRAL(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number >= 0. |

- **Result:** one number in the cell, no unit. The value is li(x), the integral of 1/ln t from 0 to x.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: x >= 0; li(1) is minus infinity. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LOG_INTEGRAL(10) | 6.16559950479
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `LOG_INTEGRAL_OFFSET`

- **In plain words:** Gives the offset logarithmic integral, the usual form of the prime counting estimate.

- **Call:** `=SPECIAL.LOG_INTEGRAL_OFFSET(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number >= 2. |

- **Result:** one number in the cell, no unit. The value is li(x) - li(2).
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: x >= 2. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```text
=SPECIAL.LOG_INTEGRAL_OFFSET(100) | 29.080977804
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `FRESNEL`

- **In plain words:** Gives both Fresnel integrals at once, as a row of two cells.

- **Call:** `=SPECIAL.FRESNEL(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number |

- **Result:** one row of two numbers, no unit: S(x) in the first cell and C(x) in the second.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: finite x. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- pair example -->
```text
=SPECIAL.FRESNEL(2.5) | 0.61918175582 | 0.457413009642
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

### `SIN_COS_INTEGRAL`

- **In plain words:** Gives Si and Ci at once, as a row of two cells.

- **Call:** `=SPECIAL.SIN_COS_INTEGRAL(x)`
- **Inputs:** one number or one cell that holds a number. No range argument is accepted.
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number (cell or typed value) | none | real coordinate | finite real number > 0. |

- **Result:** one row of two numbers, no unit: Si(x) in the first cell and Ci(x) in the second.
- **Errors:** `x` is not finite or is outside the limits (invalid input); the limits are: x > 0. A result that is too large gives no value. Excel shows `#NUM!` for an invalid input or a result that is too large. Hover over the cell to read the cause. Correct the input to fit the limits.
- **Example:**

<!-- pair example -->
```text
=SPECIAL.SIN_COS_INTEGRAL(1) | 0.946083070367 | 0.337403922901
```

- **Method:** A power series for small `x` and fitted Chebyshev auxiliary functions for large `x`, calculated by the same Rust core for every language.

## Uncertainty

This section is for readers who have measured inputs. If you do not need it, skip it: the plain
formulas above do not change. Existing formulas keep the same name, the same arguments and the same results.

A `_U` function takes the same inputs in the same order, then one standard deviation for each input in the
same order. It returns one row of three cells: value, std_dev, note. The value has the same bits as the plain
result. The std_dev is the propagated standard deviation of the result (it has the unit of its input; for a
temperature it is a difference). An empty standard deviation cell counts as 0, an exact input. If all inputs
are exact, std_dev is 0.

The note cell is empty, or holds the text `near_limit` and the name of the input whose nominal value plus or
minus 2 standard deviations leaves its range. The result is complete; it is a warning, not a failure. When a
formula changes inside 2 standard deviations of the input and the output jumps, the output is unavailable:
the first two cells show `#N/A` and the note cell gives the reason. A negative, infinite or NaN standard
deviation gives the same error as a bad input (`#NUM!`), and the message names `std_dev`.

The same name cannot work for both forms, because a cell holds one number. That is why the uncertain form has
the suffix `_U`.

Plain and uncertain call, side by side:

```text
=SPECIAL.ERF(0.5)              | 0.520499877813
=SPECIAL.ERF_U(0.5, 0.01)      | value, std_dev, note in three cells
```

Enter the `_U` formula in one cell; Excel spills the three cells to the right. `GAMMA_SIGN` has no `_U` form,
because its result is an exact sign.

| Excel name | Arguments (inputs, then one standard deviation for each) | Plain section |
|---|---|---|
| `SPECIAL.ERF_U` | `x`, then `x_sd` | [`ERF`](#erf) |
| `SPECIAL.ERFC_U` | `x`, then `x_sd` | [`ERFC`](#erfc) |
| `SPECIAL.ERFCX_U` | `x`, then `x_sd` | [`ERFCX`](#erfcx) |
| `SPECIAL.DAWSON_U` | `x`, then `x_sd` | [`DAWSON`](#dawson) |
| `SPECIAL.ERFI_U` | `x`, then `x_sd` | [`ERFI`](#erfi) |
| `SPECIAL.LN_ERFC_U` | `x`, then `x_sd` | [`LN_ERFC`](#ln_erfc) |
| `SPECIAL.NORMAL_CDF_U` | `x`, then `x_sd` | [`NORMAL_CDF`](#normal_cdf) |
| `SPECIAL.LN_NORMAL_CDF_U` | `x`, then `x_sd` | [`LN_NORMAL_CDF`](#ln_normal_cdf) |
| `SPECIAL.ERF_INV_U` | `p`, then `p_sd` | [`ERF_INV`](#erf_inv) |
| `SPECIAL.ERFC_INV_U` | `q`, then `q_sd` | [`ERFC_INV`](#erfc_inv) |
| `SPECIAL.NORMAL_QUANTILE_U` | `p`, then `p_sd` | [`NORMAL_QUANTILE`](#normal_quantile) |
| `SPECIAL.NORMAL_QUANTILE_UPPER_U` | `q`, then `q_sd` | [`NORMAL_QUANTILE_UPPER`](#normal_quantile_upper) |
| `SPECIAL.LN_NORMAL_QUANTILE_U` | `ln_p`, then `ln_p_sd` | [`LN_NORMAL_QUANTILE`](#ln_normal_quantile) |
| `SPECIAL.GAMMA_U` | `x`, then `x_sd` | [`GAMMA`](#gamma) |
| `SPECIAL.LN_GAMMA_U` | `x`, then `x_sd` | [`LN_GAMMA`](#ln_gamma) |
| `SPECIAL.BETA_U` | `a, b`, then `a_sd, b_sd` | [`BETA`](#beta) |
| `SPECIAL.LN_BETA_U` | `a, b`, then `a_sd, b_sd` | [`LN_BETA`](#ln_beta) |
| `SPECIAL.GAMMA_RATIO_U` | `a, b`, then `a_sd, b_sd` | [`GAMMA_RATIO`](#gamma_ratio) |
| `SPECIAL.POCHHAMMER_U` | `x, n`, then `x_sd, n_sd` | [`POCHHAMMER`](#pochhammer) |
| `SPECIAL.BINOMIAL_U` | `n, k`, then `n_sd, k_sd` | [`BINOMIAL`](#binomial) |
| `SPECIAL.LN_BINOMIAL_U` | `n, k`, then `n_sd, k_sd` | [`LN_BINOMIAL`](#ln_binomial) |
| `SPECIAL.LN_POCHHAMMER_U` | `x, n`, then `x_sd, n_sd` | [`LN_POCHHAMMER`](#ln_pochhammer) |
| `SPECIAL.BETA_INC_U` | `a, b, x`, then `a_sd, b_sd, x_sd` | [`BETA_INC`](#beta_inc) |
| `SPECIAL.BETA_INC_C_U` | `a, b, x`, then `a_sd, b_sd, x_sd` | [`BETA_INC_C`](#beta_inc_c) |
| `SPECIAL.STUDENT_T_CDF_U` | `df, t`, then `df_sd, t_sd` | [`STUDENT_T_CDF`](#student_t_cdf) |
| `SPECIAL.F_CDF_U` | `d1, d2, x`, then `d1_sd, d2_sd, x_sd` | [`F_CDF`](#f_cdf) |
| `SPECIAL.F_SF_U` | `d1, d2, x`, then `d1_sd, d2_sd, x_sd` | [`F_SF`](#f_sf) |
| `SPECIAL.BINOMIAL_CDF_U` | `k, n, p`, then `k_sd, n_sd, p_sd` | [`BINOMIAL_CDF`](#binomial_cdf) |
| `SPECIAL.BETA_INC_INV_U` | `a, b, p`, then `a_sd, b_sd, p_sd` | [`BETA_INC_INV`](#beta_inc_inv) |
| `SPECIAL.EXPINT_EN_U` | `n, x`, then `n_sd, x_sd` | [`EXPINT_EN`](#expint_en) |
| `SPECIAL.EXPINT_E1_U` | `x`, then `x_sd` | [`EXPINT_E1`](#expint_e1) |
| `SPECIAL.GAMMA_P_U` | `a, x`, then `a_sd, x_sd` | [`GAMMA_P`](#gamma_p) |
| `SPECIAL.GAMMA_Q_U` | `a, x`, then `a_sd, x_sd` | [`GAMMA_Q`](#gamma_q) |
| `SPECIAL.GAMMA_P_INV_U` | `a, p`, then `a_sd, p_sd` | [`GAMMA_P_INV`](#gamma_p_inv) |
| `SPECIAL.GAMMA_Q_INV_U` | `a, q`, then `a_sd, q_sd` | [`GAMMA_Q_INV`](#gamma_q_inv) |
| `SPECIAL.DIGAMMA_U` | `x`, then `x_sd` | [`DIGAMMA`](#digamma) |
| `SPECIAL.TRIGAMMA_U` | `x`, then `x_sd` | [`TRIGAMMA`](#trigamma) |
| `SPECIAL.POLYGAMMA_U` | `n, x`, then `n_sd, x_sd` | [`POLYGAMMA`](#polygamma) |
| `SPECIAL.HURWITZ_ZETA_U` | `s, q`, then `s_sd, q_sd` | [`HURWITZ_ZETA`](#hurwitz_zeta) |
| `SPECIAL.ZETA_U` | `s`, then `s_sd` | [`ZETA`](#zeta) |
| `SPECIAL.ZETAC_U` | `s`, then `s_sd` | [`ZETAC`](#zetac) |
| `SPECIAL.DILOG_U` | `x`, then `x_sd` | [`DILOG`](#dilog) |
| `SPECIAL.DIRICHLET_ETA_U` | `s`, then `s_sd` | [`DIRICHLET_ETA`](#dirichlet_eta) |
| `SPECIAL.STRUVE_H0_U` | `x`, then `x_sd` | [`STRUVE_H0`](#struve_h0) |
| `SPECIAL.STRUVE_H1_U` | `x`, then `x_sd` | [`STRUVE_H1`](#struve_h1) |
| `SPECIAL.STRUVE_L0_U` | `x`, then `x_sd` | [`STRUVE_L0`](#struve_l0) |
| `SPECIAL.STRUVE_L1_U` | `x`, then `x_sd` | [`STRUVE_L1`](#struve_l1) |

The Airy, Bessel and spherical Bessel functions have no `_U` form: the C library has no measured form
for them. The add-in offers each of them in `double` precision only; there is no single-precision
function in Excel. A function that takes a callback cannot be an Excel function; none of these does.

## Errors

| Engine kind | Excel cell | Meaning |
| --- | --- | --- |
| `invalid_input` | `#NUM!` | An argument is outside its domain, nonfinite or an invalid integer order. |
| `no_value` | `#NUM!` | A pole, an unrepresentable result or an endpoint without a finite value. |
| `no_convergence` | `#VALUE!` | The iteration limit was reached. |
| `null_pointer`, `panic`, `unknown_error`, `bad_call` | `#VALUE!` | An engine or dispatch failure reported as `SpecialError`. |

The adapter passes the wrapper's full error message to `CustomFunctions.Error`; Excel can show it in
the cell's hover message. It includes the kind, status code, and available argument name and reason.
For example, `=SPECIAL.GAMMA(-3)` produces `#NUM!` with a pole explanation.
`#N/A` is available in the runtime's error factory but no current engine kind maps to it.
Exceptions other than `SpecialError` pass through the adapter; a raw WebAssembly trap is not converted
by this mapping. The adapter does not replace an error with a numeric result.

## Number types

Every argument and result is a `double` (a 64-bit floating point number). Whole-number arguments, such as an order `n`, are also Excel numbers. The XLL and the Office add-in use `double` only.

## Accuracy

The worksheet results have the same bits as the Rust `f64` results, because the add-in calls the same WebAssembly module. Excel shows fewer digits than it stores; the examples print 12 significant digits. The [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json) gives the largest error of each function against high-precision references.

Not in this language: call_array

The bulk call (`call_array`) is not in Excel yet.

## Release notes

Newest first.

- **Unreleased:** this page has a plain section for each function. The Excel add-ins are in the repository only, not in a store.
- **0.1.1 (2026-12-08):** the WebAssembly module and the JavaScript wrapper that the Office add-in uses were released with the C library.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.md).

## Help

To report a problem or ask a question, open an issue at [the issues page](https://github.com/ricemath/ricemath-special/issues).


## Technical notes

These notes are for maintainers.

### How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and `register.js`.
After Office readiness, registration fetches the adjacent `ricemath_special_wasm.wasm`, loads it with
`wasm/js/special.js`, calls `setEngine`, installs the Office error factory and associates every id.
A failed module fetch prevents association. The worksheet functions call the wrapper's `f64` methods;
the wrapper calls the Rust bits in `wasm/`, which dispatch to the core crate. TypeScript performs no
special-function calculation.

`excel/generated/functions.json` comes from the JSDoc in `excel/src/functions.ts`, via
`excel/tools/addin.mjs functions-json`. It supplies names, descriptions, parameters and result types.
The manifest connects that metadata and the runtime resources to namespace `SPECIAL`.
The build checks metadata and the manifest, emits JavaScript and copies the wrapper, module and page
while preserving their relative layout. It does not bundle Office.js or publish an add-in.

### Lint and tests

Install host tooling outside the repository (owner setup):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate adds that directory's `node_modules/.bin` to `PATH`; `RICEMATH_JS_TOOLS` can select another
host tool prefix. Node 22 with type stripping runs the erasable TypeScript tests without Excel.
No runtime npm dependency is installed by the gate.

Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps are:

- `Excel: functions.json matches the JSDoc`: checks generated metadata against source comments.
- `Excel: tsc --strict --noEmit`: checks the functions and Node test types.
- `Excel: eslint (typescript-eslint strict) and prettier --check`: checks source and test lint,
  exception syntax throughout `excel/`, and formatting throughout `excel/`.
- `Excel: manifest check`: checks local manifest resources, namespace and version.
- `Excel: custom functions under Node over the wasm module`: runs every `excel/tests/*.test.ts`,
  including fixture replay, dispatch and error mapping, build checks, and this document's example.
- `Excel: add-in build`: writes the offline build to `target/excel/dist`.

Unavailable host tools or a missing WebAssembly target produce explicit `SKIPPED:` lines.
The full successful gate ends with `GATE GREEN`. An ESLint exception must name the rule and reason:
`// eslint-disable-next-line <rule> -- <reason>`.

After the gate has built the module, run the documentation tests alone:

```sh
RICEMATH_SPECIAL_WASM="$PWD/target/wasm/ricemath_special_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`docs.test.ts` checks the output line by line, reports the differing line, compares the TypeScript block
with the example source, and requires a function table row for every id in `functions.json`.
It also checks the document sections and exercises a changed output line as a negative test.

`docs.test.ts` also replays every function example of this page through the add-in code and compares the printed value.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
