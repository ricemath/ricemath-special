# Excel Office.js add-in

The add-in exposes real special functions as Excel custom functions in the `SPECIAL` namespace.
It uses the Rust WebAssembly module through the JavaScript wrapper, with no runtime npm dependency.

## Status

Nothing is published: no AppSource listing and no npm release. The package is private.
The Office.js function, metadata, manifest, runtime and build rows are present; this document completes
the Office.js chain. The native Excel XLL chain follows as a separate binding.

## Functions

Use `=SPECIAL.<ID>(arguments)` in a cell. All inputs and outputs are dimensionless; convert physical
quantities before calling. Every numeric argument must be finite. Calculations use double precision
only (`f64`), including integer orders represented as Excel numbers. There is no `f32` worksheet API.
The table uses comma separators; use the formula separator required by your Excel locale.
Rust function names refer to the core crate's public API.

| Excel name | Arguments (dimensionless, finite) | Rust function |
| --- | --- | --- |
| `SPECIAL.ERF` | `x`: finite real number. | `erf` |
| `SPECIAL.ERFC` | `x`: finite real number. | `erfc` |
| `SPECIAL.ERFCX` | `x`: finite real number; negative inputs can overflow. | `erfcx` |
| `SPECIAL.DAWSON` | `x`: finite real number. | `dawson` |
| `SPECIAL.ERFI` | `x`: finite real number. | `erfi` |
| `SPECIAL.LN_ERFC` | `x`: finite real number; positive infinity gives no value. | `ln_erfc` |
| `SPECIAL.NORMAL_CDF` | `x`: finite real number. | `normal_cdf` |
| `SPECIAL.LN_NORMAL_CDF` | `x`: finite real number. | `ln_normal_cdf` |
| `SPECIAL.ERF_INV` | `p`: finite probability in [-1, 1]; endpoints give no value. | `erf_inv` |
| `SPECIAL.ERFC_INV` | `q`: finite probability in [0, 2]; endpoints give no value. | `erfc_inv` |
| `SPECIAL.NORMAL_QUANTILE` | `p`: finite probability in [0, 1]; endpoints give no value. | `normal_quantile` |
| `SPECIAL.NORMAL_QUANTILE_UPPER` | `q`: finite probability in [0, 1]; endpoints give no value. | `normal_quantile_upper` |
| `SPECIAL.LN_NORMAL_QUANTILE` | `ln_p`: finite natural log probability <= 0; zero gives no value. | `ln_normal_quantile` |
| `SPECIAL.GAMMA` | `x`: finite real number excluding zero and negative integers. | `gamma` |
| `SPECIAL.LN_GAMMA` | `x`: finite real number excluding zero and negative integers. | `ln_gamma` |
| `SPECIAL.GAMMA_SIGN` | `x`: finite real number excluding zero and negative integers. | `gamma_sign` |
| `SPECIAL.BETA` | `a`: finite shape > 0.; `b`: finite shape > 0. | `beta` |
| `SPECIAL.LN_BETA` | `a`: finite shape > 0.; `b`: finite shape > 0. | `ln_beta` |
| `SPECIAL.GAMMA_RATIO` | `a`: finite real number > 0.; `b`: finite real number > 0. | `gamma_ratio` |
| `SPECIAL.POCHHAMMER` | `x`: finite real number > 0.; `n`: finite real increment >= 0. | `pochhammer` |
| `SPECIAL.BINOMIAL` | `n`: finite real number > -1; n - k > -1.; `k`: finite real number > -1; n - k > -1. | `binomial` |
| `SPECIAL.LN_BINOMIAL` | `n`: finite real number > -1; n - k > -1.; `k`: finite real number > -1; n - k > -1. | `ln_binomial` |
| `SPECIAL.LN_POCHHAMMER` | `x`: finite real number > 0.; `n`: finite real increment >= 0. | `ln_pochhammer` |
| `SPECIAL.BETA_INC` | `a`: finite shape > 0.; `b`: finite shape > 0.; `x`: finite coordinate in [0, 1]. | `beta_inc` |
| `SPECIAL.BETA_INC_C` | `a`: finite shape > 0.; `b`: finite shape > 0.; `x`: finite coordinate in [0, 1]. | `beta_inc_c` |
| `SPECIAL.STUDENT_T_CDF` | `df`: finite degrees of freedom > 0.; `t`: finite real coordinate. | `student_t_cdf` |
| `SPECIAL.F_CDF` | `d1`: finite numerator degrees > 0.; `d2`: finite denominator degrees > 0.; `x`: finite coordinate >= 0. | `f_cdf` |
| `SPECIAL.F_SF` | `d1`: finite numerator degrees > 0.; `d2`: finite denominator degrees > 0.; `x`: finite coordinate >= 0. | `f_sf` |
| `SPECIAL.BINOMIAL_CDF` | `k`: finite whole threshold.; `n`: finite whole trial count >= 0.; `p`: finite probability in [0, 1]. | `binomial_cdf` |
| `SPECIAL.BETA_INC_INV` | `a`: finite shape > 0.; `b`: finite shape > 0.; `p`: finite probability in [0, 1]. | `beta_inc_inv` |
| `SPECIAL.EXPINT_EN` | `n`: whole order in [0, 1000].; `x`: finite coordinate >= 0; zero is a pole for n <= 1. | `expint_en` |
| `SPECIAL.EXPINT_E1` | `x`: finite coordinate >= 0; zero is a pole. | `expint_e1` |
| `SPECIAL.GAMMA_P` | `a`: finite shape > 0.; `x`: finite coordinate >= 0; negative zero is invalid. | `gamma_p` |
| `SPECIAL.GAMMA_Q` | `a`: finite shape > 0.; `x`: finite coordinate >= 0; negative zero is invalid. | `gamma_q` |
| `SPECIAL.GAMMA_P_INV` | `a`: finite shape > 0.; `p`: finite probability in [0, 1]; one gives no value. | `gamma_p_inv` |
| `SPECIAL.GAMMA_Q_INV` | `a`: finite shape > 0.; `q`: finite probability in [0, 1]; zero gives no value. | `gamma_q_inv` |
| `SPECIAL.DIGAMMA` | `x`: finite real coordinate excluding zero and negative integers. | `digamma` |
| `SPECIAL.TRIGAMMA` | `x`: finite real coordinate excluding zero and negative integers. | `trigamma` |
| `SPECIAL.POLYGAMMA` | `n`: whole order in [0, 64].; `x`: finite coordinate; x > 0 for n >= 2; no poles. | `polygamma` |
| `SPECIAL.HURWITZ_ZETA` | `s`: finite exponent > 1.; `q`: finite shift > 0. | `hurwitz_zeta` |
| `SPECIAL.ZETA` | `s`: finite real exponent; one is a pole. | `zeta` |
| `SPECIAL.ZETAC` | `s`: finite real exponent; one is a pole. | `zetac` |
| `SPECIAL.DILOG` | `x`: finite coordinate <= 1. | `dilog` |
| `SPECIAL.DIRICHLET_ETA` | `s`: finite real exponent. | `dirichlet_eta` |

Ranges describe accepted inputs; poles and results that cannot be represented can still return errors.
Inverse error and normal quantile endpoints have no finite result as indicated above.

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

## How it works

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

## Build and sideload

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

## Lint and tests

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

## Example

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
