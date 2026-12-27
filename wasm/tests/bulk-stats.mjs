import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load } from '../js/special.js';

// Bulk statistics (the rows of BULK-4): node wasm/tests/bulk-stats.mjs <module.wasm>
// Each part is checked against a second pass over the stored results of the plain call.
const m = await load(await readFile(process.argv[2]));
const close = (a, b, tol = 1e-12) => assert.ok(Math.abs(a - b) <= tol * Math.max(1, Math.abs(b)), `${a} vs ${b}`);

const n = 500;
const x = Float64Array.from({ length: n }, (_, i) => (i % 7 === 3 ? NaN : i * 0.004 - 2));
const plain = m.f64.callArray('erf', x);
const good = [...plain.value].filter((_, i) => plain.status[i] === 0);

// Given the rows of BULK-4, when statistics are asked for with an options object, then the fields
// equal a second pass over the plain results, and value and status are those of the plain call.
const options = { limits: [0, 0.5], histogram: { low: -1, high: 1, bins: 8 } };
const out = m.f64.callArray('erf', x, options);
assert.deepEqual(Array.from(out.value, (v) => Object.is(v, NaN) ? 'nan' : v),
  Array.from(plain.value, (v) => Object.is(v, NaN) ? 'nan' : v));
assert.deepEqual(Array.from(out.status), Array.from(plain.status));
const s = out.stats.summary;
const mean = good.reduce((a, b) => a + b, 0) / good.length;
const sd = Math.sqrt(good.reduce((a, b) => a + (b - mean) ** 2, 0) / (good.length - 1));
assert.equal(s.count, good.length);
assert.equal(s.failed, plain.status.filter((c) => c !== 0).length);
close(s.mean, mean);
close(s.stdDev, sd);
assert.equal(s.min, Math.min(...good));
assert.equal(s.max, Math.max(...good));
assert.equal(plain.value[s.minRow], s.min);
assert.equal(plain.value[s.maxRow], s.max);
for (const l of out.stats.limits) {
  assert.equal(l.below, good.filter((v) => v < l.limit).length);
  assert.equal(l.atOrAbove, good.filter((v) => v >= l.limit).length);
}
const h = out.stats.histogram;
assert.equal(h.counts.length, 8);
assert.equal(h.below, good.filter((v) => v < -1).length);
assert.equal(h.above, good.filter((v) => v >= 1).length);
assert.equal(h.counts.reduce((a, b) => a + b, 0) + h.below + h.above, good.length);
const bin = (v) => Math.min(7, Math.floor(((v + 1) / 2) * 8));
const counts = Array(8).fill(0);
for (const v of good) if (v >= -1 && v < 1) counts[bin(v)] += 1;
assert.deepEqual(h.counts.slice(0, 7), counts.slice(0, 7));

// Given group numbers for each row, when statistics are asked for, then each group has its summary.
const ids = Uint32Array.from({ length: n }, (_, i) => i % 3);
const grouped = m.f64.callArray('erf', x, { groups: { ids, count: 3 } });
for (let g = 0; g < 3; g++) {
  const vs = [...plain.value].filter((_, i) => plain.status[i] === 0 && ids[i] === g);
  assert.equal(grouped.stats.groups[g].count, vs.length);
  close(grouped.stats.groups[g].mean, vs.reduce((a, b) => a + b, 0) / vs.length);
}

// Given present code with no options, when it runs, then the result has only value and status.
assert.deepEqual(Object.keys(plain).sort(), ['status', 'value']);
assert.equal(plain.value.length, n);

// Given two chunks with the first row of each, when mergeStats joins them, then the result equals
// the statistics of the joined data.
const cut = 217;
const first = m.f64.callArray('erf', x.subarray(0, cut), { ...options, firstRow: 0 });
const second = m.f64.callArray('erf', x.subarray(cut), { ...options, firstRow: cut });
const joined = m.f64.mergeStats(first.stats, second.stats);
assert.equal(joined.summary.count, s.count);
assert.equal(joined.summary.failed, s.failed);
close(joined.summary.mean, s.mean);
close(joined.summary.stdDev, s.stdDev);
assert.equal(joined.summary.min, s.min);
assert.equal(joined.summary.minRow, s.minRow);
assert.equal(joined.summary.maxRow, s.maxRow);
assert.deepEqual(joined.limits, out.stats.limits);
assert.deepEqual(joined.histogram, out.stats.histogram);
// The two parts are kept.
assert.equal(first.stats.summary.count + second.stats.summary.count, s.count);

// Two columns, a failed call and results of other options.
const two = m.f64.callArray('gamma_p', Float64Array.of(2.5), Float64Array.of(0.5, 1, 2, 4), { limits: [0.5] });
assert.equal(two.stats.summary.count, 4);
assert.throws(() => m.f64.callArray('erf', x, { groups: { ids: [0, 5], count: 2 } }), /bad_call/);
assert.throws(() => m.f64.callArray('erf', x, { histogram: { low: 1, high: 0, bins: 4 } }), /bad_call/);
assert.throws(() => m.f64.mergeStats(first.stats, m.f64.callArray('erf', x, {}).stats), /bad_call/);
assert.throws(() => m.f64.mergeStats({}, first.stats), /bad_call/);
console.log('bulk statistics ok');
