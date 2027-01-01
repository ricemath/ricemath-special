import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load } from '../js/special.js';

const special = await load(await readFile(process.argv[2]));
assert.equal(typeof special.f64.gammaF32, 'function');
assert.equal(typeof special.f64.gammaAsRatio, 'function');
assert.equal(special.f64.gammaF32(5), special.f32.gamma(5));
assert.equal(special.f64.gammaAsRatio(5n), special.f64.gamma(5));
assert.throws(() => special.f64.gammaAsRatio(9007199254740993n));
assert.throws(() => special.f64.gammaAsRatio({ num: 1n, den: 0n }));
