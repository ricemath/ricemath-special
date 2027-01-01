//! Regression coverage for spec and fixture checker diagnostics after lint cleanup.

use std::process::Command;

#[test]
fn given_tuple_uncertainty_forms_when_c_coverage_checked_then_scalar_abi_limits_are_explicit() {
    python(
        r"
import runpy
tool = runpy.run_path('tools/check_capi_uncertain.py')
exceptions = tool['EXCEPTIONS']
assert set(exceptions) == {
    'airy', 'airy_scaled', 'bessel_ik_nu', 'bessel_jy_nu',
    'erf_complex', 'erfc_complex', 'erfi_complex', 'faddeeva_w', 'fresnel',
    'hyp1f1_regularized', 'sin_cos_integral',
    'logsumexp', 'logsumexp_weighted',
}
assert not tool['bad_exceptions'](exceptions)
for name, reason in exceptions.items():
    if name in {'logsumexp', 'logsumexp_weighted'}:
        assert 'Variable-length measured inputs' in reason and 'caller-owned scratch' in reason
        assert 'fixed number of scalar measured parameters' in reason
        if name == 'logsumexp_weighted':
            assert 'weights' in reason and 'exact sign output' in reason
        continue
    if name == 'hyp1f1_regularized':
        assert 'only x with exact a and b' in reason and 'every real parameter' in reason
        continue
    assert 'correlated outputs' in reason and 'one scalar output' in reason, reason
assert tool['main']() == 0
",
    );
}

#[test]
fn given_tuple_exceptions_when_scalar_c_call_removed_then_coverage_still_fails() {
    python(
        r"
import runpy
tool = runpy.run_path('tools/check_capi_uncertain.py')
names = {
    'airy', 'airy_scaled', 'bessel_ik_nu', 'bessel_jy_nu', 'bessel_i_nu',
    'erf_complex', 'erfc_complex', 'erfi_complex', 'faddeeva_w', 'fresnel',
    'hyp1f1_regularized', 'sin_cos_integral',
    'logsumexp', 'logsumexp_weighted',
}
plain = ''.join(f'int32_t rm_special_{name}(void);\n' for name in names)
header = 'int32_t rm_special_bessel_i_nu_u(rm_measured x);\n'
check = tool['check']
exceptions = tool['EXCEPTIONS']
assert check(names, plain, header, exceptions) == []
assert check(names, plain, '', exceptions) == ['no _u or _propagate C call: bessel_i_nu']
for name in exceptions:
    remaining = {key: reason for key, reason in exceptions.items() if key != name}
    assert check(names, plain, header, remaining) == [f'no _u or _propagate C call: {name}']
",
    );
}

