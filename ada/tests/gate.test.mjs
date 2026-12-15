import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const gate = resolve('ada/gate.sh');
const tools = ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'gprls'];

function run({ available = [], failing, aunit = true } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'ricemath-ada-gate-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    for (const tool of available) {
      writeFileSync(join(bin, tool), `#!/bin/bash
printf 'CALLED: %s\\n' '${tool}'
${tool === 'gprbuild' ? `case "$*" in
  *tests*) /bin/mkdir -p "$RICEMATH_ADA_OBJ/bin"
  /bin/printf '#!/bin/bash\\necho AUNIT-PASS\\n' > "$RICEMATH_ADA_OBJ/bin/test_runner"
  /bin/chmod +x "$RICEMATH_ADA_OBJ/bin/test_runner" ;;
esac` : ''}
exit ${tool === failing || (tool === 'gprls' && !aunit) ? 1 : 0}
`, { mode: 0o755 });
    }
    return spawnSync('/bin/bash', [gate], {
      cwd: root, env: { PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('a missing Ada tool fails the gate and nothing prints SKIPPED', () => {
  const result = run();
  assert.notEqual(result.status, 0);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
});

test('available Ada tools run the Float and Long_Float harness', () => {
  const result = run({ available: tools });
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
  assert.match(result.stdout, /AUNIT-PASS/);
});

test('missing AUnit fails the gate', () => {
  const result = run({ available: tools, aunit: false });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /aunit/);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
  assert.doesNotMatch(result.stdout, /AUNIT-PASS/);
});

for (const failing of tools.filter((tool) => tool !== 'gprls')) {
  test(`${failing} failure fails the gate`, () => {
    const result = run({ available: tools, failing });
    assert.equal(result.status, 1, result.stderr);
    assert.doesNotMatch(result.stdout, /AUNIT-PASS/);
  });
}
