//! Fixture copies remain synchronized after generator lint formatting.

use std::process::Command;

#[test]
fn given_stale_go_manifest_when_lint_format_runs_then_fixture_copies_match() {
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import hashlib
import pathlib
import subprocess
import tempfile

root = pathlib.Path.cwd()
with tempfile.TemporaryDirectory() as directory:
    checkout = pathlib.Path(directory)
    for relative in (
        'tools/oracle/gen_fixtures.py', 'tools/oracle/formulas.py',
        'tools/oracle/mirror.py', 'src/generated/consts.rs',
        'tests/fixtures/MANIFEST', 'tests/fixtures/values.tsv',
        'tests/fixtures/values_f32.tsv', 'go/testdata/fixtures/MANIFEST',
        'go/testdata/fixtures/values.tsv', 'go/testdata/fixtures/values_f32.tsv',
    ):
        target = checkout / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes((root / relative).read_bytes())
    copied = checkout / 'go/testdata/fixtures'
    (copied / 'MANIFEST').write_text('stale manifest\n')
    fixtures = checkout / 'tests/fixtures'
    before = {name: (fixtures / name).read_bytes()
              for name in ('values.tsv', 'values_f32.tsv')}
    command = ['python3', '-I', str(checkout / 'tools/oracle/gen_fixtures.py'),
               '--lint-format']
    subprocess.run(command, check=True)
    for name in ('MANIFEST', 'values.tsv', 'values_f32.tsv'):
        assert (copied / name).read_bytes() == (fixtures / name).read_bytes(), name
    for name, data in before.items():
        assert (fixtures / name).read_bytes() == data, name
    manifest = (fixtures / 'MANIFEST').read_bytes()
    subprocess.run(command, check=True)
    assert (fixtures / 'MANIFEST').read_bytes() == manifest
    assert (copied / 'MANIFEST').read_bytes() == manifest
    for line in manifest.decode().splitlines():
        if line and not line.startswith('#'):
            digest, _, relative = line.split(None, 2)
            assert hashlib.sha256((checkout / relative).read_bytes()).hexdigest() == digest
    (fixtures / 'values.tsv').write_bytes(before['values.tsv'] + b'changed\n')
    rejected = subprocess.run(command, capture_output=True, check=False)
    assert rejected.returncode != 0
    assert b'fixture changed before formatting' in rejected.stderr
    assert (copied / 'values.tsv').read_bytes() == before['values.tsv']
    assert (copied / 'MANIFEST').read_bytes() == manifest
",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 must start");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
