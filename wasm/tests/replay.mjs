import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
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
  async function* rows() {
    let base = 0;
    let ended = false;
    for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
      assert.equal(ended, false, 'base row after END');
      if (line.startsWith('END ')) {
        assert.equal(line, `END ${base}`, 'base R count versus END');
        assert.equal(base, 7196, 'base fixture count');
        ended = true;
      } else {
        base++;
        yield line;
      }
    }
    assert.ok(ended, 'base END present');
    const extra = execFileSync('target/debug/examples/fixture_results', ['--excel'], { encoding: 'utf8' }).trim().split('\n');
    assert.equal(extra.pop(), 'END 859', 'added fixture count');
    assert.equal(extra.length, 859, 'added R count');
    yield* extra;
    yield `END ${base + extra.length}`;
  }
  for await (const line of rows()) {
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
  assert.equal(count, 8055, 'total fixture count');
  assert.deepEqual(counts, { f64: 4491, f32: 3564 }, 'precision counts');
<<<<<<< HEAD
  assert.equal(m.functionNames.length, 60, 'function count');
  const struve = ['struve_h0', 'struve_h1', 'struve_l0', 'struve_l1',
    ...m.functionNames.filter((n) => n.startsWith('bessel_'))];
  assert.deepEqual([...seen].sort(), m.functionNames.filter((n) => !struve.includes(n)).sort(), 'fixture function coverage');
=======
  assert.equal(m.functionNames.length, 105, 'function count');
  // The airy and bessel names are replayed by airy-bessel.mjs from tests/data.
  const struve = ['struve_h0', 'struve_h1', 'struve_l0', 'struve_l1',
    'fresnel_c', 'fresnel_s', 'fresnel_f', 'fresnel_g', 'sin_integral', 'sin_integral_si', 'cos_integral', 'cos_integral_cin', 'sinh_integral', 'cosh_integral', 'trig_integral_f', 'trig_integral_g', 'expint_ein', 'expint_ei', 'expint_ei_scaled', 'log_integral', 'log_integral_offset'];
  assert.deepEqual([...seen].sort(), m.functionNames.filter((n) => !struve.includes(n) && !/^(airy|bessel_|spherical_bessel)/.test(n)).sort(), 'fixture function coverage');
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
  if (failures.length) throw new Error(`${failures.length} replay differences:\n${failures.slice(0, 20).join('\n')}`);
  let checks = 0;
  for (const type of ['f64', 'f32']) {
    for (const [member, name, args] of [
      ['erfi', 'erfi', [0.5]], ['lnErfc', 'ln_erfc', [0.5]],
      ['normalCdf', 'normal_cdf', [-1]], ['lnNormalCdf', 'ln_normal_cdf', [-40]],
      ['normalQuantile', 'normal_quantile', [0.1]],
      ['normalQuantileUpper', 'normal_quantile_upper', [0.1]],
      ['lnNormalQuantile', 'ln_normal_quantile', [-1000]],
      ['binomial', 'binomial', [5, 2]], ['lnBinomial', 'ln_binomial', [5, 2]],
      ['lnPochhammer', 'ln_pochhammer', [0.5, 2]],
      ['gamma', 'gamma', [0.5]], ['lnGamma', 'ln_gamma', [3.5]],
      ['gammaP', 'gamma_p', [2.5, 1.5]], ['betaInc', 'beta_inc', [2, 3, 0.4]],
      ['betaIncInv', 'beta_inc_inv', [2, 3, 0.4]], ['erfcInv', 'erfc_inv', [0.25]],
      ['struveH0', 'struve_h0', [1.5]], ['struveH1', 'struve_h1', [-2.5]],
      ['struveL0', 'struve_l0', [1.5]], ['struveL1', 'struve_l1', [-2.5]],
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
