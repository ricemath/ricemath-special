// Real-order Bessel functions and Bessel zeros: replay of the common reference files of tests/data
// (read in place) with the tolerances of the Rust tests, and invalid input (a thrown SpecialError).
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, SpecialError } from '../js/special.js';

const rows = async (rel) => (await readFile(new URL(`../../${rel}`, import.meta.url), 'utf8'))
  .split('\n').filter((l) => l !== '' && !l.startsWith('#') && !l.startsWith('function\t'))
  .map((l) => l.split('\t'));
const num = (s) => { const v = Number(s); return s === '-' || Number.isNaN(v) ? undefined : v; };
const ulp = (x) => {
  const d = new DataView(new ArrayBuffer(8));
  d.setFloat64(0, Math.abs(x));
  const b = d.getBigUint64(0);
  d.setBigUint64(0, b + 1n);
  return d.getFloat64(0) - Math.abs(x);
};

try {
  const m = await load(await readFile(process.argv[2]));
  const f = m.f64;
  let checks = 0;
  const bad = [];

  for (const r of await rows('tests/data/bessel_real/ik.tsv')) {
    const nu = Number(r[1]); const x = Number(r[2]);
    const a = Math.abs(nu);
    const tol = a >= 1 && x >= 0.5 * a && x <= 2 * a ? 1e-13 : 5e-15;
    [f.besselINu, f.besselKNu, f.besselINuScaled, f.besselKNuScaled].forEach((g, k) => {
      const want = num(r[3 + k]);
      if (want === undefined) return;
      let got;
      try { got = g(nu, x); } catch { got = NaN; }
      checks++;
      if (!(Math.abs((got - want) / want) <= tol)) bad.push(`ik ${k} ${nu} ${x}: ${got} vs ${want}`);
    });
  }
  for (const r of await rows('tests/data/bessel_real/jy.tsv')) {
    const nu = Number(r[1]); const x = Number(r[2]);
    const d = Math.abs(nu - Math.round(nu));
    let tol = 2.2e-15;
    if (d < 1e-12) tol = 1e-14;
    else if (Math.abs(nu) >= 1 && x >= 0.5 * Math.abs(nu) && x <= 2 * Math.abs(nu)) tol = 1e-13;
    [f.besselJNu, f.besselYNu].forEach((g, k) => {
      const want = num(r[3 + k]);
      if (want === undefined) return;
      let got;
      try { got = g(nu, x); } catch (e) {
        // A documented refusal ("not supported") is allowed; any other failure is a difference.
        if (e instanceof SpecialError && /not supported/.test(e.message)) return;
        got = NaN;
      }
      checks++;
      if (!(Math.abs((got - want) / want) <= tol || Math.abs(got - want) <= 1e-15)) {
        bad.push(`jy ${k} ${nu} ${x}: ${got} vs ${want}`);
      }
    });
  }
  const zeros = { bessel_j_zero: f.besselJZero, bessel_j_zeros: f.besselJZero,
    bessel_y_zero: f.besselYZero, bessel_j_prime_zero: f.besselJPrimeZero };
  let zeroRows = 0;
  for (const r of await rows('tests/data/bessel_zeros/zeros.tsv')) {
    const want = Number(r[3]);
    const got = zeros[r[0]](Number(r[1]), Number(r[2]));
    zeroRows++;
    if (!(Math.abs(got - want) <= 4 * ulp(want))) bad.push(`${r[0]} ${r[1]} ${r[2]}: ${got} vs ${want}`);
  }
  assert.ok(zeroRows >= 2400, `zero rows ${zeroRows}`);
  assert.equal(bad.length, 0, `${bad.length} differences: ${bad.slice(0, 10).join('; ')}`);
  assert.ok(checks >= 1800, `checks ${checks}`);

  // Pairs and the list agree with the single functions.
  const [j, y] = f.call('bessel_jy_nu', [0.5, 2]);
  assert.equal(j, f.besselJNu(0.5, 2));
  assert.equal(y, f.besselYNu(0.5, 2));
  const [i, k] = f.call('bessel_ik_nu', [0.5, 2]);
  assert.equal(i, f.besselINu(0.5, 2));
  assert.equal(k, f.besselKNu(0.5, 2));
  const list = f.call('bessel_j_zeros', [2, 5]);
  assert.equal(list.length, 5);
  list.forEach((z, idx) => assert.equal(z, f.besselJZero(2, idx + 1)));

  // Invalid input: a SpecialError, never a trap.
  assert.throws(() => f.besselJNu(0.5, NaN), (e) => e instanceof SpecialError);
  assert.throws(() => f.besselKNu(0.5, -1), (e) => e instanceof SpecialError);
  assert.throws(() => f.besselYZero(0, 0), (e) => e instanceof SpecialError);
  assert.throws(() => f.besselJZero(0.5, 1), (e) => e instanceof SpecialError);
  assert.throws(() => f.call('bessel_j_zeros', [0, 1e9]), (e) => e instanceof SpecialError);
  console.log(`wasm bessel: ${checks} reference values, ${zeroRows} zeros, invalid input checked`);
} catch (error) {
  console.error(`wasm bessel failed: ${error.message}`);
  process.exitCode = 1;
}
