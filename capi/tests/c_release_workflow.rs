//! Offline contract checks for the C archive workflow and its release boundary.

use std::{fs, path::Path};

type TestResult = Result<(), Box<dyn core::error::Error>>;
const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn workflow() -> Result<String, std::io::Error> {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml"),
    )
}

fn pinned_actions(text: &str) -> bool {
    let actions: Vec<_> = text
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("- uses:")
                .or_else(|| line.trim().strip_prefix("uses:"))
        })
        .collect();
    !actions.is_empty()
        && actions.iter().all(|action| {
            action
                .split_whitespace()
                .next()
                .and_then(|value| value.split_once('@'))
                .is_some_and(|(_, pin)| {
                    pin.len() == 40 && pin.bytes().all(|b| b.is_ascii_hexdigit())
                })
        })
}

// Accept only the reviewed job boundary; a manual dispatch must never authorize uploads.
fn tag_only_release(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let header = release.split("    steps:\n").next().unwrap_or("");
    let conditions: Vec<_> = header
        .lines()
        .filter(|line| line.trim_start().starts_with("if:"))
        .collect();
    conditions == [RELEASE_IF]
        && header.contains("    needs: build\n")
        && header.contains("    permissions:\n      contents: write\n")
        && !build.contains("gh release")
        && !build.contains("contents: write")
        && !release
            .lines()
            .any(|line| line.starts_with("  ") && !line.starts_with("    "))
}

#[test]
fn given_workflow_when_checked_then_builds_five_targets_and_releases_only_tag_pushes() -> TestResult
{
    let text = workflow()?;
    assert!(text.contains("on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:\n"));
    assert!(text.contains("permissions:\n  contents: read\n"));
    assert!(pinned_actions(&text));
    assert!(tag_only_release(&text));
    assert!(text.contains("fail-fast: false"));
    for target in TARGETS {
        assert!(
            text.contains(&format!("target: {target}\n")),
            "missing {target}"
        );
    }
    for required in [
        "cargo build --locked --release --target",
        "-p ricemath-special-capi",
        "libricemath_special_capi.so",
        "libricemath_special_capi.dylib",
        "libricemath_special_capi.a",
        "ricemath_special_capi.dll",
        "ricemath_special_capi.dll.lib",
        "ricemath_special_capi.lib",
        "include/ricemath_special.h",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "sha256sum",
        "> SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
        "${GITHUB_REF_NAME#c-}",
        "${tag#v}",
        "capi/Cargo.toml",
        "Cargo.toml",
        "merge-multiple: true",
        "if-no-files-found: error",
    ] {
        assert!(text.contains(required), "missing {required}");
    }
    Ok(())
}

#[test]
fn given_unsafe_mutations_when_checked_then_manual_release_and_unpinned_actions_fail() -> TestResult
{
    let text = workflow()?;
    assert!(tag_only_release(&text));
    for condition in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(!tag_only_release(&text.replace(RELEASE_IF, condition)));
    }
    assert!(pinned_actions(&text));
    for pin in [
        "v7",
        "abc123",
        "",
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
    ] {
        assert!(!pinned_actions(
            &text.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", pin)
        ));
    }
    Ok(())
}

#[test]
fn given_c_page_when_read_then_explains_archives_targets_and_checksum_verification() -> TestResult {
    let page = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-special/releases",
        "ricemath-special-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(page.contains(required), "missing {required}");
    }
    for target in TARGETS {
        assert!(page.contains(target), "missing {target}");
    }
    Ok(())
}

fn embedded_python(text: &str, step: &str) -> Result<String, Box<dyn core::error::Error>> {
    let rest = text.split_once(step).ok_or("missing archive step")?.1;
    let script = rest
        .split_once("          python - <<'PY'\n")
        .ok_or("missing Python block")?
        .1
        .split_once("          PY\n")
        .ok_or("missing Python block end")?
        .0;
    script
        .lines()
        .map(|line| {
            if line.is_empty() {
                Ok("")
            } else {
                line.strip_prefix("          ")
                    .ok_or("invalid block indent")
            }
        })
        .collect::<Result<Vec<_>, _>>()
        .map(|lines| lines.join("\n"))
        .map_err(Into::into)
}

const ARCHIVE_DRIVER: &str = r"
import gzip
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import zipfile

