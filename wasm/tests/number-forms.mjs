// Given the shared index, every available form is covered by an indexed example or a page reason.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, SpecialError } from '../js/special.js';
import cases, { fallbackCases } from './number-form-cases.mjs';

const special = await load(await readFile(process.argv[2]));
const { exports: abi } = special;
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const formName = (name, suffix) => camel(name) + (name === 'gamma' && suffix === 'Ratio' ? 'AsRatio' : suffix);
const [header, ...lines] = (await readFile(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')).trim().split('\n');
const columns = header.split('\t');
const rows = lines.map(line => Object.fromEntries(line.split('\t').map((value, i) => [columns[i], value])));
const page = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
function coverage(functions) {
  for (const row of rows) {
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
      const name = formName(row.function, suffix);
      if (row[column] === '-') {
        assert.equal(functions[name], undefined, `${name}: unavailable in the index`);
      } else if (typeof functions[name] !== 'function') {
        const reason = page.split('\n').find(line => line.startsWith(`| \`${row.function}\` |`) && line.split('|')[2].includes(suffix));
        assert.ok(reason && reason.split('|')[3].trim().length > 20, `${name}: form or page reason required`);
      }
    }
  }
}
coverage(special.f64);
coverage(special.f32);
const broken = { ...special.f64 };
delete broken.gammaAsRatio;
assert.throws(() => coverage(broken), /gammaAsRatio/);

// Use the untouched plain C export as a reference, including functions without an old JS member.
function reference(name, args, count, single) {
  const declaration = headerText.match(new RegExp(`int32_t rm_special_${name}\\(([^;]+)\\);`))[1];
  const pointers = declaration.split(',').filter(p => p.includes('*') && !p.includes('detail')).length;
  const address = abi.rm_special_wasm_args(count + 26) >>> 0;
  const detail = address + 8 * count;
  const outputs = Array.from({ length: pointers }, (_, i) => address + (single ? 4 : 8) * i);
  const code = abi[`rm_special_${name}${single ? '_f32' : ''}`](...args, ...outputs, detail);
  const result = single ? new Float32Array(abi.memory.buffer, address, count) : new Float64Array(abi.memory.buffer, address, count);
  return code === 0 ? { value: count === 1 ? result[0] : Float64Array.from(result) } : { code };
}
function outcome(fn, args) {
  try { return { value: fn(...args) }; }
  catch (error) {
    assert.ok(error instanceof SpecialError, String(error));
    return { code: error.code };
  }
}
const headerText = await readFile(new URL('../../capi/include/ricemath_special.h', import.meta.url), 'utf8');
let calls = 0;
for (const [name, example, kinds, count] of cases) {
  const ratioName = formName(name, 'Ratio');
  const integerName = formName(name, 'I64');
  const singleName = formName(name, 'F32');
  const plain = example.map(([num, den]) => Number(num) / Number(den));
  const ratios = example.map(([num, den], i) => kinds[i] === 'real' ? { num: BigInt(num), den: BigInt(den) } : plain[i]);
  const integers = example.map(([num, den], i) => kinds[i] === 'real' ? BigInt(num) / BigInt(den) : plain[i]);
  assert.deepEqual(outcome(special.f64[ratioName], ratios), reference(name, plain, count, false), ratioName);
  assert.deepEqual(outcome(special.f64[integerName], integers), reference(name, integers.map(Number), count, false), integerName);
  if (special.f64[singleName]) {
    assert.deepEqual(outcome(special.f64[singleName], plain), reference(name, plain.map(Math.fround), count, true), singleName);
  }
  // Compare with existing JS plain functions too; new forms must not alter their results.
  const old = special.f64[camel(name)];
  if (old) {
    const expected = reference(name, plain, count, false);
    const actual = outcome(old, plain);
    if (actual.value !== undefined && typeof actual.value !== 'number') actual.value = Float64Array.from(actual.value);
    assert.deepEqual(actual, expected, name);
  }
  for (let i = 0; i < kinds.length; i++) {
    if (kinds[i] !== 'real') continue;
    const expectedCode = 1 + 256 * (i + 1);
    for (const bad of [9007199254740993n, 1n << 63n, -(1n << 63n) - 1n,
      { num: 1n, den: 0n }, { num: 1n << 63n, den: 1n }, { num: 1n, den: 1n << 63n }]) {
      const args = [...ratios];
      args[i] = bad;
      assert.deepEqual(outcome(special.f64[ratioName], args), { code: expectedCode }, `${ratioName} argument ${i}`);
    }
    const args = [...integers];
    args[i] = 9007199254740993n;
    assert.deepEqual(outcome(special.f64[integerName], args), { code: expectedCode }, integerName);
  }
  calls += special.f64[singleName] ? 3 : 2;
}
for (const [member, plain, args] of fallbackCases) {
  assert.deepEqual(outcome(special.f64[member], args), outcome(special.f32[plain], args), member);
  calls++;
}
assert.equal(special.f64.gammaAsRatio(5n), special.f64.gamma(5));
assert.equal(special.f64.betaRatio(2n, { num: 3n, den: 1n }), special.f64.beta(2, 3));
assert.equal(special.f64.gammaAsRatio({ num: -5n, den: -1n }), special.f64.gamma(5));
assert.equal(special.f64.gammaAsRatio({ num: 10n, den: 2n }), special.f64.gamma(5));
assert.equal(special.f64.erfI64(-(1n << 63n)), -1);
assert.equal(special.f64.erfRatio(1n << 62n), 1);
assert.equal(special.f64.erfRatio({ num: -(1n << 63n), den: -(1n << 63n) }), special.f64.erf(1));
assert.throws(() => special.f64.gammaF32(Number.MAX_VALUE), SpecialError);
assert.throws(() => special.f64.gammaAsRatio(5), SpecialError);
assert.throws(() => special.f64.gammaAsRatio(null), SpecialError);
assert.throws(() => special.f64.gammaAsRatio(), SpecialError);
assert.equal(special.f64.gammaF32(1.00000001), special.f32.gamma(Math.fround(1.00000001)));
console.log(`number forms: ${cases.length} functions, ${calls} indexed calls, coverage and exact-input errors passed`);
