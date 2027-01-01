import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/special.js';

try {
  const js = await readFile(new URL('../js/special.js', import.meta.url), 'utf8');
  const ts = await readFile(new URL('../js/special.d.ts', import.meta.url), 'utf8');
  const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
  const m = await wrapper.load(await readFile(process.argv[2]));
  const same = (a, b, label) => assert.deepEqual([...a].sort(), [...b].sort(), label);
  assert.doesNotMatch(js, /^export\s+(?:\{|default\b)/m, 'unsupported JavaScript export form');
  const values = [...js.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)]
    .map(match => match[1]);
  same(values, Object.keys(wrapper), 'JavaScript export names');
  const declarations = [...ts.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
  same(values, declarations.filter(d => !['interface', 'type'].includes(d[1])).map(d => d[2]),
    'TypeScript value declarations');
  function members(name) {
    const body = ts.match(new RegExp(`^export interface ${name}(?: extends \\w+)? \\{\\n([\\s\\S]*?)^\\}`, 'm'));
    assert.ok(body, `missing interface ${name}`);
    return [...new Set([...body[1].matchAll(/^  ([A-Za-z_$][\w$]*)\s*[:(]/gm)].map(match => match[1]))];
  }
  const forms = await readFile(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
  const functions = [...members('Functions'), ...forms.matchAll(/^  ([A-Za-z_$][\w$]*)\s*[:(]/gm)].map(x => typeof x === 'string' ? x : x[1]);
  same(functions, Object.keys(m.f64), 'Functions members (f64)');
  same(functions, Object.keys(m.f32), 'Functions members (f32)');
  const special = members('Special');
  same(special, Object.keys(m), 'Special members');
  assert.equal(Object.hasOwn(pkg, 'private'), false, 'package is public (npm package @ricemath/special)');
  assert.equal(pkg.name, '@ricemath/special', 'package name');
  assert.equal(pkg.type, 'module', 'package type');
  assert.equal(Object.hasOwn(pkg, 'dependencies'), false, 'package must have no dependencies');
  console.log(`types check: ${values.length} exports, ${declarations.length} declarations, ${functions.length + special.length} members match`);
} catch (error) {
  console.error(`types check failed: ${error.message}`);
  process.exitCode = 1;
}