fn python(script: &str) {
    let output = match Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn given_gate_checkers_when_linted_then_no_baseline_exemptions_are_needed() {
    // Check the production configuration contract without launching host Ruff.
    python(
        r"
import pathlib
import runpy
from unittest.mock import patch
check = runpy.run_path('tools/lint/check_lints.py')['check_configuration']
errors = []
with patch('subprocess.run', side_effect=AssertionError('must not launch Ruff')):
    check(lambda path: pathlib.Path(path).read_text(encoding='utf-8'),
          lambda path, message: errors.append((path, message)))
assert not errors, errors
",
    );
}

#[test]
fn given_lint_baseline_when_exemptions_are_added_then_regression_rejects_them() {
    python(
        r##"
import pathlib
import runpy
from unittest.mock import patch
check = runpy.run_path("tools/lint/check_lints.py")["check_configuration"]
where = "tools/lint/ruff-baseline.toml"
baseline = pathlib.Path(where).read_text(encoding="utf-8")
for addition in (
    '"tools/check_specs.py" = ["ALL"]',
    '"tools/check_fixtures.py" = ["D103"]',
    '"tools/*.py" = ["ALL"]',
    '\n[lint]\nignore = ["ALL"]',
):
    errors = []
    def read(path):
        return baseline + "\n" + addition if path == where else pathlib.Path(path).read_text()
    with patch("subprocess.run", side_effect=AssertionError("must not launch Ruff")):
        check(read, lambda path, message: errors.append((path, message)))
    assert errors == [(where, "configuration differs from lint standard v1")], errors
errors = []
check(lambda path: "# baseline\n" + baseline + "\n# no exemptions\n"
      if path == where else pathlib.Path(path).read_text(),
      lambda path, message: errors.append((path, message)))
assert not errors, errors
"##,
    );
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
fn given_pyproject_version_differs_from_cargo_when_checked_then_version_check_fails() {
    python(
        r#"
import runpy
check = runpy.run_path('tools/check_version.py')['check_versions']
cargo = '[package]\nname = "probe"\nversion = "1.2.3"\n'
assert check(cargo, '[project]\nname = "probe"\nversion = "1.2.3"\n') == []
errors = check(cargo, '[project]\nname = "probe"\nversion = "1.2.4"\n')
assert errors == ['version: python/pyproject.toml has 1.2.4, the root Cargo.toml has 1.2.3'], errors
assert len(check(cargo, '[project]\nname = "probe"\n')) == 1
assert len(check('[workspace]\n', '[project]\nversion = "1.2.3"\n')) == 1
assert len(check('not toml = = 1', '[project]\nversion = "1.2.3"\n')) == 1
"#,
    );
}

#[test]
fn given_repository_when_version_check_runs_then_pyproject_and_cargo_agree() {
    // The head must state one version: the Python package follows the crate.
    python("import runpy; runpy.run_path('tools/check_version.py', run_name='__main__')");
    let read = |path: &str| {
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
            .expect("read version file")
    };
    let cargo = read("Cargo.toml");
    assert!(
        !cargo.contains("\npublish = false"),
        "root Cargo.toml has no publish = false guard after the release"
    );
    let version = format!("\nversion = \"{}\"\n", env!("CARGO_PKG_VERSION"));
    for path in [
        "capi/Cargo.toml",
        "wasm/Cargo.toml",
        "python/pyo3/Cargo.toml",
        "python/pyproject.toml",
    ] {
        assert!(
            read(path).contains(&version),
            "{path} states the crate version"
        );
    }
    let citation = format!("\nversion: {}\n", env!("CARGO_PKG_VERSION"));
    assert!(
        read("CITATION.cff").contains(&citation),
        "CITATION.cff states the crate version"
    );
}

#[test]
fn given_repository_when_checkers_run_then_specs_and_fixture_digests_pass() {
    python(
        "import runpy; runpy.run_path('tools/check_specs.py', run_name='__main__'); \
         runpy.run_path('tools/check_fixtures.py', run_name='__main__')",
    );
}

#[test]
fn given_consolidated_c_exports_when_bessel_generator_checked_then_headers_are_current() {
    let output = Command::new("python3")
        .args(["-I", "tools/gen_capi_bessel.py", "--check"])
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

#[test]
fn given_consolidated_bessel_exports_when_header_is_stale_then_legacy_check_fails() {
    python(
        r"
import pathlib
import runpy
import sys
from contextlib import redirect_stdout
from io import StringIO
from unittest.mock import patch

main = runpy.run_path('tools/gen_capi_bessel.py')['main']
read_text = pathlib.Path.read_text
header = pathlib.Path('capi/include/ricemath_special.h').resolve()

def stale(path, *args, **kwargs):
    text = read_text(path, *args, **kwargs)
    if path.resolve() == header:
        assert 'rm_special_bessel_j_nu(' in text
        return text.replace('rm_special_bessel_j_nu(', 'removed_bessel_j_nu(')
    return text

output = StringIO()
with patch.object(sys, 'argv', ['tools/gen_capi_bessel.py', '--check']), \
     patch.object(pathlib.Path, 'read_text', stale), redirect_stdout(output):
    assert main() == 1
assert 'stale: capi/include/ricemath_special.h' in output.getvalue(), output.getvalue()
",
    );
}

#[test]
fn given_bessel_generator_compatibility_entry_when_gate_runs_then_check_is_retained() {
    let gate = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/gate.sh"))
        .expect("read gate");
    assert!(
        gate.lines()
            .any(|line| line == "python3 -I tools/gen_capi_bessel.py --check"),
        "the gate must run the Bessel generator compatibility check"
    );
}

#[test]
fn given_stale_go_manifest_when_lint_format_runs_then_fixture_copies_match() {
    python(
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
    );
}

#[test]
fn given_function_texts_when_read_then_all_requested_names_have_short_distinct_paragraphs() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("docs/pages/plain-words/part-1.md"))
        .expect("read plain words page");
    let expected: std::collections::BTreeSet<_> = [
        "status_code",
        "function_info",
        "function_id",
        "call_batch",
        "call_batch_f32",
        "beta_inc_c",
        "f_cdf",
        "f_sf",
        "binomial_cdf",
        "expint_en",
        "polygamma",
        "hurwitz_zeta",
        "zeta",
        "zetac",
        "dilog",
        "dirichlet_eta",
        "logsumexp_weighted",
        "struve_h0",
        "struve_h1",
        "struve_l0",
        "struve_l1",
    ]
    .into_iter()
    .collect();
    let mut names = std::collections::BTreeSet::new();
    let mut paragraphs = std::collections::BTreeSet::new();
    for section in page.split("\n### ").skip(1) {
        let (name, body) = section.split_once('\n').expect("heading and body");
        assert!(names.insert(name), "repeated heading: {name}");
        let text = body
            .trim()
            .strip_prefix("**In plain words:** ")
            .expect("paragraph label");
        assert!(!text.contains('\n'), "one paragraph for {name}");
        assert!(
            (1..=45).contains(&text.split_whitespace().count()),
            "{name}"
        );
        assert!((1..=3).contains(&text.matches('.').count()), "{name}");
        assert!(text.ends_with('.'), "complete sentence for {name}");
        assert!(
            ["Tells ", "Gives ", "Finds ", "Counts ", "Answers "]
                .iter()
                .any(|verb| text.starts_with(verb)),
            "starts with a verb: {name}"
        );
        assert!(
            text.contains(". Use it "),
            "use in a second sentence: {name}"
        );
        assert!(
            text.chars()
                .all(|c| c.is_ascii_alphabetic() || c.is_ascii_whitespace() || ".,'-".contains(c)),
            "no symbols, formulas or numeric literals: {name}"
        );
        assert!(
            paragraphs.insert(text.to_lowercase()),
            "distinct text: {name}"
        );
    }
    assert_eq!(names, expected);
}

#[test]
fn given_plain_words_checker_when_run_then_self_tests_and_repository_pass_and_gate_calls_it() {
    python("import runpy; runpy.run_path('tools/check_plain_words.py', run_name='__main__')");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let part = std::fs::read_to_string(root.join("tools/gate.d/96-plain-words.sh"))
        .expect("read plain words gate step");
    assert!(
        part.lines()
            .any(|line| line == "python3 -I tools/check_plain_words.py")
    );
    let gate = std::fs::read_to_string(root.join("tools/gate.sh")).expect("read gate");
    assert!(gate.contains("for part in tools/gate.d/[0-9][0-9]-*.sh; do"));
    assert!(gate.contains("(. \"./$part\")"));
}
