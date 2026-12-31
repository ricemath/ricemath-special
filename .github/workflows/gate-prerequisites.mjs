import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../..');
const tools = 'c++ cargo cc clang-tidy cppcheck g++ gcc gnat gnatcheck gnatformat gnatprove go gofumpt goimports golangci-lint gprbuild mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc'.split(' ');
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
  // The gate image of ci.yml carries every tool; gate-setup.sh only fetches crates of this repository.
  const digest = 'ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9';
  test('gate-setup.sh installs no tool', () => {
    const setup = readFileSync(join(here, 'gate-setup.sh'), 'utf8');
    for (const line of setup.split('\n').map((text) => text.trim()).filter((text) => text && !text.startsWith('#'))) {
      assert.match(line, /^(?:set -euo pipefail|cd "\$\(dirname "\$0"\)\/\.\.\/\.\."|for lock in \$\(git ls-files '\*Cargo\.lock'\); do|folder=\$\(dirname "\$lock"\)|cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"|done|do|#!\/usr\/bin\/env bash)$/, line);
    }
    const commands = setup.split('\n').filter((line) => !line.startsWith('#')).join('\n');
    assert.doesNotMatch(commands, /apt-get|apt |npm |pip install|python3 -m pip|go install|rustup|sudo|cargo install|curl |wget /);
    assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
  });
  test('the gate job uses the gate image by its sha256 digest', () => {
    const workflow = readFileSync(join(here, 'ci.yml'), 'utf8');
    assert.match(workflow, new RegExp(`\\n    container:\\n      image: ghcr\\.io/ricemath/ricemath-gate@sha256:${digest}\\n`));
    assert.doesNotMatch(workflow, /ricemath-gate:|ricemath-gate@sha256:(?!ad930e5e)/);
  });
  test('the gate checkout has fetch-depth 0 and marks the workspace safe for git', () => {
    const workflow = readFileSync(join(here, 'ci.yml'), 'utf8');
    assert.match(workflow, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/);
    assert.match(workflow, /- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/);
  });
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
  test('Given release-ci.yml, when read, then native, Alpine and emulated test the unpacked package', () => {
    const release = readFileSync(join(here, 'release-ci.yml'), 'utf8');
    const job = (name) => {
      const start = release.indexOf(`\n  ${name}:`);
      assert.ok(start >= 0, `job ${name}`);
      const next = release.slice(start + 1).search(/\n  [a-z]+:\n/);
      return next < 0 ? release.slice(start) : release.slice(start, start + 1 + next);
    };
    const native = job('native');
    const musl = job('musl');
    const emulated = job('emulated');
    for (const [name, text] of [['native', native], ['musl', musl], ['emulated', emulated]]) {
      assert.match(text, /cargo package --no-verify --allow-dirty --locked --config "\$LIB_CORE_PATCH"/, name);
      assert.match(text, /-\[0-9\]\*\.crate/, `${name}: one .crate file`);
      assert.match(text, /cp -R vendor\/generated\/num-core/, name);
      assert.match(text, /only for this test/, name);
    }
    assert.match(release, /LIB_CORE_PATCH: 'patch\.crates-io\.ricemath-core\.path="vendor\/generated\/num-core"'/);
    assert.match(native, /--workspace --exclude "\$LIB_CRATE"/);
    assert.match(native, /cygpath -u/);
    assert.match(native, /cargo test --release --config/);
    assert.match(musl, /--workspace --exclude "\$LIB_CRATE"/);
    assert.match(musl, /\$\{CARGO_TARGET_DIR:-target\}\/package/);
    assert.match(emulated, /cross test --release --target \$\{\{ matrix\.target \}\}/);
    assert.match(emulated, /CROSS_CONFIG="\$GITHUB_WORKSPACE\/\.github\/cross\.toml"/);
    const cross = readFileSync(join(here, '..', 'cross.toml'), 'utf8');
    const targets = [...release.matchAll(/^ {10}- ([a-z0-9_]+-unknown-linux-gnu\w*)$/gm)].map((m) => m[1]);
    assert.equal(targets.length, 5);
    for (const target of targets) assert.ok(cross.includes(`[target.${target}]`), target);
    for (const target of ['s390x-unknown-linux-gnu', 'powerpc64le-unknown-linux-gnu']) {
      assert.match(cross, new RegExp(`\\[target\\.${target}\\]\\nrunner = "native"`));
    }
  });
  test('Given platform workflows, when checked, then templates and local replay are present', () => {
    const release = readFileSync(join(here, 'release-ci.yml'), 'utf8');
    for (const job of ['native', 'musl', 'emulated']) assert.ok(release.includes(`\n  ${job}:`));
    assert.match(release, /tags: \['v\*'\]/);
    assert.match(release, /workflow_dispatch:/);
    assert.match(release, /windows-11-arm/);
    for (const name of ['release-ci.yml', 'c-release.yml']) {
      const template = readFileSync(join(root, 'docs/sources/ci-template', name), 'utf8')
        .replaceAll('ricemath-roots', 'ricemath-special')
        .replaceAll('ricemath_roots', 'ricemath_special')
        .replaceAll('pyrmathroots', 'pyrmathspecial')
        .replaceAll('catalog_results', 'fixture_results');
      // This library also packs the optional uncertainty header; the shared template does not.
      // This library builds the C library before the Rust tests that read its SONAME (native and musl jobs),
      // so that the soname test is not skipped for lack of a file; the shared template builds it after them.
      const moveSonameBuild = (text) => text
        .replace('      - run: cargo fetch --locked\n      - run: cargo test --release --locked --workspace --exclude "$LIB_CRATE"\n', '      - run: cargo fetch --locked\n      - name: Build the C library for the SONAME tests\n        run: cargo build --release --locked -p "$LIB_CAPI_PACKAGE"\n      - run: cargo test --release --locked --workspace --exclude "$LIB_CRATE"\n')
        .replace("      - name: Build the C library\n        if: hashFiles('capi/tests/smoke.c') != ''\n        run: cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"\n", '')
        .replace('              cargo fetch --locked\n              cargo test --release --locked --workspace --exclude "$LIB_CRATE"\n', '              cargo fetch --locked\n              cargo build --release --locked -p "$LIB_CAPI_PACKAGE"\n              cargo test --release --locked --workspace --exclude "$LIB_CRATE"\n')
        .replace('              cargo build --release --locked -p "$LIB_CAPI_PACKAGE"\n            \'\n', '            \'\n');
      const uncertain = name !== 'c-release.yml' ? moveSonameBuild(template) : template
        .replace('  LIB_HEADER: ricemath_special.h\n', '  LIB_HEADER: ricemath_special.h\n  LIB_HEADER_UNCERTAIN: ricemath_special_uncertain.h\n')
        .replace('          cp capi/include/"$LIB_HEADER" "$package/include/"\n', '          cp capi/include/"$LIB_HEADER" "$package/include/"\n          cp capi/include/"$LIB_HEADER_UNCERTAIN" "$package/include/"\n')
        .replace('          if [[ "$TARGET" != x86_64-apple-darwin ]]; then\n            target/capi-smoke-static\n', '          cc -std=c99 -Wall -Wextra -Werror -pedantic "${flags[@]}" -I "$PACKAGE/include" capi/examples/uncertain_note.c "$PACKAGE/lib/$STATIC" "${libs[@]}" -o target/capi-uncertain-static\n          if [[ "$TARGET" != x86_64-apple-darwin ]]; then\n            target/capi-uncertain-static\n            target/capi-smoke-static\n')
        .replace('            grep -q "include/$LIB_HEADER" listing.txt\n', '            grep -q "include/$LIB_HEADER" listing.txt\n            grep -q "include/$LIB_HEADER_UNCERTAIN" listing.txt\n');
      const actual = readFileSync(join(here, name), 'utf8');
      if (name !== 'c-release.yml') {
        assert.equal(actual, uncertain);
      } else {
        // The levels and Windows on ARM64 differ from the shared template after the env block;
        // the header and env block must still equal it, apart from the two replay names.
        const head = (text) => text.split('\njobs:\n')[0]
          .replace('  LIB_WASM_PACKAGE: ricemath-special-wasm\n  LIB_REPLAY_EXAMPLE: fixture_results\n', '');
        assert.equal(head(actual), head(uncertain));
      }
    }
    const wheels = readFileSync(join(here, 'wheels.yml'), 'utf8');
    assert.match(wheels, /manylinux2014_i686/);
    assert.match(wheels, /windows-arm64/);
    assert.match(wheels, /python -m maturin build --release --locked/);
    assert.match(wheels, /test_replay\.py/);
    assert.match(wheels, /test_pyo3_wheel\.py/);
    assert.doesNotMatch(wheels, /catalog|wheel_replay\.py|pyrmathroots/);
    assert.equal(checkWorkflows(here), 0);
    for (const name of readdirSync(here).filter((name) => name.endsWith('.yml'))) {
      const workflow = readFileSync(join(here, name), 'utf8');
      assert.doesNotMatch(workflow, /uses:.*\.github\/workflows\//);
      assert.doesNotMatch(workflow, /macos-1[34](?![0-9])|-march=native|target-cpu=native/);
    }
  });
  test('Given Maven workflow, when checked, then tags alone publish and every native platform is replayed', () => {
    const workflow = readFileSync(join(here, 'maven.yml'), 'utf8');
    assert.match(workflow, /tags: \['v\*'\]/);
    assert.match(workflow, /workflow_dispatch:/);
    assert.match(workflow, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
    assert.match(workflow, /environment: maven-central/);
    assert.match(workflow, /needs: replay/);
    assert.match(workflow, /MAVEN_CENTRAL_USERNAME/);
    assert.match(workflow, /MAVEN_CENTRAL_PASSWORD/);
    assert.match(workflow, /MAVEN_GPG_KEY/);
    assert.match(workflow, /MAVEN_GPG_PASSPHRASE/);
    assert.match(workflow, /Missing Maven Central secret/);
    assert.match(workflow, /already exists on Maven Central/);
    assert.match(workflow, /-Pcentral/);
    assert.match(workflow, /-Djava.library.path=/);
    assert.match(workflow, /com.ricemath.special.BindingTest/);
    const cRelease = readFileSync(join(here, 'c-release.yml'), 'utf8');
    // Windows on ARM64 and the processor-level entries are not Maven platforms.
    const targets = [...cRelease.matchAll(/- target: (\S+)\n\s+os: (\S+)\n(?:\s+\S+: \S+\n)*?\s+level: baseline/g)]
      .filter(([, target]) => target !== 'aarch64-pc-windows-msvc');
    for (const [, target, os] of targets) {
      assert.ok(workflow.includes(`target: ${target}\n            os: ${os}`));
    }
    assert.equal(targets.length, 5);
    assert.equal(checkWorkflows(here), 0);
    assert.doesNotMatch(workflow, /uses:.*(?:ricemath\/|\.github\/workflows\/)/);
  });
  for (const mode of ['present', 'absent', 'server-error', 'tag-mismatch']) {
    test(`Maven Central preflight: ${mode}`, () => {
      const workflow = readFileSync(join(here, 'maven.yml'), 'utf8');
      const block = workflow.split("          python3 - <<'PY'\n")[1].split('\n          PY')[0]
        .split('\n').map((line) => line.slice(10)).join('\n');
      sandbox((folder) => {
        const output = join(folder, 'output');
        const version = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version = "([^"]+)"/m)[1];
        const harness = `
import io, os, urllib.error, urllib.request
from unittest.mock import patch
os.environ['GITHUB_OUTPUT'] = ${JSON.stringify(output)}
os.environ['GITHUB_REF_NAME'] = ${JSON.stringify(mode === 'tag-mismatch' ? 'vwrong' : `v${version}`)}
def respond(*args, **kwargs):
    if ${JSON.stringify(mode)} == 'absent':
        raise urllib.error.HTTPError('url', 404, 'missing', {}, None)
    if ${JSON.stringify(mode)} == 'server-error':
        raise urllib.error.HTTPError('url', 503, 'unavailable', {}, None)
    return io.BytesIO(b'present')
with patch('urllib.request.urlopen', respond):
    exec(${JSON.stringify(block)})
`;
        const result = spawnSync('python3', ['-I', '-c', harness], { cwd: root, encoding: 'utf8', timeout: 5000 });
        if (mode === 'present' || mode === 'absent') {
          assert.equal(result.status, 0, result.stderr);
          assert.equal(readFileSync(output, 'utf8'), `exists=${mode === 'present'}\n`);
          if (mode === 'present') assert.match(result.stdout, /already exists on Maven Central/);
        } else {
          assert.notEqual(result.status, 0);
          assert.match(result.stderr, mode === 'tag-mismatch' ? /Tag must equal/ : /503/);
        }
      });
    });
  }
  test('Maven publishing stops before invoking Maven when a secret is missing', () => {
    const workflow = readFileSync(join(here, 'maven.yml'), 'utf8');
    const check = workflow.split('          for key in MAVEN_CENTRAL_USERNAME')[1].split('          mkdir -p')[0];
    const result = spawnSync('/bin/bash', ['--noprofile', '--norc', '-euc', `for key in MAVEN_CENTRAL_USERNAME${check}`], {
      env: { PATH: process.env.PATH, HOME: root, BASH_ENV: '/dev/null' }, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 1);
    assert.match(result.stderr, /Missing Maven Central secret: MAVEN_CENTRAL_USERNAME/);
  });
  test('push and pull request CI runs the configured gate', () => {
    const workflow = readFileSync(join(here, 'ci.yml'), 'utf8');
    assert.match(workflow, /^name: gate\non:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n/);
    assert.match(workflow, /permissions:\n  contents: read\n/);
    assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04\n/);
    assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh\n[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs\n[\s\S]*run: nice -n 10 tools\/gate\.sh\n$/);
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
  function packageList() {
    const manifest = readFileSync(join(root, 'Cargo.toml'), 'utf8');
    const block = manifest.slice(manifest.indexOf('\ninclude = ['), manifest.indexOf('\n]', manifest.indexOf('\ninclude = [')));
    const patterns = [...block.matchAll(/"\/([^"]+)"/g)].map((match) => match[1]);
    assert.ok(patterns.includes('src/**') && patterns.includes('Cargo.toml'), 'Cargo.toml include list must exist');
    const tracked = spawnSync('git', ['-C', root, 'ls-files'], { encoding: 'utf8', timeout: 5000 });
    assert.equal(tracked.status, 0, tracked.stderr);
    const excluded = [...block.matchAll(/"!\/([^"]+)"/g)].map((match) => match[1]);
    const files = tracked.stdout.split('\n').filter((path) => path && !excluded.includes(path) && patterns.some((pattern) =>
      pattern.endsWith('/**') ? path.startsWith(pattern.slice(0, -2)) : path === pattern));
    return [...files, 'Cargo.toml.orig', 'Cargo.lock', '.cargo_vcs_info.json'];
  }
  function packageCase(list, cargoStatus = 0) {
    let result;
    sandbox((folder) => {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      writeFileSync(join(folder, 'list.txt'), `${list.join('\n')}\n`);
      writeFileSync(join(bin, 'cargo'), `#!/bin/bash\n[ "$*" = "package --list --allow-dirty --offline" ] || exit 70\ncat '${join(folder, 'list.txt')}'\nexit ${cargoStatus}\n`, { mode: 0o755 });
      const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
      const marker = 'step "crates.io package: file list and size"\n';
      assert.ok(gate.includes(marker), 'crates.io package gate step must exist');
      assert.ok(gate.indexOf(marker) > gate.indexOf('step "release files: CITATION.cff and .zenodo.json"'));
      const start = gate.indexOf(marker) + marker.length;
      const end = gate.indexOf('\nstep ', start);
      assert.ok(end > start, 'crates.io package step must precede another gate step');
      result = spawnSync('/bin/bash', ['-euc', gate.slice(start, end)], {
        cwd: root, encoding: 'utf8', timeout: 120000, env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
      });
      assert.equal(result.error, undefined);
    });
    return result;
  }
  test('crates.io package: the list of this repository passes', () => {
    const result = packageCase(packageList());
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
  });
  test('crates.io package: an extra path fails and is named', () => {
    const result = packageCase([...packageList(), 'tools/gate.sh']);
    assert.notEqual(result.status, 0, result.stdout);
    assert.match(result.stderr, /crates\.io package: path not allowed in the package: tools\/gate\.sh/);
  });
  test('crates.io package: a list without LICENSE-MIT fails', () => {
    const result = packageCase(packageList().filter((path) => path !== 'LICENSE-MIT'));
    assert.notEqual(result.status, 0, result.stdout);
    assert.match(result.stderr, /crates\.io package: required file missing from the package: LICENSE-MIT/);
  });
  test('crates.io package: a failing cargo fails', () => {
    const result = packageCase(packageList(), 1);
    assert.notEqual(result.status, 0, result.stdout);
    assert.match(result.stderr, /crates\.io package: cargo package --list failed/);
  });
  // Release workflow contract: a pushed v* tag publishes through trusted publishing (OpenID Connect),
  // a manual start runs the check job only, and no stored secret reaches the publish step.
  function checkReleaseWorkflow(workflow) {
    assert.match(workflow, /\nname: release\n\non:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n\nenv:\n/);
    assert.doesNotMatch(workflow, /secrets\./);
    assert.doesNotMatch(workflow, /pull_request|schedule/);
    const check = workflow.slice(workflow.indexOf('\n  check:\n'), workflow.indexOf('\n  publish-crate:\n'));
    const publish = workflow.slice(workflow.indexOf('\n  publish-crate:\n'));
    assert.ok(check.length > 0 && publish.length > 0);
    assert.doesNotMatch(check, /tools\/gate\.sh/);
    assert.doesNotMatch(check, /id-token|environment:/);
    assert.match(check, /\(cd \"\$dir\" && cargo fetch --locked\)[\s\S]*run: cargo test --workspace --locked --release\n[\s\S]*run: cargo package --locked\n$/);
    assert.match(publish, /\n    needs: check\n    if: startsWith\(github\.ref, 'refs\/tags\/v'\)\n    runs-on: ubuntu-24\.04\n    environment: crates-io\n    permissions:\n      contents: read\n      id-token: write\n/);
    assert.match(publish, /id: exists[\s\S]*curl -sf "https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}"/);
    const publishSteps = publish.split(/^      - /m).slice(1)
      .filter((step) => /^run: cargo publish --locked\n/.test(step));
    assert.equal(publishSteps.length, 1);
    assert.match(publishSteps[0], /^run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n$/);
    assert.equal([...workflow.matchAll(/CARGO_REGISTRY_TOKEN/g)].length, 1);
    for (const line of workflow.split('\n').filter((text) => /^\s*-?\s*uses:/.test(text))) {
      assert.match(line, /@[a-f0-9]{40} # \S+$/);
    }
  }
  test('release workflow: tag trigger, trusted publishing only in the publish job', () => {
    checkReleaseWorkflow(readFileSync(join(here, 'release.yml'), 'utf8'));
  });
  const releaseMutations = [
    ['a stored secret in the publish step', (w) => w.replace('${{ steps.auth.outputs.token }}', '${{ secrets.CARGO_REGISTRY_TOKEN }}')],
    ['id-token write moved to the check job', (w) => w
      .replace('      contents: read\n      id-token: write\n', '      contents: read\n')
      .replace('jobs:\n  check:\n    runs-on: ubuntu-24.04\n', 'jobs:\n  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n')],
    ['the environment removed', (w) => w.replace('    environment: crates-io\n', '')],
    ['the full gate run in the check job', (w) => w.replace('      - run: cargo package --locked\n', '      - run: nice -n 10 tools/gate.sh\n      - run: cargo package --locked\n')],
  ];
  for (const [name, mutate] of releaseMutations) {
    test(`release workflow rejects ${name}`, () => {
      const workflow = readFileSync(join(here, 'release.yml'), 'utf8');
      const mutated = mutate(workflow);
      assert.notEqual(mutated, workflow, 'the mutation must change the file');
      assert.throws(() => checkReleaseWorkflow(mutated), assert.AssertionError);
    });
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
  // Same pattern as the retired-runner step of tools/gate.sh: grep exit 0 means a retired runner is named.
  // Runner names are split in two so this file does not itself name a retired runner.
  const retired13 = 'macos-' + '13';
  const retired14 = 'macos-' + '14';
  for (const [name, runner, status] of [
    ['first retired runner fails the runner check', retired13, 0],
    ['second retired runner fails the runner check', retired14, 0],
    ['current runner macos-15 passes the runner check', 'macos-15', 1],
    ['current runner macos-15-intel passes the runner check', 'macos-15-intel', 1],
  ]) {
    test(name, () => sandbox((folder) => {
      writeFileSync(join(folder, 'wheels.yml'), `    runs-on: ${runner}\n`);
      const result = spawnSync('grep', ['-rnE', 'macos-1[34]([^0-9]|$)', folder], { encoding: 'utf8', timeout: 5000 });
      assert.equal(result.status, status, result.stdout);
    }));
  }
}
