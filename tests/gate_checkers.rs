//! Regression coverage for spec and fixture checker diagnostics after lint cleanup.

use std::process::Command;

fn baseline_has_no_exemptions(baseline: &str) -> bool {
    baseline
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|line| !line.is_empty())
        .eq(["extend = \"ruff.toml\"", "[lint.extend-per-file-ignores]"])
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
    // The gate runs Ruff and checks its exact baseline. Cargo tests also run in
    // cross-target environments without that host tool, so check the baseline
    // contract here without launching a platform-specific lint executable.
    assert!(baseline_has_no_exemptions(include_str!(
        "../tools/lint/ruff-baseline.toml"
    )));
}

#[test]
fn given_lint_baseline_when_exemptions_are_added_then_regression_rejects_them() {
    let baseline = include_str!("../tools/lint/ruff-baseline.toml");
    for exemption in [
        "\"tools/check_specs.py\" = [\"ALL\"]",
        "\"tools/check_fixtures.py\" = [\"D103\"]",
        "\"tools/*.py\" = [\"ALL\"]",
        "\n[lint]\nignore = [\"ALL\"]",
    ] {
        assert!(
            !baseline_has_no_exemptions(&format!("{baseline}\n{exemption}\n")),
            "accepted exemption: {exemption}"
        );
    }
    assert!(baseline_has_no_exemptions(&format!(
        "# baseline\n{baseline}\n# no exemptions\n"
    )));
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
