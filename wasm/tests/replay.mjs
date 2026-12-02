import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { load, SpecialError } from '../js/special.js';

try {
  const module = await WebAssembly.compile(await readFile(process.argv[2]));
  assert.deepEqual(WebAssembly.Module.imports(module), [], 'module imports');
  const m = await load(module);
  const e = m.exports;
  const counts = { f64: 0, f32: 0 };
  const seen = new Set();
  const failures = [];
  let count = 0;
  let end;
  const scratch = new DataView(new ArrayBuffer(8));
  const fromBits = hex => {
    assert.match(hex, /^[0-9a-f]{16}$/, 'f64 bits');
    scratch.setBigUint64(0, BigInt(`0x${hex}`), true);
    return scratch.getFloat64(0, true);
  };
  const bits = value => {
    scratch.setFloat64(0, value, true);
    return scratch.getBigUint64(0, true).toString(16).padStart(16, '0');
  };
  for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
    if (line.startsWith('END ')) {
      assert.equal(end, undefined, 'duplicate END');
      assert.match(line, /^END [0-9]+$/, 'END format');
      end = Number(line.slice(4));
      continue;
    }
    assert.equal(end, undefined, 'row after END');
    const fields = line.split('\t');
    assert.equal(fields.length, 8, 'R field count');
    const [tag, type, name, row, input, status, result, field] = fields;
    assert.equal(tag, 'R', 'row tag');
    assert.ok(Object.hasOwn(counts, type), `unknown precision ${type}`);
    count++;
    counts[type]++;
    seen.add(name);
    try {
      const id = m.functionNames.indexOf(name);
      assert.ok(id >= 0, `unknown function ${name}`);
      const args = input.split(',').map(fromBits);
      const ptr = e.rm_special_wasm_args(args.length) >>> 0;
      new Float64Array(e.memory.buffer, ptr, args.length).set(args);
      const code = (type === 'f64' ? e.rm_special_wasm_call : e.rm_special_wasm_call_f32)(id);
      assert.equal(code, Number(status), 'status code');
      if (code === 0) {
        const expected = result.split(',');
        assert.equal(e.rm_special_wasm_result_len(), expected.length, 'result count');
        const values = new Float64Array(e.memory.buffer, e.rm_special_wasm_result_ptr() >>> 0, expected.length);
        assert.deepEqual(Array.from(values, bits), expected, 'result bits');
      } else {
        const detail = e.rm_special_wasm_detail_ptr() >>> 0;
        const bytes = new Uint8Array(e.memory.buffer, detail + 48, 32);
        const nul = bytes.indexOf(0);
        const actual = new TextDecoder().decode(nul < 0 ? bytes : bytes.subarray(0, nul));
        assert.equal(actual, field === '-' ? '' : field, 'error field');
      }
    } catch (error) {
      failures.push(`${type} ${name} ${row}: ${error.message}`);
    }
  }
  assert.equal(count, end, 'R count versus END');
  assert.equal(count, 7196, 'total fixture count');
  assert.deepEqual(counts, { f64: 4057, f32: 3139 }, 'precision counts');
  assert.equal(m.functionNames.length, 21, 'function count');
  assert.deepEqual([...seen].sort(), [...m.functionNames].sort(), 'fixture function coverage');
  if (failures.length) throw new Error(`${failures.length} replay differences:\n${failures.slice(0, 20).join('\n')}`);
  let checks = 0;
  for (const type of ['f64', 'f32']) {
    for (const [member, name, args] of [
      ['gamma', 'gamma', [0.5]], ['lnGamma', 'ln_gamma', [3.5]],
      ['gammaP', 'gamma_p', [2.5, 1.5]], ['betaInc', 'beta_inc', [2, 3, 0.4]],
      ['betaIncInv', 'beta_inc_inv', [2, 3, 0.4]], ['erfcInv', 'erfc_inv', [0.25]],
    ]) {
      assert.equal(bits(m[type][member](...args)), bits(m[type].call(name, args)[0]), `${type}.${member}`);
      checks++;
    }
  }
  assert.throws(() => m.f64.gamma(-3), error => error instanceof SpecialError && error.code === 2);
  assert.throws(() => m.f64.gammaP(2.5, NaN), error =>
    error instanceof SpecialError && error.code === 513 && error.field === 'x');
  const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  assert.equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1], 'version');
  checks += 3;
  console.log(`wasm replay: ${count} fixture rows with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
} catch (error) {
  console.error(`wasm replay failed: ${error.message}`);
  process.exitCode = 1;
}
