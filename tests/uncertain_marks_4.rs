//! Regression checks for the eleven uncertainty decisions in this task.
#![cfg(test)]

#[test]
fn named_functions_have_no_pending_reason() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let lists = root.join("docs/number-forms");
    if !lists.is_dir() {
        eprintln!("number-form lists are absent in the unpacked package");
        return;
    }
    for (module, names) in [
        (
            "bessel",
            &[
                "bessel_i_fill",
                "bessel_ie_fill",
                "bessel_j_fill",
                "bessel_k_fill",
                "bessel_ke_fill",
                "bessel_y_fill",
            ][..],
        ),
        ("stable", &["logsumexp", "logsumexp_weighted"][..]),
        (
            "zeta_complex/mod",
            &["dirichlet_l", "hurwitz_zeta_complex", "zeta_complex"][..],
        ),
    ] {
        let text = std::fs::read_to_string(lists.join(format!("{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        let reason = lines
            .next()
            .unwrap()
            .split('\t')
            .position(|s| s == "reason")
            .unwrap();
        for name in names {
            let row = lines
                .clone()
                .find(|line| line.split('\t').next() == Some(name));
            let row = row.unwrap_or_else(|| panic!("{module}::{name}: absent row"));
            let reason = row.split('\t').nth(reason).unwrap();
            assert!(
                !reason.to_lowercase().contains("to do"),
                "{module}::{name}: {reason}"
            );
        }
    }
}

#[test]
fn given_list_forms_when_scope_generated_then_decisions_are_current_and_checked() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/oracle/gen_uncertainty_scope.py").is_file() {
        eprintln!("scope generator is absent in the unpacked package");
        return;
    }
    let output = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import runpy
import sys
import types
from pathlib import Path
from unittest.mock import patch

# This inventory-only path does not calculate references or require mpmath.
with patch.dict(sys.modules, {'mpmath': types.ModuleType('mpmath')}):
    tool = runpy.run_path('tools/oracle/gen_uncertainty_scope.py')
update = tool['list_forms_scope']
original = (
    'Historical survey\n'
    '| `stable::logsumexp` | Out of scope: later row | slice | seam |\n'
    '| `stable::logsumexp_weighted` | Out of scope: later row | slice | seam |\n'
    'Historical numeric results\n'
)
with patch.object(Path, 'read_text', return_value=original), patch.object(Path, 'write_text') as write:
    try:
        update(check=True)
    except ValueError as error:
        assert 'scope rows are stale' in str(error)
    else:
        raise AssertionError('stale rows passed')
    write.assert_not_called()
    update(check=False)
    generated = write.call_args.args[0]
assert generated.startswith('Historical survey\n')
assert generated.endswith('Historical numeric results\n')
assert 'later row' not in generated
for name in ('logsumexp', 'logsumexp_weighted'):
    for suffix in ('', '_u'):
        assert generated.count(f'| `stable::{name}{suffix}` | In scope |') == 1
with patch.object(Path, 'read_text', return_value=generated), patch.object(Path, 'write_text') as write:
    update(check=True)
    write.assert_not_called()
    update(check=False)
    assert write.call_args.args[0] == generated
with patch.object(Path, 'read_text', return_value='No scope rows\n'):
    try:
        update(check=False)
    except ValueError as error:
        assert 'stable::logsumexp: missing plain scope row' in str(error)
    else:
        raise AssertionError('missing plain row passed')
update(check=True)
",
        ])
        .current_dir(root)
        .output()
        .expect("python3 must run the scope generator regression");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
