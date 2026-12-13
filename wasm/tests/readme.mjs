// Given the user pages, when examples run, then all printed results match the next text block.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import '../../capi/tests/readme.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const readme = await readFile(join(root, 'wasm/js/README.md'), 'utf8');
const declarations = await readFile(join(root, 'wasm/js/special.d.ts'), 'utf8');
const reference = await readFile(join(root, 'docs/pages/functions.md'), 'utf8');
const cPage = await readFile(join(root, 'docs/c-api.md'), 'utf8');

// Given the declarations, when each member is read, then its user section is complete.
test('every JavaScript function has a complete section with the shared plain words', () => {
  const functions = declarations.split('export interface Functions {')[1].split('\n}')[0];
  for (const match of functions.matchAll(/^  (\w+)\(/gm)) {
    const name = match[1];
    const section = readme.split(`### ${name}\n`)[1]?.split('\n### ')[0];
    assert.ok(section, `section for ${name}`);
    for (const field of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(section.includes(`**${field}:**`), `${name}: ${field}`);
    }
    if (name !== 'call') {
      const snake = name.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);
      const words = reference.split(`### ${snake}\n`)[1]?.match(/\*\*In plain words:\*\* (.+)/)?.[1];
      assert.ok(words, `shared words for ${name}`);
      assert.ok(section.includes(`**In plain words:** ${words}\n`), name);
    }
  }
});

// Given both pages, when headings and links are read, then the user frame is present.
test('page starts with install and quick start and ends with the shared footer', () => {
  const headings = ['## Install', '## Quick start', '## Functions', '## Errors', '## Number types',
    '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
  for (const page of [readme, cPage]) {
    let previous = -1;
    for (const heading of headings) {
      const position = page.indexOf(`${heading}\n`);
      assert.ok(position > previous, heading);
      previous = position;
    }
    assert.ok(page.trimEnd().endsWith(reference.slice(reference.lastIndexOf('\n---\n')).trimEnd()));
    assert.ok(page.includes(reference.split('\n').find((line) => line.startsWith('**Languages:**'))));
    for (const match of page.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(match[1].startsWith('https://') || match[1].startsWith('#'), match[1]);
    }
  }
});

test('all JavaScript examples print their documented output', async () => {
  const examples = [...readme.matchAll(/```js\n([\s\S]*?)\n```\n\n```text\n([\s\S]*?)\n```/g)];
  assert.equal(examples.length, [...readme.matchAll(/```js\n/g)].length);
  assert.ok(examples.length >= 48, 'quick starts, loader, dispatch and all functions');
  const wasm = process.env.RICEMATH_SPECIAL_WASM ?? join(root, 'target/wasm/ricemath_special_wasm.wasm');
  const tmp = await mkdtemp(join(tmpdir(), 'ricemath-readme-'));
  try {
    const pkg = join(tmp, 'node_modules/@ricemath/special');
    await mkdir(pkg, { recursive: true });
    for (const f of ['special.js', 'special.d.ts', 'package.json']) await copyFile(join(root, 'wasm/js', f), join(pkg, f));
    await copyFile(wasm, join(pkg, 'ricemath_special_wasm.wasm'));
    const browser = `import { readFile } from 'node:fs/promises';
globalThis.fetch = async (url) => {
  if (url !== '/assets/ricemath_special_wasm.wasm') throw Error(url);
  return { arrayBuffer: async () => {
    const bytes = await readFile(${JSON.stringify(wasm)});
    return bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
  } };
};\n`;
    const programs = examples.map((m) => `{\n${m[1].replaceAll("import { load, SpecialError } from '@ricemath/special';", '')}\n}`);
    await writeFile(join(tmp, 'examples.mjs'), `import { load, SpecialError } from '@ricemath/special';\n${browser}${programs.join('\n')}`);
    const actual = execFileSync('node', [join(tmp, 'examples.mjs')], { encoding: 'utf8', timeout: 30000 });
    assert.equal(actual, `${examples.map((m) => m[2]).join('\n')}\n`);
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});
