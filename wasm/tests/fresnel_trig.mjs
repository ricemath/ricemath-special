// Replays tests/data/fresnel_trig and tests/data/ei (read in place) against the WebAssembly module,
// with the bounds of tests/fresnel_trig.rs and tests/expint_ei.rs, and tests invalid input.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/special.js';

const camel = (s) => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const rows = async (file) => (await readFile(new URL(`../../tests/data/${file}`, import.meta.url), 'utf8'))
  .split('\n').filter((l) => l && !l.startsWith('#') && !l.startsWith('function'));
const m = await wrapper.load(await readFile(process.argv[2]));
const f = m.f64;
let count = 0;
for (const line of await rows('fresnel_trig/fresnel_trig.tsv')) {
  const [name, xs, value, zero] = line.split('\t');
  const x = Number(xs);
  const slack = zero === 'z' ? 2e-16 : 0;
  if (value.includes(',')) {
    const want = value.split(',').map(Number);
    const got = name === 'fresnel' ? f.fresnel(x) : f.sinCosIntegral(x);
    got.forEach((g, i) => assert.ok(Math.abs(g - want[i]) <= 1e-15 * Math.abs(want[i]) + slack, line));
  } else {
    const want = Number(value);
    const floor = Math.abs(want) < 2.2250738585072014e-308 ? 1e-300 : 0;
    assert.ok(Math.abs(f[camel(name)](x) - want) <= 1e-15 * Math.abs(want) + slack + floor, line);
  }
  count++;
}
assert.ok(count >= 400, `${count} rows`);
for (const line of await rows('ei/ei.tsv')) {
  const [name, xs, error, o, , scale, k] = line.split('\t');
  const x = Number(xs);
  const fn = f[camel(name)];
  if (error === '-') {
    assert.ok(Math.abs(fn(x) - Number(o)) / Number(scale) <= Number(k) * 2 ** -52, line);
  } else if (error === '-inf') {
    assert.equal(fn(x), -Infinity, line);
  } else {
    assert.throws(() => fn(x), (e) => e instanceof wrapper.SpecialError, line);
  }
  count++;
}
// An invalid input is an error of the module and not a number.
for (const bad of [NaN, Infinity]) assert.throws(() => f.fresnelC(bad), wrapper.SpecialError);
assert.throws(() => f.cosIntegral(0), wrapper.SpecialError);
assert.throws(() => f.sinCosIntegral(-1), wrapper.SpecialError);
console.log(`fresnel, trig and Ei integrals: ${count} rows ok`);
