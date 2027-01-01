// npm package check: node --test wasm/tests/package.mjs (under 1 minute when the module is built).
// Runs wasm/build-npm.sh, packs wasm/js with npm pack, installs the tarball offline into a
// temporary folder, imports @ricemath/special from there and checks load() with no argument and
// load(bytes) against one recorded fixture result (the fixture_results example). Publishes nothing.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm/js');
const wasmFile = 'ricemath_special_wasm.wasm';
const expectedFiles = [
  'LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md', 'package.json',
  'special.d.ts', 'special.js', 'number-forms.js', 'number-forms.d.ts', wasmFile,
];
let tmp;
let packed;

before(async () => {
  tmp = await mkdtemp(join(tmpdir(), 'ricemath-npm-'));
  execFileSync('bash', [join(root, 'wasm/build-npm.sh')], { cwd: root, stdio: ['ignore', 'ignore', 'inherit'] });
  const out = execFileSync('npm', ['pack', '--json', '--pack-destination', tmp, '--cache', join(tmp, 'cache')],
    { cwd: pkgDir, encoding: 'utf8' });
  [packed] = JSON.parse(out);
  const app = join(tmp, 'app');
  await mkdir(app);
  await writeFile(join(app, 'package.json'), '{"name":"npm-check","private":true,"type":"module"}\n');
  execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
    '--cache', join(tmp, 'cache'), join(tmp, packed.filename)], { cwd: app, stdio: ['ignore', 'ignore', 'inherit'] });
});

after(async () => {
  if (tmp) await rm(tmp, { recursive: true });
});

test('package.json: public, version of the root Cargo.toml, files list', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(Object.hasOwn(pkg, 'private'), false);
  assert.equal(pkg.name, '@ricemath/special');
  assert.equal(pkg.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1]);
  assert.deepEqual([...pkg.files].sort(), expectedFiles.filter((f) => f !== 'package.json').sort());
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
});

test('package.json: repository, homepage, bugs and keywords name the root Cargo.toml repository', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const repo = cargo.match(/^repository\s*=\s*"([^"]+)"/m)?.[1];
  assert.ok(repo, 'the root Cargo.toml names a repository');
  assert.equal(pkg.repository?.url, `git+${repo}.git`, 'field "repository.url" must be "git+" + Cargo.toml repository + ".git"');
  assert.ok(pkg.homepage?.startsWith(repo), 'field "homepage" must start with the Cargo.toml repository');
  assert.ok(pkg.bugs?.url?.startsWith(repo), 'field "bugs.url" must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'field "keywords" must be a non-empty list');
});

test('package.json: version equals the root Cargo.toml version', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(pkg.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1], 'field "version" must equal the Cargo.toml version');
});

test('packed tarball: no file contains the text "ricemath-special-rust"', async () => {
  for (const f of packed.files) {
    const text = await readFile(join(pkgDir, f.path), 'utf8').catch(() => '');
    assert.ok(!text.includes('ricemath-special-rust'), `file "${f.path}" in the tarball names ricemath-special-rust`);
  }
});

test('tarball lists the .wasm file and no file outside the "files" list', () => {
  assert.deepEqual(packed.files.map((f) => f.path).sort(), [...expectedFiles].sort());
});

test('installed package: load() with no argument and load(bytes) match a recorded fixture result', async () => {
  // The rustup folder is a fallback, as in tools/gate.sh.
  const env = { ...process.env, PATH: `${process.env.PATH}:${join(homedir(), '.cargo/bin')}` };
  const rows = execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-special-wasm', '--example', 'fixture_results'],
    { cwd: root, env, encoding: 'utf8', maxBuffer: 64 << 20 }).split('\n');
  const row = rows.map((line) => line.split('\t')).find((f) => f[0] === 'R' && f[1] === 'f64' && f[5] === '0');
  assert.ok(row, 'a recorded f64 result');
  const [, , name, , input, , result] = row;
  // The check runs inside the install folder so that the bare specifier resolves through node_modules.
  const script = `
    import { readFile } from 'node:fs/promises';
    import { load } from '@ricemath/special';
    const scratch = new DataView(new ArrayBuffer(8));
    const fromBits = (h) => { scratch.setBigUint64(0, BigInt('0x' + h), true); return scratch.getFloat64(0, true); };
    const bits = (v) => { scratch.setFloat64(0, v, true); return scratch.getBigUint64(0, true).toString(16).padStart(16, '0'); };
    const args = ${JSON.stringify(input)}.split(',').map(fromBits);
    const fromFile = await load();
    const bytes = await readFile(new URL('./node_modules/@ricemath/special/${wasmFile}', import.meta.url));
    const fromBytes = await load(bytes);
    console.log(JSON.stringify([
      Array.from(fromFile.f64.call(${JSON.stringify(name)}, args), bits).join(','),
      Array.from(fromBytes.f64.call(${JSON.stringify(name)}, args), bits).join(','),
    ]));`;
  await writeFile(join(tmp, 'app', 'check.mjs'), script);
  const [noArgument, withBytes] = JSON.parse(execFileSync(process.execPath, [join(tmp, 'app', 'check.mjs')],
    { cwd: join(tmp, 'app'), encoding: 'utf8' }));
  assert.equal(noArgument, result, `load() ${name}(${input})`);
  assert.equal(withBytes, result, `load(bytes) ${name}(${input})`);
});
