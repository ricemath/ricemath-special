// Given the C page, when its programs compile and run, then each output matches the page.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const page = await readFile(join(root, 'docs/c-api.md'), 'utf8');
const header = await readFile(join(root, 'capi/include/ricemath_special.h'), 'utf8');
const reference = await readFile(join(root, 'docs/pages/functions.md'), 'utf8');

test('C declarations have complete user sections and shared plain words', () => {
  for (const match of header.matchAll(/^(?:int32_t|const char \*)\s*(rm_special_\w+)\([^;]+;/gm)) {
    const name = match[1].replace(/_f32$/, '');
    const coreName = name.replace('rm_special_', '');
    const section = page.split(`### ${coreName} (\`${name}\`)\n`)[1]?.split('\n### ')[0];
    assert.ok(section, name);
    assert.ok(section.includes(match[0]), `exact declaration: ${match[0]}`);
    for (const field of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(section.includes(`**${field}:**`), `${name}: ${field}`);
    }
    const core = name.replace('rm_special_', '');
    if (!['error_kind', 'error_kind_name', 'version'].includes(core)) {
      const words = reference.split(`### ${core}\n`)[1]?.match(/\*\*In plain words:\*\* (.+)/)?.[1];
      assert.ok(words && section.includes(`**In plain words:** ${words}\n`), name);
    }
  }
  assert.ok(page.indexOf('## Install') < page.indexOf('## Functions'));
  assert.ok(page.includes('## Release notes'));
  assert.ok(page.trimEnd().endsWith('<!-- user-page -->'));
});

test('all C examples compile and print their documented output', async () => {
  const examples = [...page.matchAll(/```c\n([\s\S]*?)\n```\n\n```text\n([\s\S]*?)\n```/g)];
  const programs = [...page.matchAll(/```c\n([\s\S]*?)\n```/g)].filter((m) => m[1].includes('int main(void)'));
  assert.equal(examples.length, programs.length);
  assert.ok(examples.length >= 49, 'quick starts and all public functions');
  const tmp = await mkdtemp(join(tmpdir(), 'ricemath-c-page-'));
  try {
    const bodies = examples.map((m, i) => m[1].replace('int main(void)', `static int example_${i}(void)`));
    const runner = examples.map((_, i) => `if (example_${i}() != 0) return 1;`).join('\n');
    const source = join(tmp, 'examples.c');
    await writeFile(source, `${bodies.join('\n')}\nint main(void) {\n${runner}\nreturn 0;\n}\n`);
    execFileSync('cc', ['-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic', '-I', join(root, 'capi/include'),
      source, join(root, 'target/release/libricemath_special_capi.a'), '-ldl', '-lpthread', '-lm', '-o', join(tmp, 'examples')], { timeout: 30000 });
    const actual = execFileSync(join(tmp, 'examples'), { encoding: 'utf8', timeout: 10000 });
    assert.equal(actual, `${examples.map((m) => m[2]).join('\n')}\n`);
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});
