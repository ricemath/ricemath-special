# @ricemath/special

Real special functions (gamma, beta, erf, Dawson, regularized incomplete gamma and beta, their
inverses and more) in f64 and f32, as a WebAssembly module of the Rust crate `ricemath-special`
with a small JavaScript wrapper. The wrapper computes nothing: every value comes from the module.

## Install

```sh
npm install @ricemath/special
```

Node 22 or later. The package has no dependencies.

## Example (Node)

```js
import { load, SpecialError } from '@ricemath/special';

const special = await load(); // loads the packaged .wasm file
console.log(special.version);
console.log(special.f64.gamma(0.5));
console.log(special.f32.erf(0.5));
try { special.f64.gamma(-3); } catch (error) {
  if (error instanceof SpecialError) console.log(error.kindName, error.code);
}
```

`load()` with no argument reads `ricemath_special_wasm.wasm` next to `special.js` (node:fs in
Node, `fetch` in a browser). `load(bytes)` and `load(module)` take module bytes or a compiled
`WebAssembly.Module` that you supply.

The functions, error codes and the module ABI are in
[docs/wasm.md](https://github.com/ricemath/ricemath-special-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE in the package.