stage = compile(os.environ['STAGE_SCRIPT'], 'workflow-stage', 'exec')
pack = compile(os.environ['PACK_SCRIPT'], 'workflow-pack', 'exec')
def metadata_or_epoch(args):
    if args[0] == 'cargo':
        return json.dumps({'packages': [{'name': 'ricemath-special-capi', 'version': '0.1.1'}]}).encode()
    assert args == ['git', 'show', '-s', '--format=%ct', 'HEAD']
    return b'1790000000'
subprocess.check_output = metadata_or_epoch

targets = [
    ('x86_64-unknown-linux-gnu', 'libricemath_special_capi.so', 'libricemath_special_capi.a'),
    ('aarch64-unknown-linux-gnu', 'libricemath_special_capi.so', 'libricemath_special_capi.a'),
    ('x86_64-apple-darwin', 'libricemath_special_capi.dylib', 'libricemath_special_capi.a'),
    ('aarch64-apple-darwin', 'libricemath_special_capi.dylib', 'libricemath_special_capi.a'),
    ('x86_64-pc-windows-msvc', 'ricemath_special_capi.dll', 'ricemath_special_capi.dll.lib'),
]
previous_directory = Path.cwd()
with tempfile.TemporaryDirectory(prefix='c-archives-') as folder:
    os.chdir(folder)
    Path('capi/include').mkdir(parents=True)
    Path('capi/include/ricemath_special.h').write_bytes(b'header\n')
    for name in ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']:
        Path(name).write_bytes(name.encode())
    os.environ['GITHUB_ENV'] = str(Path('environment').resolve())
    os.environ['GITHUB_OUTPUT'] = str(Path('outputs').resolve())
    for target, shared, static in targets:
        # Cover the Windows archive with and without the optional static library.
        for optional in ([False, True] if target.endswith('msvc') else [False]):
            built = Path('target') / target / 'release'
            built.mkdir(parents=True, exist_ok=True)
            names = [shared, static] + (['ricemath_special_capi.lib'] if optional else [])
            for name in names:
                (built / name).write_bytes(name.encode())
            os.environ.update(ARCHIVE_TARGET=target, SHARED_LIBRARY=shared, STATIC_LIBRARY=static)
            exec(stage, {})
            root = Path('target') / f'ricemath-special-capi-0.1.1-{target}'
            os.environ['STAGE_ROOT'] = str(root)
            expected = {f'lib/{name}': name.encode() for name in names}
            expected['include/ricemath_special.h'] = b'header\n'
            expected.update({name: name.encode() for name in ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']})
            previous = None
            for mtime in [1700000000, 1800000000]:
                for path in root.rglob('*'):
                    os.utime(path, (mtime, mtime))
                exec(pack, {})
                archives = list(Path('dist').iterdir())
                assert len(archives) == 1
                archive = archives[0]
                data = archive.read_bytes()
                if previous is not None:
                    assert data == previous, 'archive bytes depend on file timestamps'
                previous = data
                if target.endswith('msvc'):
                    assert archive.name == root.name + '.zip'
                    with zipfile.ZipFile(io.BytesIO(data)) as packed:
                        found = {name: packed.read(name) for name in packed.namelist()}
                else:
                    assert archive.name == root.name + '.tar.gz'
                    with tarfile.open(fileobj=io.BytesIO(gzip.decompress(data))) as packed:
                        found = {m.name: packed.extractfile(m).read() for m in packed if m.isfile()}
                assert found == {root.name + '/' + name: data for name, data in expected.items()}
                shutil.rmtree('dist')
            shutil.rmtree(root)
    os.chdir(previous_directory)
";

#[test]
fn given_library_files_when_workflow_scripts_run_then_archives_are_complete_and_repeatable()
-> TestResult {
    let text = workflow()?;
    let stage = embedded_python(&text, "- name: Stage the header, libraries, and licences")?;
    let pack = embedded_python(
        &text,
        "- name: Pack the archive with fixed timestamps and sorted paths",
    )?;
    // Exercise the workflow's own scripts with synthetic build outputs; no compiler or network call.
    let output = std::process::Command::new(if cfg!(windows) { "python" } else { "python3" })
        .args(["-I", "-c", ARCHIVE_DRIVER])
        .env("STAGE_SCRIPT", stage)
        .env("PACK_SCRIPT", pack)
        .output()?;
    assert!(
        output.status.success(),
        "archive scripts: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}
