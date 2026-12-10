// README check: node --test wasm/tests/readme.mjs (needs the built module, under 1 minute).
// Runs the first "## Example (Node)" block of wasm/js/README.md on the built package and compares
// the output with the "// ..." comments of its lines. Checks section order, https links and names.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const readme = await readFile(join(root, 'wasm/js/README.md'), 'utf8');
const lines = readme.split('\n');
const sections = [
  '# @ricemath/special', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence',
];

function firstBlock(heading) {
  const start = lines.indexOf(heading);
  assert.ok(start >= 0, `README has no "${heading}"`);
  const open = lines.findIndex((l, i) => i > start && l === '```js');
  assert.ok(open > start, `no js block after "${heading}"`);
  const close = lines.indexOf('```', open);
  return lines.slice(open + 1, close);
}

test('first Node example runs on the built package and prints the expected output', async () => {
  const code = firstBlock('## Example (Node)');
  const expected = [];
  for (const line of code) {
    const m = line.match(/console\.log\(.*\);\s*\/\/ (.*)$/);
    if (m) expected.push(m[1]);
  }
  assert.ok(expected.length >= 2, 'the example has expected output in comments');
  const wasm = [process.env.RICEMATH_SPECIAL_WASM, join(root, 'target/wasm/ricemath_special_wasm.wasm'),
    join(root, 'wasm/js/ricemath_special_wasm.wasm')].find((p) => p && existsSync(p));
  assert.ok(wasm, 'the built .wasm file exists');
  const tmp = await mkdtemp(join(tmpdir(), 'ricemath-readme-'));
  try {
    const pkg = join(tmp, 'node_modules/@ricemath/special');
    await mkdir(pkg, { recursive: true });
    for (const f of ['special.js', 'special.d.ts', 'package.json']) await copyFile(join(root, 'wasm/js', f), join(pkg, f));
    await copyFile(wasm, join(pkg, 'ricemath_special_wasm.wasm'));
    await writeFile(join(tmp, 'example.mjs'), `${code.join('\n')}\n`);
    const out = execFileSync('node', [join(tmp, 'example.mjs')], { cwd: tmp, encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    await rm(tmp, { recursive: true });
  }
});

test('sections are in the order of the row', () => {
  const found = lines.filter((l) => sections.includes(l));
  assert.deepEqual(found, sections);
  assert.equal(lines.findIndex((l) => l.startsWith('# ')), lines.indexOf(sections[0]));
});

test('every link starts with https://', () => {
  const links = [...readme.matchAll(/\]\(([^)]*)\)/g)].map((m) => m[1]);
  assert.ok(links.length > 0);
  for (const link of links) assert.ok(link.startsWith('https://'), `link "${link}" does not start with https://`);
});

test('no line names ricemath-special-rust', () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-special-rust'), `line ${i + 1} names ricemath-special-rust: ${line}`);
  });
});
