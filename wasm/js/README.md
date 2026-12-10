# @ricemath/special

This package calculates real special functions: gamma, beta, error functions, Dawson, regularized incomplete gamma and beta, and their inverses.
It gives each function in `f64` and `f32`.
Every number comes from the packaged .wasm file, which is built from the Rust crate `ricemath-special`.
The JavaScript wrapper does no calculation.

## Install

```sh
npm install @ricemath/special
```

Use Node 22 or later. The package is an ES module only. The package has no dependencies.

## Example (Node)

```js
import { load, SpecialError } from '@ricemath/special';

const special = await load();
console.log(special.f64.gamma(4.5)); // 11.63172839656745
console.log(special.f64.erf(0.5)); // 0.5204998778130465
console.log(special.f32.gamma(4.5).toPrecision(9)); // 11.6317282
try {
  special.f64.gamma(-3);
} catch (error) {
  if (error instanceof SpecialError) console.log(error.kindName, error.code); // no_value 2
}
```

## Example (browser)

`load()` with no argument finds `ricemath_special_wasm.wasm` next to `special.js`.
In Node, it reads the file with `node:fs`.
In a browser, it uses `fetch`.
A bundler can move the .wasm file.
Then give the bytes to `load(bytes)`.
Or give a compiled `WebAssembly.Module` to `load(module)`.

```js
import { load } from '@ricemath/special';

const response = await fetch('/assets/ricemath_special_wasm.wasm');
const special = await load(await response.arrayBuffer());
console.log(special.f64.gamma(4.5));
```

## Functions

Both `special.f64` and `special.f32` have these members.

| Member | Result |
|---|---|
| `call(name, args)` | Float64Array of results, for a snake_case function name |
| `beta(a, b)` | Beta(a, b) |
| `betaInc(a, b, x)` | Regularized incomplete beta I_x(a, b) |
| `betaIncInv(a, b, p)` | x with I_x(a, b) = p |
| `dawson(x)` | Dawson integral |
| `digamma(x)` | Digamma(x) |
| `erf(x)`, `erfc(x)`, `erfcx(x)` | Error function, its complement, and exp(x²) erfc(x) |
| `erfInv(p)`, `erfcInv(q)` | Inverses of erf and erfc |
| `gamma(x)`, `lnGamma(x)`, `gammaSign(x)` | Gamma(x), ln absolute Gamma(x), and the sign of Gamma(x) |
| `gammaP(a, x)`, `gammaQ(a, x)` | Regularized incomplete gamma P and Q |
| `gammaPInv(a, p)`, `gammaQInv(a, q)` | Inverses of P and Q |
| `gammaRatio(a, b)` | Gamma(a) / Gamma(b) |
| `lnBeta(a, b)` | ln Beta(a, b) |
| `pochhammer(x, n)` | Rising factorial (x)_n |
| `trigamma(x)` | Trigamma(x) |

The package also exports `load`, `SpecialError`, `KIND` and `WASM_FILE`.
`special.version` is the version of the core crate.

## Errors

A module error throws `SpecialError`.
The error has these fields: `code`, `kind`, `kindName`, `position`, `field` and `reason`.
The code is `kind + 256 * (position + 1)` for a named argument, with a zero-based position.
Without a named argument, the code is the kind.
The kinds in `KIND` are `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NO_CONVERGENCE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100.
An unknown function name or a wrong argument count gives `BAD_CALL`.
A Rust panic traps as a `WebAssembly.RuntimeError`.

## Numbers and accuracy

All arguments and results are JavaScript numbers.
All values are dimensionless.
Every argument must be finite.
For `f32`, the module rounds each input to f32.
Each result is an f32 value widened to a JavaScript number.
Each module instance serves one thread.
The module gives the same bits as the native Rust build, for both `f64` and `f32`.
The repository test replays every fixture row against native Rust and compares the bits.

## Documentation

The module interface and the tests are in [docs/wasm.md](https://github.com/ricemath/ricemath-special/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE in the package.
