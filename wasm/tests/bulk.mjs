import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load } from '../js/special.js';

// Bulk call: node wasm/tests/bulk.mjs <module.wasm>
const bytes = await readFile(process.argv[2]);
const m = await load(bytes);
const bits = (v) => new BigUint64Array(new Float64Array([v]).buffer)[0];

// Given the reference rows with one bad row, the good rows equal the plain call and the bad row is marked.
const x = Float64Array.from([1, 2.5, NaN, 4]);
const { value, status } = m.f64.callArray('ln_gamma', x);
assert.ok(value instanceof Float64Array && status instanceof Int32Array);
assert.deepEqual(Array.from(status), [0, 0, 1, 0]);
assert.ok(Number.isNaN(value[2]));
for (const i of [0, 1, 3]) assert.equal(bits(value[i]), bits(m.f64.lnGamma(x[i])));

// Given a constant column, a column of length 1 is used for every row (as in Rust, C and Python).
const xs = Float64Array.from([0.5, 1, 2, 4]);
const two = m.f64.callArray('gamma_p', Float64Array.of(2.5), xs);
for (let i = 0; i < 4; i++) assert.equal(bits(two.value[i]), bits(m.f64.gammaP(2.5, xs[i])));
assert.deepEqual(Array.from(two.status), [0, 0, 0, 0]);

// The status codes are those of the bulk table: 0 value, 1 invalid input, 2 no value, 3 no convergence.
assert.equal(m.f64.callArray('gamma', Float64Array.of(0)).status[0], 2);
assert.equal(m.f64.callArray('gamma', Float64Array.of(NaN)).status[0], 1);

// Given a column of 1000 rows, the bulk call crosses the boundary one time, not 1000 times.
// Count every call of an export: load() reads the exports of the instance, so wrap them there.
const crossings = {};
const instantiate = WebAssembly.instantiate;
WebAssembly.instantiate = async (...a) => {
  const r = await instantiate(...a);
  const instance = r.instance ?? r;
  const wrapped = {};
  for (const [name, f] of Object.entries(instance.exports)) {
    wrapped[name] = typeof f === 'function'
      ? (...args) => { crossings[name] = (crossings[name] ?? 0) + 1; return f(...args); } : f;
  }
  const fake = { exports: wrapped };
  return r.instance ? { module: r.module, instance: fake } : fake;
};
const counted = await load(bytes);
WebAssembly.instantiate = instantiate;
const names = counted.functionNames.length; // setup calls are not counted below
for (const k of Object.keys(crossings)) delete crossings[k];
const column = Float64Array.from({ length: 1000 }, (_, i) => i * 0.01 - 2);
const big = counted.f64.callArray('erf', column);
assert.equal(big.value.length, 1000);
assert.ok(names > 0);
assert.equal(crossings.rm_special_wasm_call_bulk, 1);
assert.equal(crossings.rm_special_wasm_call, undefined);
assert.equal(crossings.rm_special_wasm_args, 1);

// A mistake in the call itself throws.
assert.throws(() => m.f64.callArray('no_such_function', x), /unknown function name/);
assert.throws(() => m.f64.callArray('gamma_p', Float64Array.of(1, 2, 3), Float64Array.of(1, 2)), /bad_call/);
console.log('bulk ok');
