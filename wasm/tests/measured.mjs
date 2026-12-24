// Measured-input checks: node wasm/tests/measured.mjs <module.wasm> (offline, well under 1 minute).
// Plain results are compared by bits. Measured results are compared with central differences of the
// plain call, so no reference value is typed by hand.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, SpecialError } from '../js/special.js';

const m = await load(await readFile(process.argv[2]));
const bits = (x) => new BigUint64Array(new Float64Array([x]).buffer)[0];
const f = m.f64;
const rec = (value, stdDev) => ({ value, stdDev });
const fails = (fn, test) => assert.throws(fn, (e) => e instanceof SpecialError && test(e));

// Plain compatibility and reference results.
for (const x of [0.3, 1.7, 4.5]) {
  assert.equal(typeof f.gamma(x), 'number');
  const r = f.gamma(rec(x, 0.01));
  assert.equal(bits(r.value), bits(f.gamma(x)), 'value bits match the plain result');
  assert.equal(r.gradient.length, 1);
  const h = 1e-6;
  const d = (f.gamma(x + h) - f.gamma(x - h)) / (2 * h);
  const tol = 1e-6 * Math.max(1, Math.abs(d));
  assert.ok(Math.abs(r.gradient[0] - d) < tol, 'gradient');
  assert.ok(Math.abs(r.stdDev - Math.abs(d) * 0.01) < tol, 'stdDev');
}
fails(() => f.gamma(), (e) => e.kind === 100);

// Mixed inputs in argument order, zero deviations and all-exact inputs.
const mixed = f.beta(rec(2.5, 0.1), 3.5);
assert.equal(bits(mixed.value), bits(f.beta(2.5, 3.5)));
assert.equal(mixed.gradient.length, 2);
assert.equal(f.beta(rec(2.5, 0), rec(3.5, 0)).stdDev, 0);
assert.equal(f.beta(2.5, rec(3.5, 0.1)).stdDev, f.beta(rec(3.5, 0.1), 2.5).stdDev, 'beta is symmetric');

// Failures: a bad deviation names std_dev; an Uncertain object is rejected; core failures keep their reason.
for (const bad of [-1, Infinity, NaN]) {
  fails(() => f.gamma(rec(1, bad)), (e) => e.field === 'std_dev');
}
fails(() => f.gamma({ value: 1, stdDev: 0.1, gradient: [1] }), (e) => /correlation/.test(e.reason));
fails(() => f.gamma(rec(-2, 0.1)), (e) => e.kind !== 0);
fails(() => f.gamma({ value: 1 }), (e) => e.field === 'value');
fails(() => f.binomialCdf(rec(3, 0.5), 10, 0.5), (e) => e.field === 'std_dev');

// Range warning: two deviations leave the range of p, reported through warnings and console.warn.
const seen = [];
const original = console.warn;
console.warn = (...a) => seen.push(a.join(' '));
const w = f.erfInv(rec(0.99, 0.01));
console.warn = original;
assert.deepEqual(w.warnings, [{ kind: 'near_limit', input: 'p' }]);
assert.equal(seen.length, 1);
assert.match(seen[0], /near_limit: p/);

// An exact leading order keeps the gradient in argument order.
const e = f.polygamma(1, rec(2, 0.1));
assert.equal(e.gradient.length, 2);
assert.equal(e.gradient[0], 0);
assert.equal(bits(e.value), bits(f.polygamma(1, 2)));
assert.equal(bits(m.f32.erf(rec(0.5, 0.1)).value), bits(m.f32.erf(0.5)));
console.log('measured: ok');

// Documentation: the plain call comes first; the measured section follows with its notices.
for (const file of ['../js/README.md', '../../docs/wasm.md']) {
  const doc = await readFile(new URL(file, import.meta.url), 'utf8');
  const at = doc.indexOf('## Measured inputs');
  assert.ok(at > 0, `${file} has the section`);
  assert.ok(!doc.slice(0, at).includes('stdDev'), `${file}: no uncertainty terms before the section`);
  const body = doc.slice(at);
  for (const need of ['does not change', 'independent of the others', 'gradient', 'special.f64.beta(2, 3)']) {
    assert.ok(body.includes(need), `${file} mentions ${need}`);
  }
}
console.log('measured docs: ok');
