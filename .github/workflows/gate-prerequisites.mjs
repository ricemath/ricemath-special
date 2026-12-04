import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../..');
const tools = 'c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function checkWorkflows(folder) {
  let failed = false;
  for (const name of readdirSync(folder).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(join(folder, name), 'utf8').split('\n');
    for (const [index, line] of lines.entries()) {
      if (/^\s*(?:-\s*)?uses:/.test(line) &&
          !/^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/.test(line)) {
        console.error(`${name}:${index + 1}: workflow action must be pinned by full commit hash with a tag comment`);
        failed = true;
      }
    }
  }
  return failed ? 1 : 0;
}

if (process.argv[2] === '--check-workflows') {
  process.exitCode = checkWorkflows(process.argv[3]);
} else {
  function sandbox(run) {
    const folder = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
    try { run(folder); } finally { rmSync(folder, { recursive: true, force: true }); }
  }

  function gateCase({ missingTool, missingTarget, rustupFails, missingModule, missingComponent, ready = false } = {}) {
    sandbox((folder) => {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
      for (const tool of tools) {
        if (tool === missingTool) continue;
        let body = 'exit 0\n';
        if (tool === 'cargo') body = `
if [ "$2" = --version ]; then
  [ "$1" != "${missingComponent ?? ''}" ] || exit 1
  exit 0
fi
echo 'unexpected cargo invocation' >&2
exit 73
`;
        if (tool === 'rustup') body = rustupFails ? 'exit 9\n' :
          `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}\n`;
        if (tool === 'perl' && missingModule?.startsWith('FFI')) body = 'exit 1\n';
        if (tool === 'perl' && missingModule === 'Test2::V0') body =
          '[ "$1" != -MTest2::V0 ]\n';
        if (tool === 'python3' && missingModule === 'pytest') body = 'exit 1\n';
        writeFileSync(join(bin, tool), `#!/bin/bash\n${body}`, { mode: 0o755 });
      }
      const result = spawnSync('/bin/bash', [join(root, 'tools/gate.sh')], {
        env: { HOME: folder, PATH: bin, RICEMATH_JS_TOOLS: join(folder, 'js-tools') },
        encoding: 'utf8', timeout: 5000,
      });
      const output = result.stdout + result.stderr;
      if (ready) {
        assert.equal(result.status, 73, output);
        assert.match(output, /unexpected cargo invocation/);
        assert.doesNotMatch(output, /SKIPPED|GATE GREEN|gate: ERROR:/);
        return;
      }
      assert.equal(result.status, 1, output);
      const message = missingTool ? `required tool ${missingTool} is not installed` :
        rustupFails ? 'cannot list installed Rust targets' :
        missingTarget ? `required Rust target ${missingTarget} is not installed (rustup target add ${missingTarget})` :
        missingModule ? `required ${missingModule === 'pytest' ? 'Python' : 'Perl'} module ${missingModule} is missing` :
        `required Rust component ${missingComponent === 'fmt' ? 'rustfmt' : 'clippy'} is not installed`;
      assert.ok(output.includes(`gate: ERROR: ${message}`), output);
      assert.doesNotMatch(output, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
    });
  }

  test('all prerequisites reach the build checks', () => gateCase({ ready: true }));

  for (const missingTool of tools) test(`missing tool: ${missingTool}`, () => gateCase({ missingTool }));
  for (const missingTarget of targets) test(`missing target: ${missingTarget}`, () => gateCase({ missingTarget }));
  test('rustup cannot list targets', () => gateCase({ rustupFails: true }));
  for (const missingModule of ['FFI::Platypus', 'Test2::V0', 'pytest']) {
    test(`missing module: ${missingModule}`, () => gateCase({ missingModule }));
  }
  for (const missingComponent of ['fmt', 'clippy']) {
    test(`missing component: ${missingComponent}`, () => gateCase({ missingComponent }));
  }
  test('gate and setup have valid shell syntax', () => {
    for (const name of ['tools/gate.sh', '.github/workflows/gate-setup.sh']) {
      const result = spawnSync('/bin/bash', ['-n', join(root, name)], { encoding: 'utf8', timeout: 5000 });
      assert.equal(result.status, 0, result.stderr);
    }
  });
  test('only repository-presence guards can skip a gate check', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const skips = gate.split('\n').filter((line) => line.includes('SKIPPED:'));
    assert.equal(skips.length, 5);
    for (const line of skips) {
      assert.match(line, /SKIPPED: (no C files|no JavaScript files|excel\/(tools\/addin\.mjs|manifest\.xml) is not present)/);
    }
    assert.doesNotMatch(gate, /\bhave(?:_go)?\b|xll_ready|if .*command -v|if .*rustup target/);
  });
  test('release CI sets up and tests prerequisites before running the plain gate', () => {
    const workflow = readFileSync(join(here, 'release-ci.yml'), 'utf8');
    const gateJob = workflow.slice(workflow.indexOf('  gate:'), workflow.indexOf('  native:'));
    assert.match(gateJob, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh\n/);
    assert.equal(checkWorkflows(here), 0);
  });
  test('push and pull request CI runs the configured gate', () => {
    const workflow = readFileSync(join(here, 'ci.yml'), 'utf8');
    assert.match(workflow, /^name: gate\non: \[push, pull_request\]\n/);
    assert.match(workflow, /permissions:\n  contents: read\n/);
    assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04\n/);
    assert.match(workflow, /toolchain: 1\.100\.1\n          components: clippy, rustfmt/);
    assert.match(workflow, /node-version: 22/);
    assert.match(workflow, /go-version: '1\.26\.11'\n          cache: false/);
    assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh\n/);
    assert.equal(checkWorkflows(here), 0);
  });
  function releaseFilesCase(change, valid) {
    sandbox((folder) => {
      const files = {
        citation: readFileSync(join(root, 'CITATION.cff'), 'utf8'),
        zenodo: JSON.parse(readFileSync(join(root, '.zenodo.json'), 'utf8')),
      };
      change(files);
      writeFileSync(join(folder, 'CITATION.cff'), files.citation);
      writeFileSync(join(folder, '.zenodo.json'), JSON.stringify(files.zenodo));
      const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
      const marker = 'step "release files: CITATION.cff and .zenodo.json"\n';
      assert.ok(gate.includes(marker), 'release-file gate step must exist');
      const start = gate.indexOf(marker) + marker.length;
      const end = gate.indexOf('\nstep ', start);
      assert.ok(end > start, 'release-file step must precede another gate step');
      const result = spawnSync('/bin/bash', ['-euc', gate.slice(start, end)], {
        cwd: folder, encoding: 'utf8', timeout: 5000,
      });
      assert.equal(result.error, undefined);
      if (valid) assert.equal(result.status, 0, result.stderr);
      else {
        assert.notEqual(result.status, 0, result.stdout);
        assert.match(result.stderr, /release files:/);
      }
    });
  }
  test('real release files pass the gate step', () => releaseFilesCase(() => {}, true));
  for (const field of ['doi', 'publication_date']) {
    test(`Zenodo rejects filled ${field}`, () => releaseFilesCase((files) => {
      files.zenodo[field] = 'filled';
    }, false));
  }
  test('Zenodo rejects a filled creator orcid', () => releaseFilesCase((files) => {
    files.zenodo.creators.push({ name: 'Example', orcid: 'filled' });
  }, false));
  for (const field of ['orcid', 'doi', 'date-released']) {
    test(`CITATION rejects filled ${field}`, () => releaseFilesCase((files) => {
      files.citation += `\n${field}: "filled"\n`;
    }, false));
  }
  test('CITATION accepts explicitly empty owner fields', () => releaseFilesCase((files) => {
    files.citation += '\norcid: ""\ndoi: ""\ndate-released: ""\n';
  }, true));
  for (const [name, change] of [
    ['title mismatch', (files) => { files.zenodo.title = 'other'; }],
    ['Zenodo license', (files) => { files.zenodo.license = 'other'; }],
    ['CITATION license', (files) => { files.citation = files.citation.replace('MIT OR Apache-2.0', 'other'); }],
    ['CITATION version', (files) => { files.citation = files.citation.replace('cff-version: 1.2.0', 'cff-version: 1.1.0'); }],
  ]) {
    test(`release files reject ${name}`, () => releaseFilesCase(change, false));
  }
  for (const [name, contents, status] of [
    ['unpinned action', '      - uses: actions/checkout@v4\n', 1],
    ['pinned action', '      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n', 0],
    ['empty workflow folder', '', 0],
  ]) {
    test(name, () => sandbox((folder) => {
      if (contents) writeFileSync(join(folder, 'test.yml'), contents);
      const result = spawnSync(process.execPath, [fileURLToPath(import.meta.url), '--check-workflows', folder], { encoding: 'utf8', timeout: 5000 });
      assert.equal(result.status, status, result.stderr);
    }));
  }
}
