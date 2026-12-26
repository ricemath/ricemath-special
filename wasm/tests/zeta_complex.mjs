// Replays tests/data/zeta_complex (read in place) against the WebAssembly module with the bounds of
// tests/zeta_complex.rs, and tests invalid input.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/special.js';

const rows = async (file, name) => (await readFile(new URL(`../../tests/data/zeta_complex/${file}`, import.meta.url), 'utf8'))
  .split('\n').filter((l) => l && !l.startsWith('#') && !l.startsWith('function')).map((l) => l.split('\t'))
  .filter((x) => x[0] === name).map((x) => x.slice(1).map(Number));
const m = await wrapper.load(await readFile(process.argv[2]));
const f = m.f64;
const rel = (got, [, , , , re, im]) => Math.hypot(got[0] - re, got[1] - im) / Math.max(1, Math.hypot(re, im));
let count = 0;
const each = async (file, name, check) => {
  const list = await rows(file, name);
  assert.ok(list.length > 0, name);
  for (const r of list) { check(r); count++; }
};
const main = 'zeta_complex.tsv';
const chars = 'dirichlet_characters.tsv';
await each(main, 'zeta_complex', (r) => assert.ok(rel(f.zetaComplex(r[0], r[1]), r) <= 1e-9, `zeta ${r}`));
await each(main, 'hurwitz_zeta_complex', (r) => assert.ok(rel(f.hurwitzZetaComplex(r[0], r[1], r[2]), r) <= 1e-10, `hurwitz ${r}`));
await each(main, 'riemann_siegel_theta', (r) => assert.ok(Math.abs(f.riemannSiegelTheta(r[0]) - r[4]) / Math.max(1, Math.abs(r[4])) <= 1e-10, `theta ${r}`));
await each(main, 'hardy_z', (r) => assert.ok(Math.abs(f.hardyZ(r[0]) - r[4]) <= (r[0] < 1e4 ? 1e-9 : 5e-8), `Z ${r}`));
await each(main, 'gram_point', (r) => assert.ok(Math.abs(f.gramPoint(r[0]) - r[4]) < 1e-8, `gram ${r}`));
await each(main, 'zeta_zero', (r) => assert.ok(Math.abs(f.zetaZero(r[0]) - r[4]) < 1e-7, `zero ${r}`));
await each(main, 'stieltjes_gamma', (r) => assert.ok(Math.abs(f.stieltjesGamma(r[0]) - r[4]) <= 1e-15 * Math.max(1, Math.abs(r[4])), `gamma ${r}`));
await each(chars, 'dirichlet_value', (r) => {
  const v = f.dirichletValue(r[0], r[1], r[2]);
  assert.ok(Math.hypot(v[0] - r[4], v[1] - r[5]) < 1e-14, `chi ${r}`);
});
await each(chars, 'dirichlet_props', (r) => {
  const p = f.dirichletCharacter(r[0], r[1]);
  assert.deepEqual([p.order, p.conductor, p.isEven, p.isPrincipal], [r[2], r[3], r[4] > 0.5, r[5] > 0.5], `props ${r}`);
});
await each(main, 'dirichlet_l', (r) => assert.ok(rel(f.dirichletL(r[2], r[3], r[0], r[1]), r) < 1e-9, `L ${r}`));
assert.ok(count >= 800, `${count} rows`);
// The f32 form rounds the result.
assert.ok(Math.abs(m.f32.zetaComplex(2, 0)[0] - 1.644934) < 1e-5);
// An invalid input is an error of the module and not a number.
const bad = [() => f.zetaComplex(1, 0), () => f.zetaComplex(NaN, 0), () => f.zetaComplex(0.5, 10001),
  () => f.hurwitzZetaComplex(2, 0, 0), () => f.riemannSiegelTheta(1e6 + 1), () => f.hardyZ(Infinity),
  () => f.gramPoint(-2), () => f.zetaZero(0), () => f.zetaZero(1.5), () => f.stieltjesGamma(21),
  () => f.dirichletValue(8, 2, 1), () => f.dirichletL(-1, 0, 5, 2), () => f.dirichletL(1, 0, 5, 1)];
for (const fn of bad) assert.throws(fn, wrapper.SpecialError);
assert.throws(() => f.zetaComplex(1), wrapper.SpecialError);
console.log(`complex zeta and L-functions: ${count} rows ok`);
