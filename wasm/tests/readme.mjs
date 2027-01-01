// README check: node --test wasm/tests/readme.mjs (needs the built module, under 1 minute).
// Runs the two Node blocks of "## Quick start" in wasm/js/README.md on the built package and compares
// the output with the "// ..." comments of their lines. Runs every function example and compares its
// output with the text block after it. Checks section order, links and names.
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
  '# @ricemath/special', '## Install', '## Quick start', '## Functions', '## Errors', '## Number types',
  '## Accuracy', '## Release notes', '## Help', '## Technical notes',
];

function firstBlock(heading) {
  const start = lines.indexOf(heading);
  assert.ok(start >= 0, `README has no "${heading}"`);
  const open = lines.findIndex((l, i) => i > start && l === '```js');
  assert.ok(open > start, `no js block after "${heading}"`);
  const close = lines.indexOf('```', open);
  return lines.slice(open + 1, close);
}

function wasmPath() {
  const wasm = [process.env.RICEMATH_SPECIAL_WASM, join(root, 'target/wasm/ricemath_special_wasm.wasm'),
    join(root, 'target/wasm32-unknown-unknown/release/ricemath_special_wasm.wasm'), join(root, 'wasm/js/ricemath_special_wasm.wasm')].find((p) => p && existsSync(p));
  assert.ok(wasm, 'the built .wasm file exists');
  return wasm;
}

// Every function example is an indented js block, then "Output:" and an indented text block.
function exampleBlocks() {
  const out = [];
  for (let i = 0; i < lines.length; i++) {
    if (lines[i] !== '  ```js') continue;
    const close = lines.indexOf('  ```', i + 1);
    const open = lines.indexOf('  ```text', close);
    const end = lines.indexOf('  ```', open + 1);
    out.push({
      code: lines.slice(i + 1, close).map((l) => l.slice(2)),
      expected: lines.slice(open + 1, end).map((l) => l.slice(2)),
    });
  }
  return out;
}

async function runInPackage(code, file) {
  const tmp = await mkdtemp(join(tmpdir(), 'ricemath-readme-'));
  try {
    const pkg = join(tmp, 'node_modules/@ricemath/special');
    await mkdir(pkg, { recursive: true });
    for (const f of ['special.js', 'special.d.ts', 'number-forms.js', 'number-forms.d.ts', 'package.json']) await copyFile(join(root, 'wasm/js', f), join(pkg, f));
    await copyFile(wasmPath(), join(pkg, 'ricemath_special_wasm.wasm'));
    await writeFile(join(tmp, file), `${code.join('\n')}\n`);
    return execFileSync('node', [join(tmp, file)], { cwd: tmp, encoding: 'utf8' }).trimEnd().split('\n');
  } finally {
    await rm(tmp, { recursive: true });
  }
}

function comments(code) {
  return code.map((l) => l.match(/console\.log\(.*\);\s*\/\/ (.*)$/)?.[1]).filter(Boolean);
}

test('Node quick start: the result example runs on the built package and prints the expected output', async () => {
  const code = firstBlock('### Node: get a result');
  const expected = comments(code);
  assert.ok(expected.length >= 2, 'the example has expected output in comments');
  assert.deepEqual(await runInPackage(code, 'example.mjs'), expected);
});

test('Node quick start: the error example prints the error name and code', async () => {
  const code = firstBlock('### Node: show an error');
  assert.deepEqual(comments(code), ['no_value 2']);
  assert.deepEqual(await runInPackage(code, 'error.mjs'), ['no_value 2']);
});

test('every function example runs and prints the text block after it', async () => {
  const blocks = exampleBlocks();
  assert.ok(blocks.length >= 44, `found ${blocks.length} examples`);
  const { load } = await import(join(root, 'wasm/js/special.js'));
  const special = await load(await readFile(wasmPath()));
  for (const { code, expected } of blocks) {
    const printed = [];
    const log = (v) => printed.push(String(v));
    new Function('special', 'console', code.join('\n'))(special, { log });
    assert.deepEqual(printed, expected, code.join(' '));
  }
});

test('sections are in the order of the row', () => {
  const found = lines.filter((l) => sections.includes(l));
  assert.deepEqual(found, sections);
  assert.ok(lines.includes('<!-- user-page -->'));
  assert.equal(lines.findIndex((l) => l.startsWith('# ')), lines.indexOf(sections[0]));
});

test('every link is absolute or a # link in the page', () => {
  const links = [...readme.matchAll(/\]\(([^)]*)\)/g)].map((m) => m[1]);
  assert.ok(links.length > 0);
  for (const link of links) {
    assert.ok(link.startsWith('https://') || link.startsWith('#'), `link "${link}" is not absolute`);
  }
});

test('no line names ricemath-special-rust', () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-special-rust'), `line ${i + 1} names ricemath-special-rust: ${line}`);
  });
});
