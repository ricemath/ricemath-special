// Replay of the airy and bessel reference data, one invalid input per kind, and the C header coverage.
// Usage: node wasm/tests/airy-bessel.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, SpecialError } from '../js/special.js';

const root = new URL('../../', import.meta.url);
const camel = (name) => name.split('_').map((w, i) => (i ? w[0].toUpperCase() + w.slice(1) : w)).join('');
// Header names with no wasm wrapper. Reason: the wasm function table (wasm/src/lib.rs) is a fixed macro list
// and the real-order and zero-by-index forms need their own argument shapes (real order, index pair);
// they belong to the row SPECIAL-BESSEL-REAL-ORDER-AND-ZEROS-C-BINDINGS, which adds the wrappers and
// removes these lines. Their reference rows are replayed in C (tests/data/bessel_real, tests/data/bessel_zeros).
const noWasmWrapper = new Set(['bessel_j_nu', 'bessel_y_nu', 'bessel_i_nu', 'bessel_k_nu', 'bessel_i_nu_scaled',
  'bessel_k_nu_scaled', 'bessel_jy_nu', 'bessel_ik_nu', 'bessel_j_zero', 'bessel_y_zero', 'bessel_j_prime_zero',
  'bessel_j_zeros']);
const headerNames = (header) => [...new Set([...header.matchAll(/^\s*int32_t rm_special_(\w+)\(/gm)]
  .map((m) => m[1]).filter((n) => /^(airy|bessel|spherical_bessel)/.test(n) && !/_(f32|ratio|i64)$/.test(n)
    && !noWasmWrapper.has(n)))];
const withOrder = /^(spherical_bessel_[jy]|bessel_(jn|yn|in|ine|kn|kne))$/;

/** Names of the header that the wrapper does not offer; the list of exceptions is empty. */
export function missingNames(header, members) {
  return headerNames(header).filter((n) => typeof members[camel(n)] !== 'function');
}

/** Call one reference row; `n` is the order, or the last index of a filled list. */
function evaluate(f, name, n, x) {
  if (name.endsWith('_zeros')) return f[camel(name)](x)[x - 1];
  if (name.endsWith('_fill')) return f[camel(name)](x, n + 1)[n];
  if (name === 'airy' || name === 'airy_scaled') return f[camel(name)](x)[0];
  if (withOrder.test(name)) return f[camel(name)](n, x);
  return f[camel(name)](x);
}

async function replay(m, file, precision) {
  const f = m[precision];
  const eps = precision === 'f64' ? 2 ** -52 : 2 ** -23;
  const text = await readFile(new URL(file, root), 'utf8');
  let checked = 0;
  let errors = 0;
  const names = new Set();
  const bad = [];
  for (const line of text.split('\n').filter((l) => l && !l.startsWith('#')).slice(1)) {
    const c = line.split('\t');
    const hasN = c.length === 8;
    const name = c[0];
    const error = c[hasN ? 3 : 2];
    const n = hasN ? Number(c[1]) : 0;
    const x = Number(c[hasN ? 2 : 1]);
    const [o, peer, scale, k] = c.slice(hasN ? 4 : 3).map(Number);
    names.add(name);
    if (error !== '-') {
      try {
        evaluate(f, name, n, x);
        bad.push(`${line}: no error`);
      } catch (e) {
        assert.ok(e instanceof SpecialError, line);
        const kind = error.startsWith('InvalidInput') ? 1 : 2;
        if (e.kind !== kind) bad.push(`${line}: kind ${e.kind}`);
      }
      errors++;
      continue;
    }
    const y = evaluate(f, name, n, x);
    const bound = k * eps * scale;
    const okO = Math.abs(y - o) <= bound;
    const okX = Number.isNaN(peer) || Math.abs(y - peer) <= Math.max(bound, 1e-8 * scale);
    if (!(okO && okX)) bad.push(`${line} -> ${y} (bound ${bound})`);
    checked++;
  }
  assert.deepEqual(bad.slice(0, 10), [], `${file} ${precision}: ${bad.length} bad rows`);
  assert.ok(checked > 150, `${file} ${precision}: ${checked} rows`);
  assert.ok(errors > 0, 'invalid rows present');
  return names;
}

/**
 * Replay of the real-order and zero data: the columns after the arguments are the references of the
 * outputs (a pair has two, a zero list is read at the last index). A "-" reference is outside the f64 range
 * and is not checked. A refused call (kind 2: not supported, or the result is not finite) is allowed for real order and is counted.
 */
async function replayReal(m, file, argCount, outputs) {
  const f = m.f64;
  const text = await readFile(new URL(file, root), 'utf8');
  const names = new Set();
  const bad = [];
  let checked = 0;
  let refused = 0;
  for (const line of text.split('\n').filter((l) => l && !l.startsWith('#')).slice(1)) {
    const c = line.split('\t');
    const name = c[0];
    const args = c.slice(1, 1 + argCount).map(Number);
    const want = c.slice(1 + argCount).map(Number);
    names.add(name);
    if (want.every(Number.isNaN)) continue;
    let got;
    try {
      got = f[camel(name)](...args);
    } catch (e) {
      assert.ok(e instanceof SpecialError && e.kind === 2, `${line}: ${e}`);
      refused++;
      continue;
    }
    if (name.endsWith('_zeros')) got = [got[args[1] - 1]];
    else if (!Array.isArray(got)) got = [got];
    const [nu, x] = args;
    const jy = file.includes('/jy.tsv');
    const whole = Math.abs(nu - Math.round(nu)) < 1e-12;
    const transition = Math.abs(nu) >= 1 && x >= 0.5 * Math.abs(nu) && x <= 2 * Math.abs(nu);
    const relative = jy && whole ? 1e-14 : transition ? 1e-13 : jy ? 2.2e-15 : 5e-15;
    outputs(name).forEach((at, i) => {
      if (Number.isNaN(want[at])) return;
      if (!(Math.abs(got[i] - want[at]) <= (file.includes('/zeros.tsv') ? 4 * Number.EPSILON * 2 ** Math.floor(Math.log2(want[at])) : relative * Math.abs(want[at])) + (jy ? 1e-15 : 0))) {
        bad.push(`${line} -> ${got[i]}`);
      }
    });
    checked++;
  }
  assert.deepEqual(bad.slice(0, 10), [], `${file}: ${bad.length} bad rows`);
  assert.ok(checked > 100, `${file}: ${checked} rows`);
  assert.ok(checked > refused / 4, `${file}: ${refused} refused of ${checked}`);
  return names;
}

try {
  const m = await load(await readFile(process.argv[2]));
  const seen = new Set();
  for (const [file, precision] of [['tests/data/airy/airy.tsv', 'f64'], ['tests/data/airy/airy_f32.tsv', 'f32'],
    ['tests/data/bessel/bessel.tsv', 'f64'], ['tests/data/bessel/bessel_f32.tsv', 'f32']]) {
    for (const name of await replay(m, file, precision)) seen.add(name);
  }
  // jy: columns j, y. ik: columns i, k, e^-x I, e^x K. zeros: the zero. Pairs return both values.
  const one = (at) => () => [at];
  for (const name of await replayReal(m, 'tests/data/bessel_real/jy.tsv', 2, (n) => (n === 'bessel_jy_nu' ? [0, 1]
    : n === 'bessel_j_nu' ? [0] : [1]))) seen.add(name);
  for (const name of await replayReal(m, 'tests/data/bessel_real/ik.tsv', 2, (n) => ({
    bessel_i_nu: [0], bessel_k_nu: [1], bessel_i_nu_scaled: [2], bessel_k_nu_scaled: [3], bessel_ik_nu: [0, 1],
  })[n])) seen.add(name);
  for (const name of await replayReal(m, 'tests/data/bessel_zeros/zeros.tsv', 2, one(0))) seen.add(name);
  const header = await readFile(new URL('capi/include/ricemath_special.h', root), 'utf8');
  const wanted = headerNames(header);
  assert.ok(wanted.length >= 40, 'header names read');
  assert.deepEqual(wanted.filter((n) => !seen.has(n)), [], 'every name has replayed rows');
  assert.deepEqual(missingNames(header, m.f64), [], 'coverage f64');
  assert.deepEqual(missingNames(header, m.f32), [], 'coverage f32');
  // A copy of the wrapper without one function must fail the coverage test and name the function.
  const { airyBi: _removed, ...without } = m.f64;
  assert.deepEqual(missingNames(header, without), ['airy_bi'], 'coverage names the missing function');
  // Invalid input: the error object of the folder, kind INVALID_INPUT.
  for (const [member, args] of [['besselJNu', [201, 1]], ['besselINu', [0, -1]], ['besselJZero', [0, 0]],
    ['airyAi', [NaN]], ['besselK0', [NaN]], ['sphericalBesselJ', [1.5, 1]],
    ['besselJFill', [1, -1]], ['besselJn', [0.5, 1]], ['airyAiZeros', [1.5]]]) {
    assert.throws(() => m.f64[member](...args), (e) => e instanceof SpecialError && e.kind === 1, member);
  }
  console.log(`airy-bessel: ${seen.size} names replayed, ${wanted.length} header names covered`);
} catch (error) {
  console.error(`airy-bessel failed: ${error.message}`);
  process.exitCode = 1;
}
