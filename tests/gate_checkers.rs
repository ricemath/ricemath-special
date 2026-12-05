//! Regression coverage for spec and fixture checker diagnostics after lint cleanup.

use std::process::Command;

#[test]
fn given_no_ruff_on_path_when_checker_regression_runs_then_it_passes() {
    let output = Command::new("python3")
        .args(["-I", "-c", "import sys; print(sys.executable)"])
        .output()
        .expect("locate Python for the restricted tool path");
    assert!(output.status.success(), "{output:?}");
    let executable = String::from_utf8(output.stdout).expect("Python path is UTF-8");
    let directory = std::path::Path::new(executable.trim())
        .parent()
        .expect("Python executable has a parent directory");
    let output = Command::new(std::env::current_exe().expect("locate this test executable"))
        .args([
            "--exact",
            "given_gate_checkers_when_linted_then_no_baseline_exemptions_are_needed",
        ])
        .env("PATH", directory)
        .output()
        .expect("run checker regression with only Python on PATH");
    assert!(output.status.success(), "{output:?}");
}

fn python(script: &str) {
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run isolated checker regression");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn given_gate_checkers_when_linted_then_no_baseline_exemptions_are_needed() {
    let output = Command::new("ruff")
        .args([
            "check",
            "--config",
            "tools/lint/ruff.toml",
            "tools/check_specs.py",
            "tools/check_fixtures.py",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run checker lint regression");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_fixture_headers_and_counts_when_checked_then_diagnostics_preserve_order() {
    python(
        r"
import runpy
check = runpy.run_path('tools/check_fixtures.py')['check_fixture']
errors = []
check(b'', '0', 'probe', errors)
assert errors == [
    'probe: first line is not the generator header',
    'probe: -1 data rows, MANIFEST says 0',
], errors
errors = []
check(b'# generator: tools/oracle/gen_fixtures.py test\ncolumn\nrow\n', '1', 'probe', errors)
assert not errors, errors
check(b'column\nrow\n', '2', 'probe', errors)
assert errors == [
    'probe: first line is not the generator header',
    'probe: 1 data rows, MANIFEST says 2',
], errors
",
    );
}

#[test]
fn given_spec_citations_and_routes_when_checked_then_each_failure_is_reported() {
    python(
        r"
import pathlib
import runpy
check = runpy.run_path('tools/check_specs.py')['check_validation']
where = pathlib.Path('spec/probe.yaml')
errors = []
assert check('  read: via\n', where, errors) == []
assert errors == [
    'spec/probe.yaml: each citation with read: via needs a via: line',
    'spec/probe.yaml: needs the routes O, X and P, each with a test',
], errors
errors = []
check('  read: invalid\n', where, errors)
assert errors[0] == 'spec/probe.yaml: each citation needs read: direct, via or none'
errors = []
text = '  read: via\n  via: source\n'
for route in ('O', 'X', 'P'):
    text += f'  - route: {route}\n    test: tests/probe.rs\n'
assert check(text, where, errors) == ['tests/probe.rs'] * 3
assert not errors, errors
",
    );
}

#[test]
fn given_spec_functions_when_status_checked_then_only_consistent_implementations_need_tests() {
    python(
        r#"
import pathlib
import runpy
check = runpy.run_path('tools/check_specs.py')['check_status']
where = pathlib.Path('spec/probe.yaml')
for status, functions, expected, diagnostic in (
    ('implemented', {'first': 'probe', 'second': 'probe'}, True, None),
    ('planned', {}, False, None),
    ('unknown', {}, False, 'status must be planned or implemented'),
    ('implemented', {'first': 'probe'}, False,
     "only some of ['first', 'second'] exist in src/probe.rs"),
    ('planned', {'first': 'probe', 'second': 'probe'}, False,
     'status planned, but the functions in src/probe.rs exist: True'),
    ('implemented', {'first': 'other'}, False,
     'status implemented, but the functions in src/probe.rs exist: False'),
):
    errors = []
    result = check({'status': status, 'module': 'probe'}, where,
                   ['first', 'second'], functions, errors)
    assert result == expected, (status, result)
    assert errors == ([] if diagnostic is None else [f'{where}: {diagnostic}']), errors
"#,
    );
}

#[test]
fn given_repository_when_checkers_run_then_specs_and_fixture_digests_pass() {
    python(
        "import runpy; runpy.run_path('tools/check_specs.py', run_name='__main__'); \
         runpy.run_path('tools/check_fixtures.py', run_name='__main__')",
    );
}
